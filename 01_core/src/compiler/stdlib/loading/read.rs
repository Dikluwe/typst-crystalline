//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/loading/read.md
//! @prompt-hash f17df2a7
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// What `encoding` accepts, as the language lists it.
const ENCODINGS: &[&str] = &["\"utf8\"", "none"];

/// Read accepts PathOrStr; CSV has its separate DataSource cast.
fn arg_read_path(args: &Args) -> SourceResult<&Value> {
    match args.items.first() {
        Some(value @ (Value::Str(_) | Value::Path(_))) => Ok(value),
        Some(other) => {
            let span = args
                .occurrences
                .as_ref()
                .and_then(|occurrences| {
                    occurrences.iter().find(|occurrence| occurrence.name.is_none())
                })
                .map_or(Span::detached(), |occurrence| occurrence.value_span);
            Err(vec![found_diag(span, &["path", "string"], other)])
        }
        None => Err(missing_arg_diags(Span::detached(), "path")),
    }
}

pub(super) fn reject_named(args: &Args, _fname: &str) -> SourceResult<()> {
    if let Some(k) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), k));
    }
    Ok(())
}

fn read_bytes(
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
    path: &Value,
) -> SourceResult<(String, std::sync::Arc<Vec<u8>>)> {
    crate::compiler::stdlib::read_path_value(path, world, current_file)
        .map(|(path, bytes)| (path.vpath().get_with_slash().to_string(), bytes))
}

/// P701 — resolve o 1º posicional de `json`/`yaml`/`toml`/`cbor`/`xml` como
/// **caminho (`Str`, lido via `World::read_bytes`) ou dados crus (`Bytes`,
/// usados directamente, sem I/O)**. Paridade vanilla: estas 5 funções usam
/// `DataSource` (`Str | Bytes`) no vanilla — a mesma dualidade aqui.
pub(super) fn resolve_data(
    args: &Args,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
    _fname: &str,
) -> SourceResult<std::sync::Arc<Vec<u8>>> {
    match args.items.first() {
        Some(value @ (Value::Str(_) | Value::Path(_))) => {
            read_bytes(world, current_file, value).map(|(_, bytes)| bytes)
        }
        Some(Value::Bytes(b)) => Ok(std::sync::Arc::new(b.as_slice().to_vec())),
        Some(other) => {
            let span = args
                .occurrences
                .as_ref()
                .and_then(|occurrences| {
                    occurrences.iter().find(|occurrence| occurrence.name.is_none())
                })
                .map_or(Span::detached(), |occurrence| occurrence.value_span);
            Err(vec![found_diag(span, &["path", "string", "bytes"], other)])
        }
        None => Err(missing_arg_diags(Span::detached(), "source")),
    }
}

/// `read(path, encoding: "utf8" | none)` → `Str` (utf8, default) ou `Bytes`
/// (`encoding: none`). Ficheiro não-UTF8 sem `encoding: none` → **erro**
/// (paridade vanilla medida em P824: `read.rs:24-47` + `diag.rs:797-807`).
/// O comentário que aqui existia ("heurística vanilla: tenta UTF-8; se
/// falhar, retorna bytes opacos") estava **refutado por medição** (P810 §11)
/// e foi removido — o vanilla não tem essa heurística.
pub fn native_read(
    _ctx: &mut EvalContext,
    args: &Args,
    world: &dyn crate::contracts::world::World,
    current_file: FileId,
) -> SourceResult<Value> {
    for k in args.named.keys() {
        if k.as_str() != "encoding" {
            return Err(unexpected_named_diags(Span::detached(), k));
        }
    }
    let path_value = arg_read_path(args)?;
    let (path, data) = read_bytes(world, current_file, path_value)?;
    match args.named.get("encoding") {
        None => read_utf8(&data, &path),
        Some(Value::None) => Ok(Value::Bytes(Bytes::new(data.to_vec()))),
        Some(Value::Str(s)) if s.as_str() == "utf8" => read_utf8(&data, &path),
        // Cast do vanilla de `Option<Encoding>`: string fora do domínio →
        // sem sufixo "found"; outro tipo → `, found {tipo}` (medido em P824).
        Some(Value::Str(_)) => Err(vec![expected_diag(Span::detached(), ENCODINGS)]),
        Some(other) => Err(found_diags(Span::detached(), ENCODINGS, other)),
    }
}

/// UTF-8 → `Str`; inválido → erro no formato do vanilla
/// (`diag.rs:797-807` + `load_err_in_binary`): posição `:{linha}:{col}` do
/// byte problemático via `LineCol::try_from_byte_pos` (`diag.rs:1027-1039`).
fn read_utf8(data: &[u8], path: &str) -> SourceResult<Value> {
    match std::str::from_utf8(data) {
        Ok(text) => Ok(Value::Str(text.into())),
        Err(e) => Err(not_valid_utf8_diags(data, e.valid_up_to(), path)),
    }
}

/// The error of a file that is not valid UTF-8, positioned as the language does.
pub(in crate::compiler) fn not_valid_utf8_diags(
    data: &[u8],
    valid_up_to: usize,
    path: &str,
) -> Vec<SourceDiagnostic> {
    let (line, col) = vanilla_line_col(&data[..valid_up_to]);
    key_diags(
        Span::detached(),
        MessageKey::FileNotValidUtf8,
        vec![
            MessageArg::Name(path.to_string()),
            MessageArg::Int(line as i64),
            MessageArg::Int(col as i64),
        ],
    )
}

/// (linha, coluna) 1-based do fim de `prefix`, replicando
/// `LineCol::try_from_byte_pos` + `numbers()`: linha = nº de `'\n'`; coluna =
/// nº de chars desde o último `'\n'` — **1 quando não há `'\n'`** (quirk do
/// vanilla: `unwrap_or(bytes.len())` faz a coluna contar do fim do prefixo).
pub(in crate::compiler) fn vanilla_line_col(prefix: &[u8]) -> (usize, usize) {
    let line = prefix.iter().filter(|&&b| b == b'\n').count();
    let line_start = prefix
        .iter()
        .rposition(|&b| b == b'\n')
        .map(|i| i + 1)
        .unwrap_or(prefix.len());
    // `prefix` é UTF-8 válido (prefixo até `valid_up_to`).
    let col = std::str::from_utf8(&prefix[line_start..])
        .map(|s| s.chars().count())
        .unwrap_or(0);
    (line + 1, col + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_utf8_position_uses_vanilla_line_and_column() {
        let errors = read_utf8(b"a\n\xff", "sample.typ").unwrap_err();
        let keyed = &errors[0].message;
        assert_eq!(keyed.key, MessageKey::FileNotValidUtf8);
        assert_eq!(
            keyed.args,
            vec![
                MessageArg::Name("sample.typ".into()),
                MessageArg::Int(2),
                MessageArg::Int(1)
            ]
        );
    }
}
