//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/wiring/tests/cli.md
//! @prompt-hash c509544a
//! @layer L4
//! @updated 2026-10-06
//!
//! Integration tests para o binário `typst` (Passo 114).
//!
//! Usa `std::process::Command` para invocar o binário compilado —
//! path via `env!("CARGO_BIN_EXE_typst")`, injectado pelo Cargo em
//! tempo de compilação para integration tests (`tests/`).
//!
//! Reproduz os 5 cenários validados manualmente em 113.D:
//! sucesso com warning, erro de eval, erro de I/O, sem
//! argumentos, compilação limpa.
//!
//! Zero deps externas — `std::process::Command` + `std::fs` apenas
//! (ADR-0046 estabelece a CLI sem deps ergonómicas neste passo).

#[path = "../../03_infra/tests/support/wiring/cli.rs"]
mod harness;

use harness::WatchedChild;

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// Path absoluto do binário `typst` compilado pelo Cargo.
const BIN: &str = env!("CARGO_BIN_EXE_typst");

/// Cria um ficheiro `.typ` temporário único.
///
/// Nome: `typst-passo-114-<name>-<pid>.typ` em `std::env::temp_dir()`.
/// O `pid` evita colisões entre invocações paralelas de `cargo test`;
/// o `name` evita colisões entre testes do mesmo processo.
fn temp_typ(name: &str, content: &str) -> PathBuf {
    let mut path = env::temp_dir();
    path.push(format!("typst-passo-114-{}-{}.typ", name, std::process::id()));
    fs::write(&path, content).expect("escrever input temporário");
    path
}

/// Constrói o path de output PDF correspondente — não cria ficheiro.
fn temp_pdf(name: &str) -> PathBuf {
    let mut path = env::temp_dir();
    path.push(format!("typst-passo-114-{}-{}.pdf", name, std::process::id()));
    path
}

/// Remove ficheiros temporários, ignorando erros (podem não existir
/// se o teste falhou antes de os criar).
fn cleanup(paths: &[&PathBuf]) {
    for p in paths {
        let _ = fs::remove_file(p);
    }
}

fn wait_until(
    watch: &mut WatchedChild,
    phase: &str,
    timeout: Duration,
    mut condition: impl FnMut() -> bool,
) {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        watch.assert_alive(phase);
        if condition() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    watch.assert_alive(phase);
    panic!("timeout durante {phase} após {timeout:?}");
}

struct WatchFixture(PathBuf);

impl Drop for WatchFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn p1137_watch_help_alias_e_stdout_rejeitado() {
    let help = Command::new(BIN).arg("--help").output().unwrap();
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("watch"));
    assert!(stdout.lines().any(|line| {
        line.trim_start().starts_with("watch ")
            && (line.contains("[alias: w]") || line.contains("[aliases: w]"))
    }));

    let input = temp_typ("watch-stdout", "Hello");
    for command in ["watch", "w"] {
        let result =
            Command::new(BIN).arg(command).arg(&input).arg("-").output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("file output"));
    }
    cleanup(&[&input]);
}

#[test]
fn p1137_watch_dependencias_recuperacao_e_filtro() {
    let root = env::temp_dir().join(format!("typst-watch-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let input = root.join("main.typ");
    let asset = root.join("data.txt");
    let irrelevant = root.join("irrelevant.txt");
    let output = root.join("main.pdf");
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    fs::write(&asset, "first").unwrap();
    fs::write(&irrelevant, "ignored").unwrap();
    fs::write(&input, "#read(\"data.txt\")").unwrap();

    let child = Command::new(BIN)
        .args(["watch"])
        .arg(&input)
        .arg(&output)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let child_pid = child.id();
    let staging = output.with_file_name(format!(
        ".{}.crystalline-watch-{child_pid}.tmp",
        output.file_name().unwrap().to_string_lossy()
    ));
    let mut watch = WatchedChild(child);

    watch.assert_alive("publicação inicial");
    wait_until(&mut watch, "publicação inicial", Duration::from_secs(20), || {
        output.exists()
    });
    let first = fs::read(&output).unwrap();

    fs::write(&asset, "second").unwrap();
    wait_until(&mut watch, "recompilação por asset", Duration::from_secs(20), || {
        fs::read(&output).map(|bytes| bytes != first).unwrap_or(false)
    });
    let second = fs::read(&output).unwrap();

    watch.assert_alive("filtro de ficheiro irrelevante");
    fs::write(&irrelevant, "changed but not observed").unwrap();
    thread::sleep(Duration::from_millis(400));
    watch.assert_alive("filtro de ficheiro irrelevante");
    assert_eq!(fs::read(&output).unwrap(), second);

    watch.assert_alive("erro transitório");
    fs::write(
        &staging,
        format!("p1296-recovery-sentinel-{}-{child_pid}", std::process::id()),
    )
    .unwrap();
    fs::write(&input, "#unknown-watch-name").unwrap();
    wait_until(
        &mut watch,
        "armamento após erro transitório",
        Duration::from_secs(20),
        || !staging.exists(),
    );
    watch.assert_alive("preservação após erro transitório");
    assert_eq!(fs::read(&output).unwrap(), second);

    fs::write(&input, "Recovered").unwrap();
    wait_until(&mut watch, "recuperação", Duration::from_secs(20), || {
        fs::read(&output).map(|bytes| bytes != second).unwrap_or(false)
    });

    drop(watch);
}

#[test]
fn cli_sucesso_com_warning() {
    // Empty strong markup is a language warning; hyphenate is now consumed.
    let input = temp_typ("warn", "**\n\nOlá");
    let output = temp_pdf("warn");

    let result = Command::new(BIN)
        .arg(&input)
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);
    let stdout = String::from_utf8_lossy(&result.stdout);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}\nstdout:\n{}",
        stderr,
        stdout
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());
    assert!(
        stderr.contains("warning:"),
        "stderr deve conter 'warning:'; got:\n{}",
        stderr
    );
    assert!(
        stderr.contains("no text within stars"),
        "stderr deve mencionar 'no text within stars'; got:\n{}",
        stderr
    );

    cleanup(&[&input, &output]);
}

#[test]
fn cli_erro_de_eval() {
    // `#variavel_desconhecida` produz erro de eval (variável não
    // definida no scope). Confirmado em 113.D com binding análogo.
    let input = temp_typ("err", "#variavel_desconhecida");
    let output = temp_pdf("err");

    let result = Command::new(BIN)
        .arg(&input)
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "exit code esperado 1 (erro de eval); stderr:\n{}",
        stderr
    );
    assert!(stderr.contains("error:"), "stderr deve conter 'error:'; got:\n{}", stderr);

    cleanup(&[&input, &output]);
}

#[test]
fn cli_erro_de_io_input_inexistente() {
    // Path que não existe — SystemWorld::new falha.
    let mut input = env::temp_dir();
    input.push(format!("typst-passo-114-inexistente-xyz-{}.typ", std::process::id()));
    let output = temp_pdf("io");

    // Garantir que input **não** existe (se algum run anterior
    // deixou ficheiro pelo mesmo pid, remover).
    let _ = fs::remove_file(&input);

    let result = Command::new(BIN)
        .arg(&input)
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "a missing input exits 1, as in the language; stderr:\n{}",
        stderr
    );
    assert!(!stderr.is_empty(), "stderr deve ter mensagem de erro");

    cleanup(&[&output]);
}

#[test]
fn cli_sem_argumentos() {
    let result = Command::new(BIN).output().expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(2),
        "exit code esperado 2 (argumentos); stderr:\n{}",
        stderr
    );
    assert!(stderr.contains("Usage"), "stderr deve conter 'Usage'; got:\n{}", stderr);
}

#[test]
fn cli_sucesso_sem_warnings() {
    // Input sem #set text(font: ...) e não vazio — nem o pilot do
    // Passo 106 nem o DEBT-49 disparam.
    let input = temp_typ("clean", "= Título\n\nTexto simples.");
    let output = temp_pdf("clean");

    let result = Command::new(BIN)
        .arg(&input)
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir");
    assert!(
        !stderr.contains("warning:"),
        "stderr não deve conter warnings; got:\n{}",
        stderr
    );
    assert!(
        !stderr.contains("error:"),
        "stderr não deve conter errors; got:\n{}",
        stderr
    );

    cleanup(&[&input, &output]);
}

#[test]
fn p1137_compile_e_alias_c_produzem_artefacto() {
    let input = temp_typ("compile-subcommand", "Hello");
    let output_compile = temp_pdf("compile-subcommand");
    let output_alias = temp_pdf("compile-alias");

    for (command, output) in [("compile", &output_compile), ("c", &output_alias)] {
        let result = Command::new(BIN)
            .arg(command)
            .arg(&input)
            .arg(output)
            .output()
            .expect("executar subcomando compile");
        assert_eq!(
            result.status.code(),
            Some(0),
            "stderr: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(output.exists(), "artefacto ausente para {command}");
    }

    cleanup(&[&input, &output_compile, &output_alias]);
}

#[test]
fn p1137_help_expoe_compile_e_oculta_query() {
    let result = Command::new(BIN).arg("--help").output().expect("executar help");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(result.status.code(), Some(0));
    assert!(stdout.contains("compile"), "help sem compile:\n{stdout}");
    assert!(stdout.contains("eval"), "help sem eval:\n{stdout}");
    assert!(!stdout.contains("query"), "query deprecated não deve aparecer:\n{stdout}");
    assert!(
        !stdout.contains("[INPUT] [OUTPUT]"),
        "posicionais legados vazaram no help:\n{stdout}"
    );
}

#[test]
fn p1137_fonts_lista_embutidas_sem_sistema() {
    let result = Command::new(BIN)
        .args(["fonts", "--ignore-system-fonts"])
        .output()
        .expect("executar fonts");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(stdout.contains("Libertinus Serif"), "família embutida ausente:\n{stdout}");
    assert!(!stdout.contains("query"));
}

#[test]
fn p1137_fonts_variants_expoe_campos() {
    let result = Command::new(BIN)
        .args(["fonts", "--ignore-system-fonts", "--variants"])
        .output()
        .expect("executar fonts variants");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(stdout.contains("(Embedded)"));
    assert!(stdout.contains("Style:"));
    assert!(stdout.contains("Weight:"));
    assert!(stdout.contains("Stretch:"));
}

#[test]
fn p1137_completions_bash_usa_arvore_cli_real() {
    let result = Command::new(BIN)
        .args(["completions", "bash"])
        .output()
        .expect("executar completions");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    assert!(!result.stdout.is_empty());
    assert!(stdout.contains("compile"));
    assert!(stdout.contains("fonts"));
    assert!(stdout.contains("completions"));
    // O vanilla também mantém `query` oculto nas tabelas de completion.
    assert!(stdout.contains("query"));
}

#[test]
fn p1137_completions_shell_invalido_e_exit_2() {
    let result = Command::new(BIN)
        .args(["completions", "invalid-shell"])
        .output()
        .expect("executar completions inválida");
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("invalid-shell"));
}

/// P1501: o script Nushell é produzido em stdout, sem efeitos em disco,
/// e repete exatamente os bytes no mesmo build.
#[test]
fn p1501_completions_nushell_estrutura_determinismo_e_sem_ficheiros() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("relógio depois de 1970")
        .as_nanos();
    let sandbox = env::temp_dir()
        .join(format!("typst-p1501-completions-{}-{stamp}", std::process::id()));
    fs::create_dir(&sandbox).expect("criar diretório isolado");

    let run = || {
        Command::new(BIN)
            .args(["completions", "nushell"])
            .current_dir(&sandbox)
            .env("HOME", &sandbox)
            .env("XDG_CONFIG_HOME", &sandbox)
            .env("XDG_CACHE_HOME", &sandbox)
            .env("XDG_DATA_HOME", &sandbox)
            .output()
            .expect("executar completions nushell")
    };
    let first = run();
    let second = run();
    let entries = fs::read_dir(&sandbox)
        .expect("listar diretório isolado")
        .collect::<Result<Vec<_>, _>>()
        .expect("ler entradas do diretório isolado");
    fs::remove_dir_all(&sandbox).expect("remover diretório isolado");

    assert!(entries.is_empty(), "completions não deve criar ficheiros");
    assert_eq!(
        first.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(first.stderr.is_empty());
    assert!(!first.stdout.is_empty());
    let script = std::str::from_utf8(&first.stdout).expect("script Nushell UTF-8");
    assert!(script.contains("module completions {"));
    assert!(script.contains("export extern typst"));
    for command in ["compile", "fonts", "completions", "watch"] {
        assert!(script.contains(command), "comando ausente: {command}");
    }
    assert_eq!(second.status.code(), Some(0));
    assert!(second.stderr.is_empty());
    assert_eq!(first.stdout, second.stdout);
}

#[test]
fn p1137_info_json_expoe_schema_e_commit_integral() {
    let result = Command::new(BIN)
        .args(["info", "--format", "json"])
        .env("XDG_DATA_HOME", "/tmp/crystalline-info-data")
        .env("XDG_CACHE_HOME", "/tmp/crystalline-info-cache")
        .output()
        .expect("executar info JSON");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let value: serde_json::Value =
        serde_json::from_slice(&result.stdout).expect("JSON válido");
    assert_eq!(value["version"], "0.15.1");
    assert!(value["build"]["commit"].as_str().is_some());
    assert!(value["build"]["platform"]["os"].is_string());
    assert_eq!(
        value["packages"]["data-path"],
        "/tmp/crystalline-info-data/typst/packages"
    );
    assert_eq!(
        value["packages"]["cache-path"],
        "/tmp/crystalline-info-cache/typst/packages"
    );
    assert!(stdout.ends_with('\n'));
}

#[test]
fn info_reports_effective_environment_features() {
    for (setting, expected, diagnostic) in [
        (None, [false, false, false], ""),
        (Some(""), [false, false, false], ""),
        (Some("html"), [true, false, false], ""),
        (Some("a11y-extras"), [false, true, false], ""),
        (Some("bundle"), [false, false, true], ""),
        (Some("HTML,,A11Y-EXTRAS,bundle"), [true, true, true], ""),
        (
            Some("bundle,unknown"),
            [false, false, true],
            "error: unknown runtime feature: `unknown`\n",
        ),
    ] {
        let mut command = Command::new(BIN);
        command
            .args(["info", "--format", "json"])
            .env_remove("TYPST_FEATURES");
        if let Some(setting) = setting {
            command.env("TYPST_FEATURES", setting);
        }
        let result = command.output().expect("run info JSON");
        assert_eq!(result.status.code(), Some(0), "{setting:?}");
        let value: serde_json::Value =
            serde_json::from_slice(&result.stdout).expect("valid JSON");
        let [html, a11y_extras, bundle] = expected;
        assert_eq!(
            value["features"],
            serde_json::json!({"html": html, "a11y_extras": a11y_extras, "bundle": bundle}),
            "{setting:?}",
        );
        assert_eq!(String::from_utf8_lossy(&result.stderr), diagnostic, "{setting:?}");
    }

    let result = Command::new(BIN)
        .arg("info")
        .env("TYPST_FEATURES", "html,bundle")
        .output()
        .expect("run human info");
    assert!(result.status.success() && result.stderr.is_empty());
    let output = String::from_utf8_lossy(&result.stdout);
    assert!(output.contains("  HTML: true\n  A11y extras: false\n  Bundle: true\n"));
}

#[test]
fn p1137_info_humano_contem_categorias() {
    let result = Command::new(BIN).arg("info").output().expect("executar info humano");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    for category in
        ["Version: 0.15.1", "Commit:", "Platform:", "Features:", "Fonts:", "Packages:"]
    {
        assert!(stdout.contains(category), "categoria ausente {category:?}:\n{stdout}");
    }
}

#[test]
fn p1137_info_nao_expoe_segredos() {
    let result = Command::new(BIN)
        .args(["info", "--format", "json"])
        .env("TYPST_CERT", "SEGREDO-CERTIFICADO")
        .env("HTTPS_PROXY", "https://usuario:SEGREDO-PROXY@example.invalid")
        .output()
        .expect("executar info com segredos");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(result.status.code(), Some(0));
    assert!(!stdout.contains("SEGREDO-CERTIFICADO"));
    assert!(!stdout.contains("SEGREDO-PROXY"));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()["packages"]
            ["custom-ca-configured"],
        true
    );
}

#[test]
fn p1137_info_pretty_sem_formato_e_exit_2() {
    let result = Command::new(BIN)
        .args(["info", "--pretty"])
        .output()
        .expect("executar info inválido");
    assert_eq!(result.status.code(), Some(2));
}

#[test]
fn p1137_cert_global_e_env_aparecem_apenas_como_presenca_no_info() {
    for configure in ["flag", "env"] {
        let mut command = Command::new(BIN);
        if configure == "flag" {
            command.args(["--cert", "/tmp/SEGREDO-FLAG.pem", "info", "--format", "json"]);
        } else {
            command
                .args(["info", "--format", "json"])
                .env("TYPST_CERT", "/tmp/SEGREDO-ENV.pem");
        }
        let result = command.output().expect("executar info com CA configurada");
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert_eq!(result.status.code(), Some(0));
        assert!(stdout.contains("\"custom-ca-configured\":true"));
        assert!(!stdout.contains("SEGREDO"));
    }
}

fn init_fixture(version: &str, template_section: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "typst-init-fixture-{}-{}-{}",
        std::process::id(),
        serial,
        version.replace('.', "-")
    ));
    let package = root.join("typst/packages/local/starter").join(version);
    fs::create_dir_all(package.join("template/src")).unwrap();
    fs::write(
        package.join("typst.toml"),
        format!(
            "[package]\nname = \"starter\"\nversion = \"{version}\"\nentrypoint = \"lib.typ\"\n\n{template_section}\n"
        ),
    )
    .unwrap();
    fs::write(package.join("template/src/main.typ"), "Hello from template").unwrap();
    root
}

#[test]
fn p1137_init_explicito_materializa_somente_template() {
    let data = init_fixture(
        "1.2.3",
        "[template]\npath = \"template\"\nentrypoint = \"src/main.typ\"",
    );
    let destination =
        std::env::temp_dir().join(format!("typst-init-dest-{}", std::process::id()));
    let result = Command::new(BIN)
        .args(["init", "@local/starter:1.2.3"])
        .arg(&destination)
        .env("XDG_DATA_HOME", &data)
        .output()
        .expect("executar init");
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(destination.join("src/main.typ")).unwrap(),
        "Hello from template"
    );
    assert!(!destination.join("typst.toml").exists());
    let _ = fs::remove_dir_all(data);
    let _ = fs::remove_dir_all(destination);
}

#[test]
fn p1137_init_sem_versao_escolhe_maior_local() {
    let data = init_fixture(
        "1.2.3",
        "[template]\npath = \"template\"\nentrypoint = \"src/main.typ\"",
    );
    let package_new = data.join("typst/packages/local/starter/2.0.0");
    fs::create_dir_all(package_new.join("template")).unwrap();
    fs::write(package_new.join("template/main.typ"), "newest").unwrap();
    fs::write(package_new.join("typst.toml"), "[package]\nname=\"starter\"\nversion=\"2.0.0\"\nentrypoint=\"lib.typ\"\n[template]\npath=\"template\"\nentrypoint=\"main.typ\"\n").unwrap();
    let work =
        std::env::temp_dir().join(format!("typst-init-work-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let result = Command::new(BIN)
        .current_dir(&work)
        .args(["init", "@local/starter"])
        .env("XDG_DATA_HOME", &data)
        .output()
        .expect("executar init versionless");
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_to_string(work.join("starter/main.typ")).unwrap(), "newest");
    let _ = fs::remove_dir_all(data);
    let _ = fs::remove_dir_all(work);
}

#[test]
fn p1137_init_destino_existente_nao_escreve() {
    let data = init_fixture(
        "1.2.3",
        "[template]\npath = \"template\"\nentrypoint = \"src/main.typ\"",
    );
    let destination =
        std::env::temp_dir().join(format!("typst-init-existing-{}", std::process::id()));
    fs::create_dir_all(&destination).unwrap();
    fs::write(destination.join("sentinel"), "keep").unwrap();
    let result = Command::new(BIN)
        .args(["init", "@local/starter:1.2.3"])
        .arg(&destination)
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(fs::read_to_string(destination.join("sentinel")).unwrap(), "keep");
    let _ = fs::remove_dir_all(data);
    let _ = fs::remove_dir_all(destination);
}

#[test]
fn p1137_init_rejeita_manifesto_sem_template_e_path_escapando() {
    for (section, expected) in [
        ("", "does not contain a [template] section"),
        (
            "[template]\npath = \"../outside\"\nentrypoint = \"main.typ\"",
            "must be a relative path inside the package",
        ),
    ] {
        let data = init_fixture("1.2.3", section);
        let destination = data.join("must-not-exist");
        let result = Command::new(BIN)
            .args(["init", "@local/starter:1.2.3"])
            .arg(&destination)
            .env("XDG_DATA_HOME", &data)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains(expected));
        assert!(!destination.exists());
        let _ = fs::remove_dir_all(data);
    }
}

#[cfg(unix)]
#[test]
fn p1137_init_falha_no_meio_sem_arvore_parcial() {
    use std::os::unix::fs::symlink;

    let data = init_fixture(
        "1.2.3",
        "[template]\npath = \"template\"\nentrypoint = \"src/main.typ\"",
    );
    let template = data.join("typst/packages/local/starter/1.2.3/template");
    symlink("/tmp", template.join("unsafe-link")).unwrap();
    let destination = data.join("must-not-exist");
    let result = Command::new(BIN)
        .args(["init", "@local/starter:1.2.3"])
        .arg(&destination)
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(!destination.exists());
    let leftovers = fs::read_dir(&data)
        .unwrap()
        .flatten()
        .any(|entry| entry.file_name().to_string_lossy().contains(".typst-init-"));
    assert!(!leftovers, "staging deve ser removido após falha");
    let _ = fs::remove_dir_all(data);
}

/// Passo 120 (ADR-0051): output positional é opcional; default
/// derivado é `input.with_extension("pdf")`. Teste verifica que
/// `typst input.typ` (sem output) cria `input.pdf`.
#[test]
fn cli_output_omitido_deriva_de_input() {
    let input = temp_typ("default_out", "Texto.");
    let expected_output = input.with_extension("pdf");
    // Garantir que o output derivado não existe antes.
    let _ = fs::remove_file(&expected_output);

    let result = Command::new(BIN)
        .arg(&input)
        // Nenhum output!
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(
        expected_output.exists(),
        "PDF derivado deve existir em {}",
        expected_output.display()
    );

    cleanup(&[&input, &expected_output]);
}

/// Passo 120 (ADR-0051): `-o` flag funciona. Teste verifica que
/// `typst input.typ -o custom.pdf` cria custom.pdf.
#[test]
fn cli_output_via_flag_o() {
    let input = temp_typ("flag_o", "Texto.");
    let output = temp_pdf("flag_o_out");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 122 (ADR-0051): `--font-path DIR` flag funciona.
///
/// Passa `--font-path` para um directório que existe (temp_dir do
/// sistema) — sem fontes dentro, mas discover_fonts tolera. Binário
/// compila sem erro.
#[test]
fn cli_font_path_explicito() {
    let input = temp_typ("fontpath", "Olá");
    let output = temp_pdf("fontpath_out");
    let fontdir = env::temp_dir();

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--font-path")
        .arg(&fontdir)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 122 (ADR-0051): `--font-path` repetível via `ArgAction::Append`.
#[test]
fn cli_font_path_repetivel() {
    let input = temp_typ("fontpath_multi", "Olá");
    let output = temp_pdf("fontpath_multi_out");
    let dir1 = env::temp_dir();
    let dir2 = env::temp_dir();

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--font-path")
        .arg(&dir1)
        .arg("--font-path")
        .arg(&dir2)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 122 (ADR-0051): path inválido em `--font-path` é silent-skip
/// pela função L3 `discover_fonts` — binário não falha.
#[test]
fn cli_font_path_inexistente_nao_falha() {
    let input = temp_typ("fp_invalid", "Olá");
    let output = temp_pdf("fp_invalid_out");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--font-path")
        .arg("/path/que/nao/existe/xyz")
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0 (silent skip); stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 123 (ADR-0051): `TYPST_ROOT` env var preenche `--root`
/// quando flag não é passada.
#[test]
fn cli_env_typst_root() {
    let input = temp_typ("env_root", "Olá");
    let root = input.parent().expect("tempdir tem parent").to_path_buf();
    // The input path is relative to the current directory, as in the language.
    let output = temp_pdf("env_root_out");

    let result = Command::new(BIN)
        .env("TYPST_ROOT", &root)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 123 (ADR-0051): precedência clap — flag `--root` vence
/// env `TYPST_ROOT`.
#[test]
fn cli_flag_root_vence_env() {
    let input = temp_typ("root_prec", "Olá");
    let flag_root = input.parent().expect("tempdir").to_path_buf();
    // The input path is relative to the current directory, as in the language.
    let output = temp_pdf("root_prec_out");

    let result = Command::new(BIN)
        // env aponta para path inválido — se vencer, `SystemWorld::new` falha.
        .env("TYPST_ROOT", "/path/inexistente/xyz")
        .arg(&input)
        .arg("--root")
        .arg(&flag_root)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "flag deve vencer env; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

/// Passo 123 (ADR-0051): `TYPST_FONT_PATHS` com delimiter de
/// sistema (`:` Unix / `;` Windows) expande em múltiplos paths.
#[test]
fn cli_env_typst_font_paths_delimiter() {
    let input = temp_typ("env_fonts", "Olá");
    let output = temp_pdf("env_fonts_out");
    let dir = env::temp_dir().display().to_string();
    let sep: char = if cfg!(windows) { ';' } else { ':' };
    let env_value = format!("{}{}{}", &dir, sep, &dir);

    let result = Command::new(BIN)
        .env("TYPST_FONT_PATHS", &env_value)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

fn p1500_font_families(
    font_dir: &PathBuf,
    flags: &[&str],
    env_paths: Option<&str>,
) -> std::collections::BTreeSet<String> {
    let mut command = Command::new(BIN);
    command
        .args(["fonts", "--ignore-system-fonts"])
        .args(flags)
        .current_dir(font_dir)
        .env_remove("TYPST_FONT_PATHS");
    if let Some(value) = env_paths {
        command.env("TYPST_FONT_PATHS", value);
    }
    let result = command.output().expect("executar fonts P1500");
    assert_eq!(
        result.status.code(),
        Some(0),
        "flags {flags:?}, env {env_paths:?}; stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .expect("listagem de fontes UTF-8")
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn p1500_fonts_font_path_vazio_nao_descobre_diretorio() {
    let font_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../03_infra/fixtures/fonts")
        .canonicalize()
        .expect("fixture de fontes P1500");
    let real_path = font_dir.to_str().expect("path da fixture UTF-8");
    let omitted = p1500_font_families(&font_dir, &[], None);
    let real = p1500_font_families(&font_dir, &["--font-path", real_path], None);
    assert_ne!(real, omitted, "a fixture deve acrescentar famílias de fontes");

    for flags in [&["--font-path", ""][..], &["--font-path="][..]] {
        assert_eq!(
            p1500_font_families(&font_dir, flags, None),
            omitted,
            "{flags:?} não deve descobrir fontes do cwd"
        );
    }
    assert_eq!(
        p1500_font_families(&font_dir, &[], Some("")),
        omitted,
        "ambiente vazio não deve descobrir fontes do cwd"
    );
}

#[test]
fn p1500_fonts_flag_vazia_vence_env_e_segmentos_reais_permanecem() {
    let font_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../03_infra/fixtures/fonts")
        .canonicalize()
        .expect("fixture de fontes P1500");
    let real_path = font_dir.to_str().expect("path da fixture UTF-8");
    let omitted = p1500_font_families(&font_dir, &[], None);
    let real = p1500_font_families(&font_dir, &["--font-path", real_path], None);
    assert_ne!(real, omitted, "o env real deve ser distinguível do vazio");

    assert_eq!(
        p1500_font_families(&font_dir, &[], Some(real_path)),
        real,
        "sem flag, o env real fornece o diretório"
    );
    for flags in [&["--font-path", ""][..], &["--font-path="][..]] {
        assert_eq!(
            p1500_font_families(&font_dir, flags, Some(real_path)),
            omitted,
            "flag vazia {flags:?} deve suprimir o env real"
        );
    }

    let sep = if cfg!(windows) { ';' } else { ':' };
    let mixed = format!("{sep}{real_path}{sep}");
    assert_eq!(
        p1500_font_families(&font_dir, &[], Some(&mixed)),
        real,
        "segmentos vazios do env não apagam o diretório real"
    );
    assert_eq!(
        p1500_font_families(&font_dir, &["--font-path", &mixed], None),
        real,
        "segmentos vazios da flag não apagam o diretório real"
    );
    assert_eq!(
        p1500_font_families(
            &font_dir,
            &["--font-path", "", "--font-path", real_path, "--font-path="],
            None,
        ),
        real,
        "ocorrências vazias repetidas não apagam o diretório real"
    );
}

#[test]
fn p1500_compile_e_alias_aceitam_font_path_vazio() {
    let input = temp_typ("p1500-compile", "Hello");
    let cases: [(&str, &[&str], Option<&str>); 3] = [
        ("compile", &["--font-path", ""], None),
        ("c", &["--font-path="], None),
        ("compile", &[], Some("")),
    ];
    for (index, (subcommand, flags, env_paths)) in cases.into_iter().enumerate() {
        let output = temp_pdf(&format!("p1500-compile-{index}"));
        let _ = fs::remove_file(&output);
        let mut command = Command::new(BIN);
        command
            .arg(subcommand)
            .arg(&input)
            .arg(&output)
            .args(flags)
            .env_remove("TYPST_FONT_PATHS");
        if let Some(value) = env_paths {
            command.env("TYPST_FONT_PATHS", value);
        }
        let result = command.output().expect("executar compile P1500");
        assert_eq!(
            result.status.code(),
            Some(0),
            "{subcommand} {flags:?} env {env_paths:?}; stderr: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(
            fs::metadata(&output).is_ok_and(|meta| meta.len() > 0),
            "{subcommand} deve publicar PDF não vazio"
        );
        cleanup(&[&output]);
    }
    cleanup(&[&input]);
}

#[test]
fn p1500_watch_e_alias_aceitam_font_path_vazio() {
    let input = temp_typ("p1500-watch", "Hello");
    let cases: [(&str, &[&str], Option<&str>); 3] = [
        ("watch", &["--font-path", ""], None),
        ("w", &["--font-path="], None),
        ("watch", &[], Some("")),
    ];
    for (index, (subcommand, flags, env_paths)) in cases.into_iter().enumerate() {
        let output = temp_pdf(&format!("p1500-watch-{index}"));
        let _ = fs::remove_file(&output);
        let mut command = Command::new(BIN);
        command
            .arg(subcommand)
            .arg(&input)
            .arg(&output)
            .args(flags)
            .arg("--no-serve")
            .env_remove("TYPST_FONT_PATHS")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(value) = env_paths {
            command.env("TYPST_FONT_PATHS", value);
        }
        let mut watch = WatchedChild(command.spawn().expect("iniciar watch P1500"));
        wait_until(&mut watch, subcommand, Duration::from_secs(20), || {
            fs::metadata(&output).is_ok_and(|meta| meta.len() > 0)
        });
        drop(watch);
        cleanup(&[&output]);
    }
    cleanup(&[&input]);
}

#[test]
fn p1500_font_path_sem_argumento_continua_erro() {
    let input = temp_typ("p1500-missing", "Hello");
    let output = temp_pdf("p1500-missing");
    let _ = fs::remove_file(&output);
    for subcommand in ["fonts", "compile", "watch"] {
        let mut command = Command::new(BIN);
        command.arg(subcommand);
        if subcommand != "fonts" {
            command.arg(&input).arg(&output);
        }
        let result = command
            .arg("--font-path")
            .env_remove("TYPST_FONT_PATHS")
            .output()
            .expect("executar flag sem argumento P1500");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "{subcommand}: {stderr}");
        assert!(stderr.contains("--font-path"), "{subcommand}: {stderr}");
    }
    assert!(!output.exists(), "flag sem argumento não deve criar PDF");
    cleanup(&[&input, &output]);
}

/// Passo 121 (ADR-0051): `--root DIR` flag funciona.
///
/// Estratégia: passar `--root <parent(input)>` explicitamente e
/// apenas o file_name como input. SystemWorld resolve main como
/// `root.join(file_name)`. `-o` path absoluto para evitar default
/// derivado cair no directório do file_name.
#[test]
fn cli_root_explicito() {
    let input = temp_typ("root_explicit", "= Root test\n\nOk.");
    let root = input.parent().expect("tempdir tem parent").to_path_buf();
    // The input path is relative to the current directory, as in the language.
    let output = temp_pdf("root_explicit_out");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--root")
        .arg(&root)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "exit code esperado 0 com --root explícito; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

// ── Passo 124 — Testes de disciplina CLI ─────────────────────────────
//
// Materializam invariantes estruturais (ADR-0046, ADR-0045) que
// antes só existiam como convenção. Zero código de produção tocado.

/// stdout vazio em compilação bem-sucedida (ADR-0046): tudo em
/// stderr; stdout reservado para bytes (PDF vai para ficheiro).
#[test]
fn disciplina_stdout_vazio_em_sucesso() {
    let input = temp_typ("disc_stdout_ok", "Olá");
    let output = temp_pdf("disc_stdout_ok");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    assert_eq!(result.status.code(), Some(0));
    assert!(
        result.stdout.is_empty(),
        "stdout deve estar vazio; got {:?}",
        String::from_utf8_lossy(&result.stdout)
    );

    cleanup(&[&input, &output]);
}

/// stdout vazio também em erro — diagnóstico não escapa para stdout.
#[test]
fn disciplina_stdout_vazio_em_erro() {
    let input = temp_typ("disc_stdout_err", "#variavel_desconhecida");
    let output = temp_pdf("disc_stdout_err");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    assert_eq!(result.status.code(), Some(1));
    assert!(
        result.stdout.is_empty(),
        "stdout deve estar vazio mesmo em erro; got {:?}",
        String::from_utf8_lossy(&result.stdout)
    );

    cleanup(&[&input, &output]);
}

/// PDF começa com o magic header `%PDF-`.
#[test]
fn disciplina_pdf_magic_header() {
    let input = temp_typ("disc_magic", "Olá");
    let output = temp_pdf("disc_magic");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");
    assert_eq!(result.status.code(), Some(0));

    let bytes = fs::read(&output).expect("ler PDF");
    assert!(
        bytes.starts_with(b"%PDF-"),
        "PDF deve começar com '%PDF-'; primeiros bytes: {:?}",
        &bytes[..bytes.len().min(8)]
    );

    cleanup(&[&input, &output]);
}

/// PDF termina com o trailer `%%EOF` (dentro dos últimos 16 bytes,
/// tolerando newline final).
#[test]
fn disciplina_pdf_trailer_eof() {
    let input = temp_typ("disc_eof", "Olá");
    let output = temp_pdf("disc_eof");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");
    assert_eq!(result.status.code(), Some(0));

    let bytes = fs::read(&output).expect("ler PDF");
    let tail_len = 16.min(bytes.len());
    let tail = &bytes[bytes.len() - tail_len..];
    assert!(
        tail.windows(5).any(|w| w == b"%%EOF"),
        "PDF deve conter '%%EOF' perto do fim; tail: {:?}",
        tail
    );

    cleanup(&[&input, &output]);
}

/// Compilação limpa (sem warnings nem errors) não emite nada em
/// stderr. Reforça cli_sucesso_sem_warnings com assertion total.
#[test]
fn disciplina_stderr_vazio_em_compilacao_limpa() {
    let input = temp_typ("disc_clean", "= Título\n\nTexto.");
    let output = temp_pdf("disc_clean");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(result.status.code(), Some(0));
    assert!(
        stderr.is_empty(),
        "stderr deve estar vazio em compilação limpa; got {:?}",
        stderr
    );

    cleanup(&[&input, &output]);
}

/// Exit 0 implica PDF escrito e não-vazio.
#[test]
fn disciplina_exit_zero_implica_pdf_nao_vazio() {
    let input = temp_typ("disc_nonempty", "Olá");
    let output = temp_pdf("disc_nonempty");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    assert_eq!(result.status.code(), Some(0));
    assert!(output.exists());

    let size = fs::metadata(&output).expect("metadata").len();
    assert!(size > 0, "PDF deve ter conteúdo; tamanho: {}", size);

    cleanup(&[&input, &output]);
}

/// P616: `#set text(dir: ttb)` é rejeitado com a mesma mensagem do vanilla.
#[test]
fn p616_text_dir_ttb_rejeitado() {
    let input = temp_typ("p616_ttb", "#set text(dir: ttb)\nTexto.");
    let output = temp_pdf("p616_ttb");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "esperava exit 1 para dir: ttb; stderr:\n{}",
        stderr
    );
    assert!(
        stderr.contains("text direction must be horizontal"),
        "stderr deve conter a mensagem do vanilla; got:\n{}",
        stderr
    );
    assert!(!output.exists(), "não deve criar PDF quando dir: ttb é inválido");

    cleanup(&[&input, &output]);
}

/// P616: `#set text(dir: btt)` também é rejeitado.
#[test]
fn p616_text_dir_btt_rejeitado() {
    let input = temp_typ("p616_btt", "#set text(dir: btt)\nTexto.");
    let output = temp_pdf("p616_btt");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "esperava exit 1 para dir: btt; stderr:\n{}",
        stderr
    );
    assert!(
        stderr.contains("text direction must be horizontal"),
        "stderr deve conter a mensagem do vanilla; got:\n{}",
        stderr
    );

    cleanup(&[&input, &output]);
}

/// P616: `#set text(dir: rtl)` continua a funcionar sem regressão.
#[test]
fn p616_text_dir_rtl_continua_funcionar() {
    let input =
        temp_typ("p616_rtl", "#set text(dir: rtl, lang: \"ar\", size: 20pt)\nمرحبا");
    let output = temp_pdf("p616_rtl");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 para dir: rtl; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir para dir: rtl");

    cleanup(&[&input, &output]);
}

/// Extrai um valor do pacote XMP embutido no PDF (texto plano).
fn extract_xmp_id(pdf: &[u8], tag: &str) -> Option<String> {
    let text = String::from_utf8_lossy(pdf);
    let start = text.find(&format!("<xmpMM:{tag}>"))? + tag.len() + 10;
    let end = text[start..].find(&format!("</xmpMM:{tag}>"))?;
    Some(text[start..start + end].to_string())
}

/// P617: `--document-id` fixa DocumentID; InstanceID continua aleatório.
#[test]
fn p617_document_id_fixo_instance_id_aleatorio() {
    let id = "f81d4fae-7dec-11d0-a765-00a0c91e6bf6";
    let input = temp_typ("p617_docid", "Texto.");
    let output1 = temp_pdf("p617_docid_1");
    let output2 = temp_pdf("p617_docid_2");

    for out in [&output1, &output2] {
        let result = Command::new(BIN)
            .arg(&input)
            .arg("--document-id")
            .arg(id)
            .arg("-o")
            .arg(out)
            .output()
            .expect("executar binário");

        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(
            result.status.code(),
            Some(0),
            "esperava exit 0 com --document-id; stderr:\n{}",
            stderr
        );
        assert!(out.exists(), "PDF deve existir");
    }

    let pdf1 = fs::read(&output1).expect("ler PDF 1");
    let pdf2 = fs::read(&output2).expect("ler PDF 2");

    let doc1 = extract_xmp_id(&pdf1, "DocumentID").expect("DocumentID em PDF 1");
    let doc2 = extract_xmp_id(&pdf2, "DocumentID").expect("DocumentID em PDF 2");
    let inst1 = extract_xmp_id(&pdf1, "InstanceID").expect("InstanceID em PDF 1");
    let inst2 = extract_xmp_id(&pdf2, "InstanceID").expect("InstanceID em PDF 2");

    assert_eq!(doc1, doc2, "DocumentID deve ser igual quando --document-id é o mesmo");
    assert_ne!(inst1, inst2, "InstanceID deve ser diferente em cada compilação");

    cleanup(&[&input, &output1, &output2]);
}

/// P617: sem `--document-id`, DocumentID continua aleatório (P615).
#[test]
fn p617_sem_document_id_document_id_aleatorio() {
    let input = temp_typ("p617_sem_docid", "Texto.");
    let output1 = temp_pdf("p617_sem_docid_1");
    let output2 = temp_pdf("p617_sem_docid_2");

    for out in [&output1, &output2] {
        let result = Command::new(BIN)
            .arg(&input)
            .arg("-o")
            .arg(out)
            .output()
            .expect("executar binário");

        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(
            result.status.code(),
            Some(0),
            "esperava exit 0 sem --document-id; stderr:\n{}",
            stderr
        );
        assert!(out.exists(), "PDF deve existir");
    }

    let pdf1 = fs::read(&output1).expect("ler PDF 1");
    let pdf2 = fs::read(&output2).expect("ler PDF 2");

    let doc1 = extract_xmp_id(&pdf1, "DocumentID").expect("DocumentID em PDF 1");
    let doc2 = extract_xmp_id(&pdf2, "DocumentID").expect("DocumentID em PDF 2");

    assert_ne!(doc1, doc2, "DocumentID deve ser diferente sem --document-id");

    cleanup(&[&input, &output1, &output2]);
}

/// P617: `--document-id` inválido produz erro claro.
#[test]
fn p617_document_id_invalido_erro() {
    let input = temp_typ("p617_invalid", "Texto.");
    let output = temp_pdf("p617_invalid_out");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--document-id")
        .arg("nao-e-uuid")
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(2),
        "esperava exit 2 para document-id inválido; stderr:\n{}",
        stderr
    );
    assert!(
        stderr.contains("invalid document ID"),
        "stderr deve mencionar document ID inválido; got:\n{}",
        stderr
    );
    assert!(!output.exists(), "não deve criar PDF com document-id inválido");

    cleanup(&[&input, &output]);
}

/// Ordem ratificada: errors precedem warnings no stderr (ADR-0045, adendo 2026-10-06).
/// Empty strong markup warns before the unknown binding fails.
#[test]
fn disciplina_errors_antes_de_warnings() {
    let input = temp_typ("disc_order", "**\n#variavel_desconhecida");
    let output = temp_pdf("disc_order");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "esperava exit 1 em erro de eval; stderr:\n{}",
        stderr
    );

    let warning_pos = stderr.find("warning:");
    let error_pos = stderr.find("error:");

    match (warning_pos, error_pos) {
        (Some(w), Some(e)) => {
            assert!(e < w, "error: deve aparecer antes de warning:; stderr:\n{}", stderr)
        }
        (None, _) => panic!("esperava warning no input misto; stderr:\n{}", stderr),
        (_, None) => panic!("esperava error no input misto; stderr:\n{}", stderr),
    }

    cleanup(&[&input, &output]);
}

/// P772b: erro dentro de ficheiro importado mostra o path/linha/coluna
/// do ficheiro alvo, não `<detached>` do documento principal.
#[test]
fn p772b_span_cross_file_aponta_para_ficheiro_importado() {
    let root = env::temp_dir().join(format!("typst-p772b-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("criar root temp");

    let subdir = root.join("subdir");
    fs::create_dir(&subdir).expect("criar subdir");

    let lib_path = subdir.join("lib.typ");
    fs::write(&lib_path, "#let broken(x) = x + y\n").expect("escrever lib.typ");

    let main_path = root.join("main.typ");
    fs::write(&main_path, "#import \"subdir/lib.typ\": broken\n#broken(1)\n")
        .expect("escrever main.typ");

    let output = root.join("main.pdf");

    let result = Command::new(BIN)
        .arg(&main_path)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "esperava exit 1 para erro em ficheiro importado; stderr:\n{}",
        stderr
    );
    assert!(stderr.contains("error:"), "stderr deve conter 'error:'; got:\n{}", stderr);
    assert!(
        stderr.contains("unknown variable `y`"),
        "stderr deve mencionar a variável desconhecida; got:\n{}",
        stderr
    );
    assert!(
        stderr.contains("lib.typ"),
        "stderr deve apontar para lib.typ, não para main.typ; got:\n{}",
        stderr
    );
    assert!(
        !stderr.contains("<detached>"),
        "stderr não deve conter '<detached>' para span resolvível; got:\n{}",
        stderr
    );
    assert!(
        stderr.contains(":1:"),
        "stderr deve conter linha:coluna (esperada linha 1); got:\n{}",
        stderr
    );

    let _ = fs::remove_dir_all(&root);
}

/// P772d: erro de I/O em `#import` de path relativo inexistente mostra
/// o span do path no documento principal, não `<detached>`.
#[test]
fn p772d_io_import_path_inexistente_nao_detached() {
    let input = temp_typ("p772d", "#import \"preview/nome:1.0.0\"\n");
    let output = temp_pdf("p772d_out");

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(1),
        "esperava exit 1 para path inexistente; stderr:\n{}",
        stderr
    );
    assert!(stderr.contains("error:"), "stderr deve conter 'error:'; got:\n{}", stderr);
    assert!(
        stderr.contains("file not found (searched at "),
        "stderr reports the language's file not found message; got:\n{}",
        stderr
    );
    assert!(
        !stderr.contains("<detached>"),
        "stderr não deve conter '<detached>'; got:\n{}",
        stderr
    );
    assert!(
        stderr.contains(":1:"),
        "stderr deve conter linha:coluna do path no doc principal; got:\n{}",
        stderr
    );

    cleanup(&[&input, &output]);
}

// ── P819 — plugin.transition + mensagens/spans de plugin (e2e, host wasmi
// real). Fixture: módulo mutável de 274 B (fonte WAT em temp/p819/mut-ascii.wat
// — protocolo typst_env): exporta `add` (1 arg; incrementa o byte 0 da
// memória) e `get` (devolve o byte 0, inicial "a" via data segment). ─────────

/// `temp/p819/mut-ascii.wasm` (274 B), embebido para o teste ser auto-contido.
const P819_MUT_WASM: &[u8] = &[
    0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x13, 0x04, 0x60, 0x01, 0x7f,
    0x00, 0x60, 0x02, 0x7f, 0x7f, 0x00, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01,
    0x7f, 0x02, 0x6e, 0x02, 0x09, 0x74, 0x79, 0x70, 0x73, 0x74, 0x5f, 0x65, 0x6e, 0x76,
    0x2a, 0x77, 0x61, 0x73, 0x6d, 0x5f, 0x6d, 0x69, 0x6e, 0x69, 0x6d, 0x61, 0x6c, 0x5f,
    0x70, 0x72, 0x6f, 0x74, 0x6f, 0x63, 0x6f, 0x6c, 0x5f, 0x77, 0x72, 0x69, 0x74, 0x65,
    0x5f, 0x61, 0x72, 0x67, 0x73, 0x5f, 0x74, 0x6f, 0x5f, 0x62, 0x75, 0x66, 0x66, 0x65,
    0x72, 0x00, 0x00, 0x09, 0x74, 0x79, 0x70, 0x73, 0x74, 0x5f, 0x65, 0x6e, 0x76, 0x29,
    0x77, 0x61, 0x73, 0x6d, 0x5f, 0x6d, 0x69, 0x6e, 0x69, 0x6d, 0x61, 0x6c, 0x5f, 0x70,
    0x72, 0x6f, 0x74, 0x6f, 0x63, 0x6f, 0x6c, 0x5f, 0x73, 0x65, 0x6e, 0x64, 0x5f, 0x72,
    0x65, 0x73, 0x75, 0x6c, 0x74, 0x5f, 0x74, 0x6f, 0x5f, 0x68, 0x6f, 0x73, 0x74, 0x00,
    0x01, 0x03, 0x03, 0x02, 0x02, 0x03, 0x05, 0x03, 0x01, 0x00, 0x01, 0x07, 0x16, 0x03,
    0x06, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x02, 0x00, 0x03, 0x61, 0x64, 0x64, 0x00,
    0x02, 0x03, 0x67, 0x65, 0x74, 0x00, 0x03, 0x0a, 0x2b, 0x02, 0x1e, 0x00, 0x41, 0x00,
    0x41, 0x00, 0x2d, 0x00, 0x00, 0x41, 0x01, 0x6a, 0x3a, 0x00, 0x00, 0x41, 0x80, 0x20,
    0x10, 0x00, 0x41, 0x80, 0xc0, 0x00, 0x41, 0x00, 0x10, 0x01, 0x41, 0x00, 0x0b, 0x0a,
    0x00, 0x41, 0x00, 0x41, 0x01, 0x10, 0x01, 0x41, 0x00, 0x0b, 0x0b, 0x07, 0x01, 0x00,
    0x41, 0x00, 0x0b, 0x01, 0x61, 0x00, 0x2b, 0x04, 0x6e, 0x61, 0x6d, 0x65, 0x01, 0x1a,
    0x02, 0x00, 0x0a, 0x77, 0x72, 0x69, 0x74, 0x65, 0x5f, 0x61, 0x72, 0x67, 0x73, 0x01,
    0x0b, 0x73, 0x65, 0x6e, 0x64, 0x5f, 0x72, 0x65, 0x73, 0x75, 0x6c, 0x74, 0x02, 0x08,
    0x01, 0x02, 0x01, 0x00, 0x03, 0x6c, 0x65, 0x6e,
];

/// Escreve um ficheiro auxiliar (wasm) no temp_dir com nome único por pid.
fn temp_file(name: &str, bytes: &[u8]) -> PathBuf {
    let mut path = env::temp_dir();
    path.push(format!("typst-passo-819-{}-{}", name, std::process::id()));
    fs::write(&path, bytes).expect("escrever ficheiro auxiliar temporário");
    path
}

/// Corre o binário sobre `content` e devolve (status, stderr).
fn run_doc(name: &str, content: &str) -> (std::process::ExitStatus, String) {
    let input = temp_typ(name, content);
    let output = temp_pdf(name);
    let result = Command::new(BIN)
        .arg(&input)
        .arg(&output)
        .output()
        .expect("executar binário");
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    cleanup(&[&input, &output]);
    (result.status, stderr)
}

#[test]
fn cli_plugin_transition_caminho_feliz_p819() {
    let wasm = temp_file("mut.wasm", P819_MUT_WASM);
    let wasm_name = wasm.file_name().unwrap().to_string_lossy().into_owned();
    // base fica inalterado ("a"); cada transition observa a mutação
    // acumulada ("b", "c"). O arg de `add` é `bytes` vindo de `get()`
    // (o construtor `bytes()` ainda não existe — achado transversal P810).
    let doc = format!(
        "#let base = plugin(\"{wasm_name}\")\n\
         #let m1 = plugin.transition(base.add, base.get())\n\
         #let m2 = plugin.transition(m1.add, base.get())\n\
         #str(base.get())#str(m1.get())#str(m2.get())"
    );
    let (status, stderr) = run_doc("transition-ok", &doc);
    assert_eq!(status.code(), Some(0), "exit 0 esperado; stderr:\n{stderr}");
    cleanup(&[&wasm]);
}

#[test]
fn cli_plugin_mensagens_e_spans_verbatim_p819() {
    let wasm = temp_file("mut2.wasm", P819_MUT_WASM);
    let wasm_name = wasm.file_name().unwrap().to_string_lossy().into_owned();
    let garbage = temp_file("garbage.wasm", b"isto nao e um modulo wasm de certeza");
    let garbage_name = garbage.file_name().unwrap().to_string_lossy().into_owned();

    let cases: Vec<(String, &str)> = vec![
        // t5 — tipo do argumento de plugin()
        ("#plugin(42)".into(), "error: expected path, string, or bytes, found integer"),
        // t2 — ficheiro inexistente (verbatim de L3, formato FileError vanilla)
        (
            "#plugin(\"nao-existe-p819.wasm\")".into(),
            "error: file not found (searched at",
        ),
        // t3 — parse WASM: texto wasmi sem a feature `wat` (alinhamento P819)
        (
            format!("#plugin(\"{garbage_name}\")"),
            "error: failed to load WebAssembly module (magic header not detected",
        ),
        // t6 — argumento não-bytes na chamada
        (
            format!("#let p = plugin(\"{wasm_name}\")\n#p.get(1)"),
            "error: expected bytes, found integer",
        ),
        // tm3 — transition sem args
        ("#plugin.transition()".into(), "error: missing argument: func"),
        // tm4 — transition com não-função
        ("#plugin.transition(42)".into(), "error: expected function, found integer"),
        // tm5 — transition com função nativa (não-plugin)
        ("#plugin.transition(plugin)".into(), "error: expected plugin function"),
        // tm6 — transition com arg não-bytes
        (
            format!("#let p = plugin(\"{wasm_name}\")\n#plugin.transition(p.get, 1)"),
            "error: expected bytes, found integer",
        ),
    ];

    for (i, (doc, expected)) in cases.iter().enumerate() {
        let (status, stderr) = run_doc(&format!("p819case{i}"), doc);
        assert_eq!(
            status.code(),
            Some(1),
            "caso {i}: exit 1 esperado; stderr:\n{stderr}",
        );
        assert!(
            stderr.contains(expected),
            "caso {i}: stderr deve conter `{expected}`; got:\n{stderr}",
        );
        assert!(
            !stderr.contains("<detached>"),
            "caso {i}: stderr não deve conter '<detached>' (span do callsite); got:\n{stderr}",
        );
    }

    cleanup(&[&wasm, &garbage]);
}

// ── P866 — detecção de formato de saída pela extensão ───────────────────────

#[test]
fn p1163_eval_symbol_json_preserva_grapheme_integral() {
    for (expression, expected) in
        [("emoji.heart", "\"❤️\"\n"), ("symbol(\"👩‍💻\")", "\"👩‍💻\"\n")]
    {
        let result = Command::new(BIN)
            .args(["eval", expression, "--format", "json"])
            .output()
            .expect("executar typst eval");
        assert_eq!(
            result.status.code(),
            Some(0),
            "stderr: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn p1163_eval_symbol_raw_nomeia_tipo_publico() {
    let result = Command::new(BIN)
        .args(["eval", "emoji.heart", "--format", "raw"])
        .output()
        .expect("executar typst eval");
    assert_eq!(result.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("cannot print symbol in raw format"), "{stderr}");
    assert!(stderr.contains("only supports strings and bytes"), "{stderr}");
}

/// Cria um path de output com a extensão pedida (não cria ficheiro).
fn temp_output_with_ext(name: &str, ext: &str) -> PathBuf {
    let mut path = env::temp_dir();
    path.push(format!("typst-passo-866-{}-{}.{}", name, std::process::id(), ext));
    path
}

/// Remove ficheiro se existir, ignorando erros.
fn remove_if_exists(path: &PathBuf) {
    let _ = fs::remove_file(path);
}

#[test]
fn p870_output_png_gera_png_valido() {
    let input = temp_typ("png_ok", "Texto.");
    let output = temp_output_with_ext("png_ok", "png");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 para output .png; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "deve criar ficheiro .png em {}", output.display());
    let bytes = fs::read(&output).expect("ler png");
    assert!(
        bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]),
        "ficheiro deve começar com magic bytes PNG"
    );

    cleanup(&[&input, &output]);
}

#[test]
fn p870_output_svg_gera_svg_valido() {
    let input = temp_typ("svg_ok", "Texto.");
    let output = temp_output_with_ext("svg_ok", "svg");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 para output .svg; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "deve criar ficheiro .svg em {}", output.display());
    let text = fs::read_to_string(&output).expect("ler svg");
    assert!(text.contains("<svg"), "SVG deve conter elemento <svg");
    assert!(text.contains("</svg>"), "SVG deve conter </svg>");

    cleanup(&[&input, &output]);
}

#[test]
fn p870_format_flag_png_vence_extensao_pdf() {
    let input = temp_typ("format_flag_png", "Texto.");
    let output = temp_output_with_ext("format_flag_png", "pdf");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--format")
        .arg("png")
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 quando --format png é usado; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "deve criar ficheiro de output quando --format png é usado");
    let bytes = fs::read(&output).expect("ler output");
    assert!(
        bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]),
        "conteúdo deve ser PNG independentemente da extensão .pdf"
    );

    cleanup(&[&input, &output]);
}

#[test]
fn p870_format_flag_svg_vence_extensao_pdf() {
    let input = temp_typ("format_flag_svg", "Texto.");
    let output = temp_output_with_ext("format_flag_svg", "pdf");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--format")
        .arg("svg")
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 quando --format svg é usado; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "deve criar ficheiro de output quando --format svg é usado");
    let text = fs::read_to_string(&output).expect("ler output");
    assert!(
        text.contains("<svg"),
        "conteúdo deve ser SVG independentemente da extensão .pdf"
    );

    cleanup(&[&input, &output]);
}

#[test]
fn p866_output_pdf_continua_funcionar() {
    let input = temp_typ("pdf_ok", "Texto.");
    let output = temp_output_with_ext("pdf_ok", "pdf");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 para output .pdf; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    let bytes = fs::read(&output).expect("ler PDF");
    assert!(
        bytes.starts_with(b"%PDF-"),
        "PDF deve começar com '%PDF-'; primeiros bytes: {:?}",
        &bytes[..bytes.len().min(8)]
    );

    cleanup(&[&input, &output]);
}

#[test]
fn p866_format_flag_pdf_continua_funcionar() {
    let input = temp_typ("format_flag_pdf", "Texto.");
    let output = temp_output_with_ext("format_flag_pdf", "pdf");
    remove_if_exists(&output);

    let result = Command::new(BIN)
        .arg(&input)
        .arg("--format")
        .arg("pdf")
        .arg("-o")
        .arg(&output)
        .output()
        .expect("executar binário");

    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(
        result.status.code(),
        Some(0),
        "esperava exit 0 para --format pdf; stderr:\n{}",
        stderr
    );
    assert!(output.exists(), "PDF deve existir em {}", output.display());

    cleanup(&[&input, &output]);
}

#[test]
fn p1166_html_feature_gate_e_elem_vertical() {
    let input =
        temp_typ("p1166-html", "#html.elem(\"article\", attrs: (lang: \"pt\"))[Olá]");
    let output = temp_output_with_ext("p1166-html", "html");
    remove_if_exists(&output);

    let off = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html"])
        .output()
        .unwrap();
    assert_eq!(off.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&off.stderr)
        .contains("html export is only available when `--features html` is passed"));
    assert!(!output.exists());

    let on = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(on.status.code(), Some(0), "{}", String::from_utf8_lossy(&on.stderr));
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains("<article lang=\"pt\">Olá</article>"));

    cleanup(&[&input, &output]);
}

#[test]
fn p1166_eval_html_feature_off_on() {
    let off = Command::new(BIN)
        .args(["eval", "repr(type(html))", "--format", "raw"])
        .output()
        .unwrap();
    assert_eq!(off.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&off.stderr).contains(
        "cannot access variable `html` because the `html` feature is not enabled"
    ));

    let on = Command::new(BIN)
        .args([
            "eval",
            "repr(html.elem(\"article\")[Olá])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(on.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&on.stdout),
        "elem(tag: \"article\", body: [Olá])"
    );
}

#[test]
fn p1168_html_typed_batch_repr_and_dom() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr((html.div(), html.span[x], html.p(id: \"p\", class: (\"a\", \"b\"), hidden: true)[x], html.h1[x], html.h2[x], html.h3[x], html.h4[x], html.h5[x], html.h6[x], html.strong[x], html.em[x], html.ul[x]))",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    let repr = String::from_utf8_lossy(&eval.stdout);
    assert_eq!(
        repr,
        r#"(
  elem(tag: "div", body: none),
  elem(tag: "span", body: [x]),
  elem(
    tag: "p",
    attrs: (id: "p", class: "a b", hidden: ""),
    body: [x],
  ),
  elem(tag: "h1", body: [x]),
  elem(tag: "h2", body: [x]),
  elem(tag: "h3", body: [x]),
  elem(tag: "h4", body: [x]),
  elem(tag: "h5", body: [x]),
  elem(tag: "h6", body: [x]),
  elem(tag: "strong", body: [x]),
  elem(tag: "em", body: [x]),
  elem(tag: "ul", body: [x]),
)"#
    );

    let input = temp_typ(
        "p1168-html-typed",
        "#html.div(hidden: true)[#html.h1[H]#html.p[P #html.strong[S] #html.em[E] #html.span[X]]#html.ul[U]]",
    );
    let output = temp_output_with_ext("p1168-html-typed", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<div hidden><h1>H</h1><p>P <strong>S</strong> <em>E</em> <span>X</span></p><ul>U</ul></div>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1169_1_html_ol_li_repr_casts_e_dom() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.ol(id: \"o\", start: -2, reversed: true, type: \"A\")[#html.li(value: 3)[X]])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    let repr = String::from_utf8_lossy(&eval.stdout);
    assert!(repr.contains("tag: \"ol\""));
    assert!(
        repr.contains("attrs: (id: \"o\", start: \"-2\", reversed: \"\", type: \"A\")")
    );
    assert!(repr.contains("tag: \"li\""));
    assert!(repr.contains("attrs: (value: \"3\")"));

    let input = temp_typ(
        "p1169-1-html-lists",
        "#html.ol(id: \"o\", start: 2, reversed: true, type: \"A\")[#html.li(value: 3)[X]#html.li[Y #html.strong[Z]]]",
    );
    let output = temp_output_with_ext("p1169-1-html-lists", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<ol id=\"o\" start=\"2\" reversed type=\"A\"><li value=\"3\">X</li><li>Y <strong>Z</strong></li></ol>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1170_1_html_a_repr_casts_e_dom_aninhado() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.a(id: \"k\", download: \"d\", href: \"/x\", hreflang: \"pt\", ping: (\"/p1\", \"/p2\"), referrerpolicy: none, rel: (\"noopener\", \"noreferrer\"), target: \"named\", type: \"text/plain\")[X])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    let repr = String::from_utf8_lossy(&eval.stdout);
    assert!(repr.contains("tag: \"a\""));
    assert!(repr.contains("ping: \"/p1 /p2\""));
    assert!(repr.contains("referrerpolicy: \"\""));
    assert!(repr.contains("rel: \"noopener noreferrer\""));
    assert!(repr.contains("target: \"named\""));

    let input = temp_typ(
        "p1170-1-html-a",
        "#html.div[#html.a(id: \"k\", href: \"x&y\", rel: (\"noopener\", \"noreferrer\"), target: \"_blank\")[X #html.strong[Z]]]",
    );
    let output = temp_output_with_ext("p1170-1-html-a", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<div><a id=\"k\" href=\"x&amp;y\" rel=\"noopener noreferrer\" target=\"_blank\">X <strong>Z</strong></a></div>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1171_1_html_br_void_e_whitespace_dom() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.br(id: \"b\"))",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        "elem(tag: \"br\", attrs: (id: \"b\"))"
    );

    let input = temp_typ(
        "p1171-1-html-br",
        "#html.div[\n  A\n  #html.br()\n  B\n  #html.span[C]\n  #html.span[D]\n]",
    );
    let output = temp_output_with_ext("p1171-1-html-br", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains("<div>A<br>B <span>C</span> <span>D</span></div>"));
    assert!(!html.contains("</br>"));
    cleanup(&[&input, &output]);
}

#[test]
fn p1172_1_html_agrupa_phrasing_no_topo() {
    let input = temp_typ(
        "p1172-1-html-phrasing",
        "#html.span[A]\n#html.div[B]\n#html.a[C]\n\n#html.elem(\"a\")[D]",
    );
    let output = temp_output_with_ext("p1172-1-html-phrasing", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(
        html.contains("<p><span>A</span></p><div>B</div><p><a>C</a></p><p><a>D</a></p>")
    );
    cleanup(&[&input, &output]);
}

#[test]
fn p1173_1_html_lote_global_only_2_e_whitespace_block() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.abbr(id: \"sigla\", hidden: true)[A])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "abbr",
  attrs: (id: "sigla", hidden: ""),
  body: [A],
)"#
    );

    let input = temp_typ(
        "p1173-1-html-global-only-2",
        "#html.article(id: \"art\")[#html.address[Addr] #html.aside[Side]]\n#html.p[#html.abbr[A]#html.b[B]#html.bdi[C]#html.bdo[D]#html.cite[E]#html.code[F]#html.dfn[G]#html.i[H]#html.kbd[I]]",
    );
    let output = temp_output_with_ext("p1173-1-html-global-only-2", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<article id=\"art\"><address>Addr</address><aside>Side</aside></article><p><abbr>A</abbr><b>B</b><bdi>C</bdi><bdo>D</bdo><cite>E</cite><code>F</code><dfn>G</dfn><i>H</i><kbd>I</kbd></p>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1174_1_html_lote_global_only_3() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.mark(id: \"m\", hidden: true)[M])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "mark",
  attrs: (id: "m", hidden: ""),
  body: [M],
)"#
    );

    let input = temp_typ(
        "p1174-1-html-global-only-3",
        "#html.dl[#html.dt[Term] #html.dd[Definition]]\n#html.figure[#html.figcaption[Caption]]\n#html.header[Head]\n#html.hgroup[#html.h1[Title]]\n#html.main[#html.legend[Legend] #html.menu[Menu] #html.mark[Marked]]\n#html.footer[Foot]",
    );
    let output = temp_output_with_ext("p1174-1-html-global-only-3", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<dl><dt>Term</dt><dd>Definition</dd></dl><figure><figcaption>Caption</figcaption></figure><header>Head</header><hgroup><h1>Title</h1></hgroup><main><legend>Legend</legend><menu>Menu</menu><mark>Marked</mark></main><footer>Foot</footer>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1175_1_html_lote_global_only_4_e_espaco_protegido() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.picture(id: \"pic\", hidden: true)[P])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "picture",
  attrs: (id: "pic", hidden: ""),
  body: [P],
)"#
    );

    let input = temp_typ(
        "p1175-1-html-global-only-4",
        "#html.nav[#html.section[Section]]\n#html.picture()\n#html.picture[]\n#html.pre[A B]\n#html.search[Search]\n#html.s[S]#html.samp[Samp]#html.small[Small]#html.sub[Sub]#html.sup[Sup]#html.u[U]#html.var[Var]",
    );
    let output = temp_output_with_ext("p1175-1-html-global-only-4", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<nav><section>Section</section></nav><p><picture></picture><span style=\"white-space: pre-wrap\">&#x20;</span><picture></picture></p><pre>A B</pre><search>Search</search><p><s>S</s><samp>Samp</samp><small>Small</small><sub>Sub</sub><sup>Sup</sup><u>U</u><var>Var</var></p>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1176_1_html_lote_residual_normal() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.summary(id: \"s\", hidden: true)[S])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "summary",
  attrs: (id: "s", hidden: ""),
  body: [S],
)"#
    );

    let input = temp_typ(
        "p1176-1-html-residual-normal",
        "#html.span[A]#html.datalist[Hidden]#html.noscript[Fallback]#html.span[B]\n#html.summary[Top]\n#html.elem(\"details\")[#html.summary[Inside] Body]",
    );
    let output = temp_output_with_ext("p1176-1-html-residual-normal", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<p><span>A</span></p><datalist>Hidden</datalist><p><noscript>Fallback</noscript><span>B</span></p><summary>Top</summary><details><summary>Inside</summary>Body</details>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1177_1_html_familia_ruby() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.ruby(id: \"r\", hidden: true)[R])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "ruby",
  attrs: (id: "r", hidden: ""),
  body: [R],
)"#
    );

    let input = temp_typ(
        "p1177-1-html-ruby",
        "#html.ruby[A #html.rt[T]]\n#html.ruby[A #html.span[X] B]\n#html.ruby[#html.rp[(] #html.rt[T] #html.rp[)]]\n#html.rp[P]\n#html.rt[T]",
    );
    let output = temp_output_with_ext("p1177-1-html-ruby", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains(
        "<p><ruby>A <rt>T</rt></ruby> <ruby>A <span>X</span> B</ruby> <ruby><rp>(</rp><rt>T</rt><rp>)</rp></ruby></p><rp>P</rp><rt>T</rt>"
    ));
    cleanup(&[&input, &output]);
}

#[test]
fn p1178_1_html_familia_documento() {
    let eval = Command::new(BIN)
        .args([
            "eval",
            "repr(html.title(id: \"t\", hidden: true)[T])",
            "--format",
            "raw",
            "--features",
            "html",
        ])
        .output()
        .unwrap();
    assert_eq!(eval.status.code(), Some(0), "{}", String::from_utf8_lossy(&eval.stderr));
    assert_eq!(
        String::from_utf8_lossy(&eval.stdout),
        r#"elem(
  tag: "title",
  attrs: (id: "t", hidden: ""),
  body: [T],
)"#
    );

    let input = temp_typ(
        "p1178-1-html-documento",
        "#html.html(lang: \"pt\")[#html.head[#html.title[#text(\"A  B\\nC & < > \\\"\")]]#html.body[B]]",
    );
    let output = temp_output_with_ext("p1178-1-html-documento", "html");
    remove_if_exists(&output);
    let compiled = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_eq!(
        compiled.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    assert_eq!(
        fs::read_to_string(&output).unwrap(),
        "<!DOCTYPE html><html lang=\"pt\"><head><title>A  B\nC &amp; &lt; > \"</title></head><body>B</body></html>"
    );
    cleanup(&[&input, &output]);

    let invalid = temp_typ("p1178-1-html-documento-invalido", "A#html.body[B]");
    let invalid_output = temp_output_with_ext("p1178-1-html-documento-invalido", "html");
    remove_if_exists(&invalid_output);
    let failed = Command::new(BIN)
        .args(["compile"])
        .arg(&invalid)
        .arg(&invalid_output)
        .args(["--format", "html", "--features", "html"])
        .output()
        .unwrap();
    assert_ne!(failed.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&failed.stderr)
        .contains("`<body>` element must be the only element in the document"));
    cleanup(&[&invalid, &invalid_output]);
}

#[test]
fn p1285_query_stdin_transporta_yaml_ate_stdout() {
    let mut child = Command::new(BIN)
        .args(["query", "-", "metadata", "--field", "value", "--one", "--format", "yaml"])
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("executar query por stdin");
    child
        .stdin
        .take()
        .expect("stdin do child")
        .write_all(b"#metadata((name: \"x\", n: 2))\n")
        .expect("escrever source Typst em stdin");

    let output = child.wait_with_output().expect("aguardar query");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "name: x\nn: 2\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("subcommand is deprecated"),
        "warning esperado em stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn p1359_compile_pdf(name: &str, flags: &[&str]) -> (std::process::Output, Vec<u8>) {
    let input = temp_typ(name, "$x$");
    let output = temp_pdf(name);
    let result = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(flags)
        .output()
        .expect("executar compile P1359");
    let pdf = fs::read(&output).unwrap_or_default();
    cleanup(&[&input, &output]);
    (result, pdf)
}

fn p1359_has_tagged_pdf_morphology(pdf: &[u8]) -> bool {
    let raw = String::from_utf8_lossy(pdf);
    raw.contains("/StructTreeRoot")
        && raw.contains("/MarkInfo")
        && raw.contains("/Marked true")
}

#[test]
fn p1359_pdf_tagged_requires_equals_and_rejects_invalid_values() {
    let input = temp_typ("p1359-diagnostics", "$x$");
    let output = temp_pdf("p1359-diagnostics");
    let cases: &[(&[&str], &str)] = &[
        (&["--pdf-tagged", "false"], "unexpected argument 'false'"),
        (&["--pdf-tagged=maybe"], "invalid value 'maybe'"),
        (&["--pdf-tagged="], "a value is required"),
    ];

    for (flags, expected) in cases {
        let result = Command::new(BIN)
            .args(["compile"])
            .arg(&input)
            .arg(&output)
            .args(*flags)
            .output()
            .expect("executar diagnóstico P1359");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(2), "stderr:\n{stderr}");
        assert!(stderr.contains(expected), "esperava {expected:?}; stderr:\n{stderr}");
        assert!(!output.exists(), "CLI inválido não pode produzir PDF");
    }

    cleanup(&[&input, &output]);
}

#[test]
fn p1359_pdf_tagged_default_moderno_legado_e_precedencia() {
    let cases: &[(&str, &[&str], bool)] = &[
        ("p1359-default", &[], true),
        ("p1359-modern-true", &["--pdf-tagged=true"], true),
        ("p1359-modern-false", &["--pdf-tagged=false"], false),
        ("p1359-legacy-false", &["--no-pdf-tags"], false),
        ("p1359-modern-wins", &["--no-pdf-tags", "--pdf-tagged=true"], true),
    ];

    for (name, flags, expected_tagged) in cases {
        let (result, pdf) = p1359_compile_pdf(name, flags);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(0), "flags={flags:?}; stderr:\n{stderr}");
        assert_eq!(
            p1359_has_tagged_pdf_morphology(&pdf),
            *expected_tagged,
            "morfologia inesperada para flags={flags:?}"
        );
    }
}

#[test]
fn p1359_pdf_tagged_e_compact_sao_ortogonais() {
    let (tagged_result, tagged) =
        p1359_compile_pdf("p1359-compact-tagged", &["--compact", "--pdf-tagged=true"]);
    let (untagged_result, untagged) =
        p1359_compile_pdf("p1359-compact-untagged", &["--compact", "--pdf-tagged=false"]);
    assert_eq!(tagged_result.status.code(), Some(0));
    assert_eq!(untagged_result.status.code(), Some(0));
    assert!(p1359_has_tagged_pdf_morphology(&tagged));
    assert!(!p1359_has_tagged_pdf_morphology(&untagged));
    for pdf in [&tagged, &untagged] {
        let raw = String::from_utf8_lossy(pdf);
        assert!(!raw.contains("/ColorSpace"), "--compact deve permanecer ativo");
        assert!(!raw.contains("/ICCBased"), "--compact deve permanecer ativo");
    }
}

#[test]
fn p1359_pdf_tagged_e_neutro_para_png() {
    let input = temp_typ("p1359-png-neutral", "Texto.");
    let output = temp_output_with_ext("p1359-png-neutral", "png");
    remove_if_exists(&output);
    let result = Command::new(BIN)
        .args(["compile"])
        .arg(&input)
        .arg(&output)
        .args(["--format", "png", "--pdf-tagged=false"])
        .output()
        .expect("executar PNG P1359");
    let bytes = fs::read(&output).unwrap_or_default();
    cleanup(&[&input, &output]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(bytes.starts_with(&[0x89, 0x50, 0x4e, 0x47]));
}

fn p1485_fixture(name: &str, source: &str) -> (WatchFixture, PathBuf, PathBuf) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = env::temp_dir()
        .join(format!("typst-p1485-{name}-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let input = root.join("main.typ");
    let output = root.join("bundle");
    fs::write(&input, source).unwrap();
    (WatchFixture(root), input, output)
}

fn p1485_compile(
    input: &PathBuf,
    output: &PathBuf,
    features: &str,
) -> std::process::Output {
    Command::new(BIN)
        .arg("compile")
        .arg(input)
        .arg(output)
        .args(["--format", "bundle", "--features", features])
        .output()
        .unwrap()
}

fn p1485_http_get(port: u16, path: &str) -> Option<Vec<u8>> {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream =
        TcpStream::connect_timeout(&address, Duration::from_millis(200)).ok()?;
    stream.set_read_timeout(Some(Duration::from_millis(500))).ok()?;
    stream
        .write_all(
            format!(
                "GET {path} HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .ok()?;
    let mut response = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(size) => response.extend_from_slice(&chunk[..size]),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                break
            }
            Err(_) => return None,
        }
    }
    (!response.is_empty()).then_some(response)
}

fn p1485_http_body(response: &[u8]) -> &[u8] {
    let boundary = response.windows(4).position(|window| window == b"\r\n\r\n").unwrap();
    &response[boundary + 4..]
}

fn p1485_free_port() -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.local_addr().unwrap().port()
}

#[test]
fn p1485_bundle_mistura_documentos_e_preserva_asset_byte_exato() {
    let (_fixture, input, output) = p1485_fixture(
        "mixed",
        "#asset(\"assets/./raw.bin\", bytes((0, 255, 10)))\n\
         #asset(\"assets/../style.css\", \"café\")\n\
         #document(\"pdf/a.pdf\")[Hello]\n\
         #document(\"svg/b.svg\")[Hello]\n\
         #document(\"png/c.png\")[Hello]\n\
         #document(\"web/index.html\")[Hello]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(0), "{stderr}");
    assert!(stderr.contains("bundle export is experimental"), "{stderr}");
    assert_eq!(fs::read(output.join("assets/raw.bin")).unwrap(), [0, 255, 10]);
    assert_eq!(fs::read(output.join("style.css")).unwrap(), "café".as_bytes());
    let pdf = fs::read(output.join("pdf/a.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF-"), "PDF ausente ou inválido");
    let pdf_tail = &pdf[pdf.len().saturating_sub(16)..];
    assert!(pdf_tail.windows(5).any(|window| window == b"%%EOF"), "PDF truncado");
    let svg = fs::read_to_string(output.join("svg/b.svg")).unwrap();
    assert!(svg.contains("<svg") && svg.contains("</svg>"), "{svg}");
    let png = fs::read(output.join("png/c.png")).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "PNG ausente ou inválido");
    let html = fs::read_to_string(output.join("web/index.html")).unwrap();
    assert!(html.contains("Hello"), "{html}");
}

#[test]
fn p1485_bundle_rejeita_entradas_invalidas_sem_publicar_arvore() {
    for (name, source, features, diagnostic) in [
        ("no-feature", "#asset(\"a\", \"x\")", "html", "bundle export is only available"),
        (
            "duplicate",
            "#asset(\"a/../x.txt\", \"one\")\n#asset(\"x.txt\", \"two\")",
            "bundle",
            "occurs multiple times in the bundle",
        ),
        (
            "mixed-duplicate",
            "#asset(\"x.pdf\", \"one\")\n#document(\"./x.pdf\")[Two]",
            "bundle",
            "occurs multiple times in the bundle",
        ),
        (
            "escape",
            "#asset(\"../outside.txt\", \"x\")",
            "bundle",
            "would escape the bundle root",
        ),
        (
            "top-level",
            "Loose text",
            "bundle",
            "text is not allowed at the top-level in bundle export",
        ),
        (
            "unknown-format",
            "#document(\"x.weird\")[X]",
            "bundle",
            "unknown document format",
        ),
        ("html-feature", "#document(\"index.html\")[X]", "bundle", "html"),
    ] {
        let (_fixture, input, output) = p1485_fixture(name, source);
        let result = p1485_compile(&input, &output, features);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(result.status.code(), Some(0), "{name}: {stderr}");
        assert!(stderr.contains(diagnostic), "{name}: {stderr}");
        assert!(!output.exists(), "{name}: bundle parcial publicado");
    }

    let (_fixture, input, output) = p1485_fixture("outside", "#asset(\"x.txt\", \"x\")");
    let result = Command::new(BIN)
        .arg("compile")
        .arg(&input)
        .arg(output.with_extension("pdf"))
        .args(["--format", "pdf", "--features", "bundle"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(result.status.code(), Some(0), "{stderr}");
    assert!(
        stderr.contains("assets are only supported in the bundle target"),
        "{stderr}"
    );
}

#[test]
fn p1485_bundle_default_output_e_stdout() {
    let (_fixture, input, output) =
        p1485_fixture("default", "#asset(\"a.txt\", \"exact\")");
    let result = Command::new(BIN)
        .arg("compile")
        .arg(&input)
        .args(["--format", "bundle", "--features", "bundle"])
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let default_output = input.with_extension("");
    assert_eq!(fs::read(default_output.join("a.txt")).unwrap(), b"exact");
    assert!(!output.exists());

    let stdout = Command::new(BIN)
        .arg("compile")
        .arg(&input)
        .arg("-")
        .args(["--format", "bundle", "--features", "bundle"])
        .output()
        .unwrap();
    assert_ne!(stdout.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&stdout.stderr)
        .contains("cannot write bundle to standard output"));
    assert!(stdout.stdout.is_empty());
}

#[test]
fn p1485_watch_bundle_http_reload_e_preserva_snapshot_apos_erro() {
    let (_fixture, input, output) = p1485_fixture(
        "watch-http",
        "#asset(\"raw.bin\", bytes((0, 255, 10)))\n\
         #document(\"index.html\")[First]\n\
         #document(\"dir/index.html\")[Nested]",
    );
    let port = p1485_free_port();
    let mut child = Command::new(BIN)
        .arg("watch")
        .arg(&input)
        .arg(&output)
        .args(["--format", "bundle", "--features", "bundle,html", "--port"])
        .arg(port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stderr = child.stderr.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    let log_reader = thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let mut watch = WatchedChild(child);
    wait_until(&mut watch, "bundle inicial e servidor", Duration::from_secs(20), || {
        output.join("raw.bin").exists()
            && p1485_http_get(port, "/index.html").is_some_and(|response| {
                response.starts_with(b"HTTP/1.1 200")
                    || response.starts_with(b"HTTP/1.0 200")
            })
    });
    let initial = p1485_http_get(port, "/").unwrap();
    assert!(initial.starts_with(b"HTTP/1.1 200") || initial.starts_with(b"HTTP/1.0 200"));
    assert!(String::from_utf8_lossy(p1485_http_body(&initial)).contains("EventSource"));
    let disk = fs::read(output.join("index.html")).unwrap();
    assert!(!String::from_utf8_lossy(&disk).contains("EventSource"));
    let raw = p1485_http_get(port, "/raw.bin").unwrap();
    assert_eq!(p1485_http_body(&raw), [0, 255, 10]);
    assert!(String::from_utf8_lossy(&raw)
        .to_ascii_lowercase()
        .contains("application/octet-stream"));
    assert!(
        p1485_http_get(port, "/missing").unwrap().starts_with(b"HTTP/1.1 404")
            || p1485_http_get(port, "/missing").unwrap().starts_with(b"HTTP/1.0 404")
    );
    let redirect = p1485_http_get(port, "/dir").unwrap();
    assert!(
        redirect.starts_with(b"HTTP/1.1 301") || redirect.starts_with(b"HTTP/1.0 301")
    );
    let nested = p1485_http_get(port, "/dir/").unwrap();
    assert!(String::from_utf8_lossy(p1485_http_body(&nested)).contains("Nested"));

    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let mut sse = TcpStream::connect_timeout(&address, Duration::from_secs(2)).unwrap();
    sse.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    sse.write_all(
        b"GET /__events HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n",
    )
    .unwrap();
    let mut prelude = [0u8; 1024];
    let size = sse.read(&mut prelude).unwrap();
    assert!(String::from_utf8_lossy(&prelude[..size]).contains("200"));
    fs::write(
        &input,
        "#asset(\"raw.bin\", bytes((1, 2, 3)))\n#document(\"index.html\")[Second]",
    )
    .unwrap();
    wait_until(&mut watch, "republicação bundle", Duration::from_secs(20), || {
        fs::read(output.join("raw.bin")).is_ok_and(|bytes| bytes == [1, 2, 3])
    });
    let mut event = Vec::new();
    let mut buffer = [0u8; 1024];
    while !String::from_utf8_lossy(&event).contains("reload") {
        let count = sse.read(&mut buffer).expect("evento SSE após republicação");
        assert_ne!(count, 0, "SSE fechou antes do reload");
        event.extend_from_slice(&buffer[..count]);
    }
    let last_disk = fs::read(output.join("index.html")).unwrap();
    let last_http = p1485_http_get(port, "/index.html").unwrap();
    assert!(String::from_utf8_lossy(p1485_http_body(&last_http)).contains("Second"));

    fs::write(&input, "#unknown-watch-name").unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut observed_error = false;
    while Instant::now() < deadline {
        watch.assert_alive("erro transitório bundle");
        if let Ok(line) = receiver.recv_timeout(Duration::from_millis(200)) {
            if line.contains("unknown-watch-name") || line.contains("unknown variable") {
                observed_error = true;
                break;
            }
        }
    }
    assert!(observed_error, "watch não reportou o erro transitório");
    assert_eq!(fs::read(output.join("index.html")).unwrap(), last_disk);
    assert_eq!(
        p1485_http_body(&p1485_http_get(port, "/index.html").unwrap()),
        p1485_http_body(&last_http)
    );
    drop(watch);
    log_reader.join().unwrap();
}

#[test]
fn p1485_watch_flags_no_reload_no_serve_e_porta_ocupada() {
    for (name, flags, expect_http) in [
        ("no-reload", vec!["--no-reload"], true),
        ("no-serve", vec!["--no-serve"], false),
    ] {
        let (_fixture, input, output) =
            p1485_fixture(name, "#document(\"index.html\")[Hello]");
        let port = p1485_free_port();
        let mut command = Command::new(BIN);
        command
            .arg("watch")
            .arg(&input)
            .arg(&output)
            .args(["--format", "bundle", "--features", "bundle,html", "--port"])
            .arg(port.to_string())
            .args(&flags)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut watch = WatchedChild(command.spawn().unwrap());
        wait_until(&mut watch, "watch flags", Duration::from_secs(20), || {
            output.join("index.html").exists()
        });
        if expect_http {
            wait_until(&mut watch, "HTTP sem reload", Duration::from_secs(10), || {
                p1485_http_get(port, "/").is_some()
            });
            let response = p1485_http_get(port, "/").unwrap();
            assert!(
                response.starts_with(b"HTTP/1.1 200")
                    || response.starts_with(b"HTTP/1.0 200")
            );
            assert!(!String::from_utf8_lossy(p1485_http_body(&response))
                .contains("EventSource"));
        } else {
            assert!(
                TcpStream::connect_timeout(
                    &SocketAddr::from(([127, 0, 0, 1], port)),
                    Duration::from_millis(300)
                )
                .is_err(),
                "--no-serve abriu listener"
            );
        }
    }

    let (_fixture, input, output) =
        p1485_fixture("occupied", "#document(\"index.html\")[Hello]");
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let result = Command::new(BIN)
        .arg("watch")
        .arg(&input)
        .arg(&output)
        .args(["--format", "bundle", "--features", "bundle,html", "--port"])
        .arg(port.to_string())
        .output()
        .unwrap();
    assert!(!result.status.success(), "watch ignorou porta ocupada");
    assert!(!output.exists());
}

#[test]
fn p1485_bundle_target_contextual_por_documento() {
    // Vanilla pinado 586e1bd43: o documento PDF observa "paged" e o HTML observa "html".
    let (_fixture, input, output) = p1485_fixture(
        "targets",
        "#document(\"paged.pdf\")[#context assert.eq(target(), \"paged\") Paged marker]\n\
         #document(\"semantic.html\")[#context assert.eq(target(), \"html\") #context target()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(fs::read(output.join("paged.pdf")).unwrap().starts_with(b"%PDF-"));
    let html = fs::read_to_string(output.join("semantic.html")).unwrap();
    assert!(html.contains("<body><p>html</p></body>"), "{html}");
}

#[test]
fn p1485_bundle_introspeccao_atravessa_documentos() {
    // Vanilla pinado 586e1bd43: query(heading) vê 3 headings em ambos os arquivos.
    let (_fixture, input, output) = p1485_fixture(
        "cross-introspection",
        "#document(\"one.html\")[= One <one>\n#context query(heading).len()]\n\
         #document(\"two.html\")[= Two <two>\n= Three <three>\n#context query(heading).len()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let one = fs::read_to_string(output.join("one.html")).unwrap();
    let two = fs::read_to_string(output.join("two.html")).unwrap();
    assert!(one.contains("<h2>One</h2>"), "{one}");
    assert!(two.contains("<h2>Two</h2>") && two.contains("<h2>Three</h2>"), "{two}");
    assert!(one.contains("<p>3</p>"), "consulta cross-document em one.html: {one}");
    assert!(two.contains("<p>3</p>"), "consulta cross-document em two.html: {two}");
}

#[test]
fn p1485_bundle_contexto_posterior_atualiza_consulta_anterior() {
    let (_fixture, input, output) = p1485_fixture(
        "context-cross-generation",
        "#document(\"first.html\")[#context query(heading).len()]\n\
         #document(\"second.html\")[#context [= Generated]]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let first = fs::read_to_string(output.join("first.html")).unwrap();
    let second = fs::read_to_string(output.join("second.html")).unwrap();
    assert!(first.contains("<p>1</p>"), "{first}");
    assert!(second.contains("<h2>Generated</h2>"), "{second}");
}

#[test]
fn p1485_bundle_counter_global_entre_html_e_pdf() {
    let (_fixture, input, output) = p1485_fixture(
        "counter-cross-target",
        "#set heading(numbering: \"1.\")\n\
         #document(\"first.html\")[#context counter(heading).final().first()]\n\
         #document(\"second.pdf\")[= Beta]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let first = fs::read_to_string(output.join("first.html")).unwrap();
    assert!(first.contains("<p>1</p>"), "{first}");
    assert!(fs::read(output.join("second.pdf")).unwrap().starts_with(b"%PDF-"));
}

#[test]
fn p1485_bundle_estado_global_e_contexto_aninhado() {
    let (_fixture, input, output) = p1485_fixture(
        "state-nested",
        "#let shared = state(\"bundle-cross\", 0)\n\
         #document(\"first.html\")[#context [#context shared.final()]]\n\
         #document(\"second.pdf\")[#shared.update(7)]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let first = fs::read_to_string(output.join("first.html")).unwrap();
    assert!(first.contains("<p>7</p>"), "{first}");
    assert!(fs::read(output.join("second.pdf")).unwrap().starts_with(b"%PDF-"));
}

#[test]
fn p1485_bundle_page_counter_e_local_a_cada_pdf() {
    let (_fixture, input, output) = p1485_fixture(
        "page-counter",
        "#document(\"one.pdf\")[#context counter(page).get().first()]\n\
         #document(\"two.pdf\")[#context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for name in ["one.pdf", "two.pdf"] {
        let path = output.join(name);
        match Command::new("pdftotext").arg(&path).arg("-").output() {
            Ok(extracted) => {
                assert!(extracted.status.success(), "{name}: pdftotext falhou");
                assert_eq!(
                    String::from_utf8_lossy(&extracted.stdout).trim(),
                    "1",
                    "{name}"
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                assert!(fs::read(path).unwrap().starts_with(b"%PDF-"));
            }
            Err(error) => panic!("{name}: {error}"),
        }
    }
}

#[test]
fn p1485_bundle_page_update_nao_vaza_ao_pdf_seguinte() {
    let (_fixture, input, output) = p1485_fixture(
        "page-update",
        "#document(\"one.pdf\")[#counter(page).update(5) #context counter(page).get().first()]\n\
         #document(\"two.pdf\")[#context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for (name, expected) in [("one.pdf", "5"), ("two.pdf", "1")] {
        let path = output.join(name);
        match Command::new("pdftotext").arg(&path).arg("-").output() {
            Ok(extracted) => {
                assert!(extracted.status.success(), "{name}: pdftotext falhou");
                assert_eq!(
                    String::from_utf8_lossy(&extracted.stdout).trim(),
                    expected,
                    "{name}"
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                assert!(fs::read(path).unwrap().starts_with(b"%PDF-"));
            }
            Err(error) => panic!("{name}: {error}"),
        }
    }
}

#[test]
fn p1485_bundle_referencia_rotulada_cruza_pdfs() {
    let (_fixture, input, output) = p1485_fixture(
        "cross-reference",
        "#set heading(numbering: \"1.\")\n\
         #document(\"a.pdf\")[See @beta.]\n\
         #document(\"b.pdf\")[= Beta <beta>]",
    );
    let result = p1485_compile(&input, &output, "bundle");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    match Command::new("pdftotext").arg(output.join("a.pdf")).arg("-").output() {
        Ok(extracted) => {
            assert!(extracted.status.success());
            let text = String::from_utf8_lossy(&extracted.stdout);
            assert!(text.contains("See Section 1."), "{text}");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn p1485_bundle_html_nao_herda_page_counter_do_pdf() {
    let (_fixture, input, output) = p1485_fixture(
        "page-html-isolation",
        "#document(\"first.pdf\")[#counter(page).update(5)]\n\
         #document(\"second.html\")[#context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("second.html")).unwrap();
    assert!(html.contains("<p>1</p>"), "{html}");
}
#[test]
fn p1485_bundle_html_respeita_update_page_proprio() {
    let (_fixture, input, output) = p1485_fixture(
        "page-html-own-update",
        "#document(\"first.pdf\")[#counter(page).update(5)]\n\
         #document(\"second.html\")[#counter(page).update(7) #context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("second.html")).unwrap();
    assert!(html.contains("<p>7</p>"), "{html}");
}

#[test]
fn p1485_bundle_page_func_segue_ordem_causal_entre_bodies() {
    let (_fixture, input, output) = p1485_fixture(
        "page-func-boundary",
        "#document(\"first.html\")[#counter(page).update(n => n + 4) #context counter(page).get().first()]\n\
         #document(\"second.html\")[#context counter(page).get().first()]\n\
         #document(\"third.html\")[#counter(page).update(n => n + 6) #counter(page).step() #context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for (name, expected) in
        [("first.html", "5"), ("second.html", "1"), ("third.html", "8")]
    {
        let html = fs::read_to_string(output.join(name)).unwrap();
        assert!(html.contains(&format!("<p>{expected}</p>")), "{name}: {html}");
    }
}

#[test]
fn p1485_bundle_body_vazio_reinicia_so_page() {
    let (_fixture, input, output) = p1485_fixture(
        "empty-page-boundary",
        "#document(\"first.html\")[#counter(page).update(9) #counter(\"shared\").update(4)]\n\
         #document(\"empty.html\")[]\n\
         #document(\"page.html\")[#context counter(page).get().first()]\n\
         #document(\"shared.html\")[#context counter(\"shared\").get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let page = fs::read_to_string(output.join("page.html")).unwrap();
    let shared = fs::read_to_string(output.join("shared.html")).unwrap();
    assert!(page.contains("<p>1</p>"), "page.html: {page}");
    assert!(shared.contains("<p>4</p>"), "shared.html: {shared}");
    assert!(output.join("empty.html").exists(), "body vazio não foi publicado");
}

#[test]
fn p1485_bundle_page_at_label_cruzado_usa_documento_de_origem() {
    let (_fixture, input, output) = p1485_fixture(
        "page-at-cross-document",
        "#document(\"origin.pdf\")[#counter(page).update(5)\n= Origin <origin>]\n\
         #document(\"reader.html\")[#context counter(page).at(<origin>).first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(fs::read(output.join("origin.pdf")).unwrap().starts_with(b"%PDF-"));
    let html = fs::read_to_string(output.join("reader.html")).unwrap();
    assert!(html.contains("<p>5</p>"), "reader.html: {html}");
}

#[test]
fn p1485_bundle_page_func_no_pdf_nao_contamina_html() {
    let (_fixture, input, output) = p1485_fixture(
        "page-func-pdf-html",
        "#document(\"first.pdf\")[#counter(page).update(n => n + 4) #context counter(page).get().first()]\n\
         #document(\"second.html\")[#context counter(page).get().first()]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("second.html")).unwrap();
    assert!(html.contains("<p>1</p>"), "second.html: {html}");
    match Command::new("pdftotext")
        .arg(output.join("first.pdf"))
        .arg("-")
        .output()
    {
        Ok(extracted) => {
            assert!(extracted.status.success(), "pdftotext falhou");
            assert_eq!(String::from_utf8_lossy(&extracted.stdout).trim(), "5");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            assert!(fs::read(output.join("first.pdf")).unwrap().starts_with(b"%PDF-"));
        }
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn p1485_bundle_page_func_erro_impede_publicacao_parcial() {
    let (_fixture, input, output) = p1485_fixture(
        "page-func-error-atomic",
        "#asset(\"ready.txt\", \"not-published\")\n\
         #document(\"first.html\")[#counter(page).update(n => assert.eq(n, 99)) #context counter(page).get().first()]\n\
         #document(\"second.html\")[Would have rendered]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_ne!(
        result.status.code(),
        Some(0),
        "callback inválida passou: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("assert"), "erro não veio do callback: {stderr}");
    assert!(!output.exists(), "bundle parcial publicado após erro do callback");
}

#[test]
fn p1485_bundle_html_frame_exporta_svg_inline() {
    let (_fixture, input, output) = p1485_fixture(
        "frame",
        "#document(\"frame.html\")[#html.frame[#rect(width: 20pt, height: 10pt, fill: red)]]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("frame.html")).unwrap();
    assert!(html.contains("<body><svg") && html.contains("</svg></body>"), "{html}");
    assert!(
        (html.contains("<rect") || html.contains("<path"))
            && html.contains("fill=\"#ff4136\""),
        "{html}"
    );
    assert!(!html.contains("<frame"), "frame não deve escapar como tag HTML: {html}");
}

#[test]
fn p1485_bundle_pdf_unicode_e_fonte_embutida() {
    let (_fixture, input, output) = p1485_fixture(
        "unicode-font",
        "#document(\"unicode.pdf\")[#set text(font: \"Libertinus Serif\")\nCafé Ω — Ελληνικά]",
    );
    let result = p1485_compile(&input, &output, "bundle");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let pdf_path = output.join("unicode.pdf");
    let pdf = fs::read(&pdf_path).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let structure = String::from_utf8_lossy(&pdf);
    assert!(structure.contains("/ToUnicode"), "PDF sem mapa Unicode");
    assert!(structure.contains("LibertinusSerif"), "fonte pedida não foi embutida");

    // Poppler é opcional no ambiente de teste; quando existe, verificar também
    // o texto extraível, que é o observável de linguagem medido no vanilla.
    match Command::new("pdftotext").arg(&pdf_path).arg("-").output() {
        Ok(extracted) => {
            assert!(extracted.status.success(), "pdftotext falhou");
            let text = String::from_utf8_lossy(&extracted.stdout);
            assert!(text.contains("Café Ω — Ελληνικά"), "{text}");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("não foi possível executar pdftotext: {error}"),
    }
}

#[test]
fn p1485_bundle_heading_numbering_continua_entre_pdfs() {
    // Vanilla pinado 586e1bd43: a.pdf extrai "1. Alpha"; b.pdf extrai "2. Beta".
    let (_fixture, input, output) = p1485_fixture(
        "heading-numbering",
        "#set heading(numbering: \"1.\")\n\
         #document(\"a.pdf\")[= Alpha]\n\
         #document(\"b.pdf\")[= Beta]",
    );
    let result = p1485_compile(&input, &output, "bundle");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let a_path = output.join("a.pdf");
    let b_path = output.join("b.pdf");
    let a = fs::read(&a_path).unwrap();
    let b = fs::read(&b_path).unwrap();
    for (name, pdf) in [("a.pdf", &a), ("b.pdf", &b)] {
        assert!(pdf.starts_with(b"%PDF-"), "{name} não é PDF");
        let body = String::from_utf8_lossy(pdf);
        assert!(body.contains("/ToUnicode"), "{name} sem mapeamento de texto");
    }

    match Command::new("pdftotext").arg(&a_path).arg("-").output() {
        Ok(first) => {
            assert!(first.status.success(), "extração de a.pdf falhou");
            let second =
                Command::new("pdftotext").arg(&b_path).arg("-").output().unwrap();
            assert!(second.status.success(), "extração de b.pdf falhou");
            let first_text = String::from_utf8_lossy(&first.stdout);
            let second_text = String::from_utf8_lossy(&second.stdout);
            assert!(first_text.contains("1. Alpha"), "a.pdf: {first_text}");
            assert!(second_text.contains("2. Beta"), "b.pdf: {second_text}");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Sem Poppler, o teste ainda exige dois PDFs textuais válidos.
        }
        Err(error) => panic!("não foi possível executar pdftotext: {error}"),
    }
}

#[test]
fn p1485_bundle_html_frame_heading_rotulada_renderiza_svg() {
    // Vanilla pinado 586e1bd43 aceita heading rotulada no body paginado da ilha.
    let (_fixture, input, output) = p1485_fixture(
        "frame-heading",
        "#document(\"frame.html\")[#html.frame[= Framed heading <inside>]]",
    );
    let result = p1485_compile(&input, &output, "bundle,html");
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let html = fs::read_to_string(output.join("frame.html")).unwrap();
    assert!(html.contains("<body><svg") && html.contains("</svg></body>"), "{html}");
    assert!(
        html.contains("<text") || html.contains("<use") || html.contains("<path"),
        "heading deve produzir desenho visível na ilha SVG: {html}"
    );
    assert!(
        !html.contains("<h2>"),
        "heading da ilha não deve virar heading HTML: {html}"
    );
    assert!(!html.contains("<frame"), "ilha não deve virar tag HTML frame: {html}");
}

#[test]
fn diagnostic_paths_sibling_sources_are_relative_for_compile_and_query() {
    let root =
        env::temp_dir().join(format!("tekt-diag-path-sibling-{}", std::process::id()));
    let cwd = root.join("work/a");
    let project = root.join("project/src");
    fs::create_dir_all(&cwd).unwrap();
    fs::create_dir_all(&project).unwrap();
    let input = project.join("main.typ");
    let expected_path = PathBuf::from("..").join("..").join("project/src/main.typ");
    for mode in ["compile-absolute", "compile-relative", "query"] {
        fs::write(&input, "#unknown").unwrap();
        let mut command = Command::new(BIN);
        command.current_dir(&cwd);
        match mode {
            "query" => {
                command.args(["query"]).arg(&input).arg("heading");
            }
            "compile-relative" => {
                command
                    .arg("compile")
                    .arg(&expected_path)
                    .arg(root.join("output.pdf"));
            }
            _ => {
                command.arg("compile").arg(&input).arg(root.join("output.pdf"));
            }
        }
        let result = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(1), "{mode}: {stderr}");
        assert!(stderr.contains("unknown variable `unknown`"), "{mode}: {stderr}");
        assert!(
            stderr.contains(&format!("┌─ {}:1:", expected_path.display())),
            "{mode}: {stderr}"
        );
        // The diagnostic path is relative; the migration hint retains the supplied input.
        let diagnostics = stderr.split("warning: the `typst query`").next().unwrap();
        assert!(!diagnostics.contains(&input.display().to_string()), "{mode}: {stderr}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn diagnostic_paths_import_error_and_call_trace_share_relative_base() {
    let root =
        env::temp_dir().join(format!("tekt-diag-path-import-{}", std::process::id()));
    let cwd = root.join("work/a");
    let project = root.join("project/src");
    fs::create_dir_all(&cwd).unwrap();
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("lib.typ"), "#let broken(x) = x + missing").unwrap();
    fs::write(project.join("main.typ"), "#import \"lib.typ\": broken\n#broken(1)")
        .unwrap();
    let result = Command::new(BIN)
        .current_dir(&cwd)
        .arg("compile")
        .arg(project.join("main.typ"))
        .arg(root.join("output.pdf"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    let relative_base = PathBuf::from("..").join("..").join("project/src");
    assert!(
        stderr.contains(&format!("┌─ {}:1:21", relative_base.join("lib.typ").display())),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "while calling `broken` at {}:2:1",
            relative_base.join("main.typ").display()
        )),
        "{stderr}"
    );
    assert!(stderr.contains("unknown variable `missing`"), "{stderr}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn diagnostic_paths_descendant_unicode_and_spaces_keep_source_position() {
    let root =
        env::temp_dir().join(format!("tekt-diag-path-child-{}", std::process::id()));
    let project = root.join("sub pasta");
    fs::create_dir_all(&project).unwrap();
    let input = project.join("ação.typ");
    fs::write(&input, "#unknown").unwrap();
    let result = Command::new(BIN)
        .current_dir(&root)
        .arg("compile")
        .arg(&input)
        .arg(root.join("output.pdf"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    let expected = PathBuf::from("sub pasta").join("ação.typ");
    assert!(stderr.contains(&format!("┌─ {}:1:1", expected.display())), "{stderr}");
    assert!(stderr.contains("^^^^^^^"), "{stderr}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn expression_source_identity_document_and_expression_errors() {
    let path = temp_typ("expression-source-document-error", "#document_missing");
    let out = Command::new(BIN)
        .args(["eval", "--in"])
        .arg(&path)
        .arg("0")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("document_missing"), "{stderr}");
    assert!(
        stderr.contains(".typ:1:1") && stderr.contains("#document_missing"),
        "{stderr}"
    );
    assert!(!stderr.contains("<input-expression>"), "{stderr}");
    fs::write(&path, "= Document").unwrap();
    let out = Command::new(BIN)
        .args(["eval", "--in"])
        .arg(&path)
        .arg("expression_missing")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("<input-expression>:1:0"), "{stderr}");
    cleanup(&[&path]);
}

#[test]
fn expression_source_identity_warning_and_stdin_are_documents() {
    let path = temp_typ("expression-source-warning", "**\n= Document");
    let out = Command::new(BIN)
        .args(["eval", "--in"])
        .arg(&path)
        .arg("0")
        .output()
        .unwrap();
    assert!(out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("no text within stars")
            && stderr.contains(".typ:1:0")
            && stderr.contains("**"),
        "{stderr}"
    );
    let mut child = Command::new(BIN)
        .args(["eval", "--in", "-", "0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"#stdin_missing").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("<stdin>:1:1") && stderr.contains("#stdin_missing"),
        "{stderr}"
    );
    cleanup(&[&path]);
}

#[test]
fn expression_source_identity_relative_reads_imports_and_callback_trace() {
    let root =
        env::temp_dir().join(format!("expression-source-base-{}", std::process::id()));
    let project = root.join("project");
    let cwd = root.join("cwd");
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(&cwd).unwrap();
    fs::write(project.join("asset.txt"), "project").unwrap();
    fs::write(cwd.join("asset.txt"), "wrong base").unwrap();
    fs::write(project.join("lib.typ"), "#let value = 42").unwrap();
    let main = project.join("main.typ");
    fs::write(&main, "= Document").unwrap();
    for (expression, expected) in [
        ("read(\"asset.txt\")", "\"project\""),
        ("{ import \"lib.typ\": value; value }", "42"),
    ] {
        let out = Command::new(BIN)
            .current_dir(&cwd)
            .args(["eval", "--in"])
            .arg(&main)
            .arg(expression)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected);
        assert!(out.stderr.is_empty());
    }
    fs::write(&main, "#let broken() = callback_missing\n#metadata(broken)<f>").unwrap();
    let out = Command::new(BIN)
        .current_dir(&cwd)
        .args(["eval", "--in"])
        .arg(&main)
        .arg("(query(<f>).first().value)()")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("../project/main.typ:1:16")
            && stderr.contains("#let broken() = callback_missing"),
        "{stderr}"
    );
    assert!(
        stderr.contains("while calling `broken` at <input-expression>:1:0"),
        "{stderr}"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn empty_markup_warning_caret_matches_with_and_without_expression_error() {
    for marker in ["**", "__"] {
        let path = temp_typ("empty-markup-caret", &format!("{marker}\n= Document"));
        for (expression, code) in [("0", 0), ("expression_missing", 1)] {
            let out = Command::new(BIN)
                .args(["eval", "--in"])
                .arg(&path)
                .arg(expression)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(code));
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert!(
                stderr.contains(".typ:1:0") && stderr.contains("  │ ^^\n"),
                "{stderr}"
            );
            assert!(stderr.contains("has no additional effect"), "{stderr}");
            if code == 1 {
                assert!(stderr.contains("<input-expression>:1:0"), "{stderr}");
            }
        }
        cleanup(&[&path]);
    }
}

fn compile_stdin_case(
    root: &std::path::Path,
    bytes: &[u8],
    args: &[&str],
) -> std::process::Output {
    let mut child = Command::new(BIN)
        .current_dir(root)
        .args(["compile", "-"])
        .args(args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn compile_stdin_formats_ignore_physical_dash() {
    let root = env::temp_dir().join(format!("tekt-stdin-formats-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    fs::write(root.join("-"), "#unknown_physical").unwrap();
    for (format, flags, signature) in [
        ("pdf", vec![], b"%PDF".as_slice()),
        ("svg", vec!["--format", "svg"], b"<svg".as_slice()),
        ("png", vec!["--format", "png"], b"\x89PNG".as_slice()),
        ("html", vec!["--format", "html", "--features", "html"], b"<!DOCTYPE".as_slice()),
    ] {
        let name = format!("out.{format}");
        let mut args = vec![name.as_str()];
        args.extend(flags);
        let result = compile_stdin_case(&root, "Olá stdin".as_bytes(), &args);
        assert!(
            result.status.success(),
            "{format}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stdout.is_empty());
        let artifact = fs::read(root.join(&name)).unwrap();
        assert!(artifact.starts_with(signature), "{format}");
        if format == "html" {
            assert!(String::from_utf8_lossy(&artifact).contains("Olá stdin"));
        } else {
            assert!(result.stderr.is_empty());
        }
    }
    let stdout = compile_stdin_case(&root, b"Stdin stdout", &["-"]);
    assert!(stdout.status.success(), "{}", String::from_utf8_lossy(&stdout.stderr));
    assert!(stdout.stdout.starts_with(b"%PDF"));
    assert!(stdout.stderr.is_empty());
    assert_eq!(fs::read_to_string(root.join("-")).unwrap(), "#unknown_physical");
}

#[test]
fn compile_stdin_root_resources_inputs_and_origins() {
    let root = env::temp_dir().join(format!("tekt-stdin-root-{}", std::process::id()));
    let project = root.join("project");
    fs::create_dir_all(&project).unwrap();
    let _fixture = WatchFixture(root.clone());
    fs::write(project.join("lib.typ"), "#let value = 7").unwrap();
    fs::write(project.join("data.txt"), "Recurso").unwrap();
    let source = b"#import \"lib.typ\": value\n#assert(value == 7)\n#assert(read(\"data.txt\") == \"Recurso\")\n#assert(sys.inputs.name == \"test\")\nRecursos";
    let result = compile_stdin_case(
        &root,
        source,
        &["out.pdf", "--root", "project", "--input", "name=test"],
    );
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(result.stderr.is_empty());
    let result = compile_stdin_case(
        &root,
        b"#let bad() = unknown\n#context bad()",
        &["out.pdf", "--root", "project"],
    );
    assert_eq!(result.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("┌─ project/<stdin>:1:13"), "{stderr}");
    assert!(stderr.contains("while calling `bad` at project/<stdin>:2:9"), "{stderr}");
    fs::write(project.join("lib.typ"), "#let value = unknown").unwrap();
    let result = compile_stdin_case(
        &root,
        b"#import \"lib.typ\": value\n#value",
        &["out.pdf", "--root", "project"],
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1));
    assert!(stderr.contains("project/lib.typ:1:13"), "{stderr}");
}

#[test]
fn compile_stdin_warning_invalid_utf8_and_root() {
    let root = env::temp_dir().join(format!("tekt-stdin-errors-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    let warning = compile_stdin_case(&root, b"**\n", &["out.pdf"]);
    assert_eq!(warning.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&warning.stderr);
    assert!(stderr.contains("<stdin>:1:0"), "{stderr}");
    assert!(stderr.contains("│ ^^"), "{stderr}");
    let invalid = compile_stdin_case(&root, b"\xff", &["out.pdf"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&invalid.stderr), "error: file is not valid UTF-8\n = hint: a file without an extension is not usually a Typst file\n\n");
    let missing = compile_stdin_case(&root, b"Hello", &["out.pdf", "--root", "missing"]);
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&missing.stderr),
        "error: root directory not found (searched at missing)\n"
    );
}

#[test]
fn stdin_output_required_before_compilation() {
    let root =
        env::temp_dir().join(format!("tekt-stdin-required-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    for args in [
        vec!["compile", "-"],
        vec!["c", "-"],
        vec!["-"],
        vec!["compile", "-", "--format", "svg"],
        vec!["compile", "-", "--format", "bundle", "--features", "bundle"],
    ] {
        let result = Command::new(BIN)
            .current_dir(&root)
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains(
                "the following required arguments were not provided:\n  <OUTPUT>"
            ),
            "{args:?}: {stderr}"
        );
        assert!(stderr.contains("Usage: typst compile"), "{stderr}");
        assert!(stderr.contains("<INPUT> <OUTPUT>"), "{stderr}");
        assert!(result.stdout.is_empty());
        assert!(!root.join("-.pdf").exists());
        assert!(!root.join("-").exists());
    }
}

#[test]
fn stdin_output_explicit_forms_preserve_flag_precedence_and_file_default() {
    let root =
        env::temp_dir().join(format!("tekt-stdin-output-forms-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    for args in [
        vec!["--output", "flag.pdf"],
        vec!["pos.pdf", "-o", "flag.pdf"],
        vec!["-o", "flag.pdf", "pos.pdf"],
    ] {
        let result = compile_stdin_case(&root, b"Hello", &args);
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(fs::read(root.join("flag.pdf")).unwrap().starts_with(b"%PDF"));
        assert!(!root.join("pos.pdf").exists());
    }
    fs::write(root.join("main.typ"), "Hello").unwrap();
    let result = Command::new(BIN)
        .current_dir(&root)
        .args(["compile", "main.typ"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert!(fs::read(root.join("main.pdf")).unwrap().starts_with(b"%PDF"));
}

#[test]
fn equation_native_selector_queries_existing_equations_and_aliases() {
    let root =
        env::temp_dir().join(format!("tekt-equation-selector-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let _fixture = WatchFixture(root.clone());
    fs::write(root.join("main.typ"), "$a$\n$ b $").unwrap();
    for expression in [
        "query(math.equation).len()",
        "query(selector(math.equation)).len()",
        "{ let e = math.equation; query(e).len() }",
    ] {
        let result = Command::new(BIN)
            .current_dir(&root)
            .args(["eval", "--in", "main.typ", expression])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{expression}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&result.stdout), "2\n");
        assert!(result.stderr.is_empty());
    }
}

#[test]
fn warnings_cli_query_stdin_preserva_origem_e_ordem() {
    let mut child = Command::new(BIN)
        .args(["query", "-", "heading"])
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"**\n#unknown").unwrap();
    let result = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("<stdin>:2:1"), "{stderr}");
    let e = stderr.find("error:").unwrap();
    let w = stderr.find("warning: no text within stars").unwrap();
    let d = stderr.find("warning: the `typst query`").unwrap();
    assert!(e < w && w < d, "{stderr}");
    assert!(stderr.contains("use `typst eval 'query(heading)'` instead"), "{stderr}");
}

#[test]
fn warnings_cli_query_hint_e_falhas_de_recuperacao() {
    let input = temp_typ("warnings_query_hint", "= A\n= B");
    let failed = Command::new(BIN)
        .arg("query")
        .arg(&input)
        .args(["heading", "--one"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert_eq!(failed.status.code(), Some(1), "{stderr}");
    assert!(!stderr.contains("deprecated"), "{stderr}");
    let success = Command::new(BIN)
        .arg("query")
        .arg(&input)
        .args(["heading", "--field", "body"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&success.stderr);
    assert_eq!(success.status.code(), Some(0), "{stderr}");
    assert!(
        stderr.contains(&format!(
            "use `typst eval 'query(heading).map(it => it.body)' --in {}` instead",
            input.display()
        )),
        "{stderr}"
    );
    cleanup(&[&input]);
}

#[test]
fn warnings_cli_html_preserva_ordem_dos_avisos() {
    for (name, source, status) in
        [("warnings_html_fail", "**\n#unknown", 1), ("warnings_html_ok", "**\nOlá", 0)]
    {
        let input = temp_typ(name, source);
        let output = temp_output_with_ext(name, "html");
        let result = Command::new(BIN)
            .arg("compile")
            .arg(&input)
            .arg(&output)
            .args(["--format", "html", "--features", "html"])
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(status), "{stderr}");
        let experimental = stderr.find("warning: html export").unwrap();
        let domain = stderr.find("warning: no text within stars").unwrap();
        assert!(experimental < domain, "{stderr}");
        if status == 1 {
            assert!(stderr.find("error:").unwrap() < experimental, "{stderr}");
        }
        cleanup(&[&input, &output]);
    }
}

#[test]
fn query_residuos_missing_file_preserva_argumento_e_status() {
    let root = env::temp_dir().join(format!("tekt-query-missing-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let absolute = root.join("missing.typ").display().to_string();
    for input in ["missing.typ", "./missing.typ", absolute.as_str()] {
        let result = Command::new(BIN)
            .current_dir(&root)
            .args(["query", input, "heading"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1), "{:?}", result);
        assert!(result.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&result.stderr),
            format!("error: input file not found (searched at {input})\n")
        );
    }
    fs::remove_dir_all(root).unwrap();
}

fn query_compiled_stdin(
    source: &str,
    selector: &str,
    flags: &[&str],
) -> std::process::Output {
    let mut child = Command::new(BIN)
        .args(["query", "-", selector])
        .args(flags)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(source.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn query_compiled_context_errors_preserve_origin_trace_and_deprecation() {
    for (source, anchor) in [
        ("#let bad() = unknown\n#context bad()", "<stdin>:1:13"),
        ("#context [#context unknown]", "<stdin>:1:19"),
    ] {
        let result = query_compiled_stdin(source, "heading", &[]);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(1), "{stderr}");
        assert!(result.stdout.is_empty());
        assert!(stderr.contains(anchor), "{stderr}");
        assert!(stderr.contains("unknown variable `unknown`"), "{stderr}");
        assert!(
            stderr.find("error:").unwrap() < stderr.find("deprecated").unwrap(),
            "{stderr}"
        );
        if source.contains("bad()") {
            assert!(stderr.contains("while calling `bad` at <stdin>:2:9"), "{stderr}");
        }
    }
}

#[test]
fn query_compiled_context_metadata_is_visible() {
    let result = query_compiled_stdin(
        "#context metadata(\"context-value\")",
        "metadata",
        &["--field", "value"],
    );
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"[\"context-value\"]\n");
}

#[test]
fn query_compiled_where_and_labels_preserve_language_fields() {
    let result = query_compiled_stdin(
        "= A\n== B",
        "heading.where(level: 2)",
        &["--field", "level"],
    );
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"[2]\n");
    let result = query_compiled_stdin(
        "= it's Ω",
        "heading.where(body: [it's Ω])",
        &["--field", "body"],
    );
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1, "{json}");
    assert_eq!(json[0]["func"], "sequence");
    // Smartquote identity and its explicit double field survive compiled query.
    assert_eq!(json[0]["children"].as_array().unwrap().len(), 3);
    assert_eq!(json[0]["children"][0]["text"], "it");
    assert_eq!(json[0]["children"][1]["func"], "smartquote");
    assert_eq!(json[0]["children"][1]["double"], false);
    assert_eq!(json[0]["children"][2]["text"], "s Ω");
    let input = temp_typ("query_compiled_body_reference", "= it's Ω");
    let reference = Command::new(BIN)
        .arg("eval")
        .arg("--in")
        .arg(&input)
        .arg("query(heading.where(body: [it's Ω])).map(it => it.body)")
        .output()
        .unwrap();
    assert_eq!(
        reference.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&reference.stderr)
    );
    assert_eq!(
        result.stdout, reference.stdout,
        "query must preserve the complete evaluated body"
    );
    cleanup(&[&input]);
    let result = query_compiled_stdin("#figure[one] <fig-one>", "<fig-one>", &[]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["label"], "<fig-one>");
}

#[test]
fn query_compiled_document_error_precedes_selector_but_retrieval_has_no_warning() {
    for selector in ["unknown_selector", "heading.where(body: [it's Ω])"] {
        let result = query_compiled_stdin("#unknown", selector, &[]);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(1), "{stderr}");
        assert!(stderr.contains("unknown variable `unknown`"), "{stderr}");
        assert!(stderr.contains("<stdin>:1:1"), "{stderr}");
        assert!(!stderr.contains("invalid selector"), "{stderr}");
        assert!(stderr.contains("deprecated"), "{stderr}");
    }
    for (selector, message) in [
        (
            "unknown_selector",
            "failed to evaluate selector: unknown variable `unknown_selector`",
        ),
        ("\"A\"", "text is not locatable"),
    ] {
        let result = query_compiled_stdin("**\n= A", selector, &[]);
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&result.stderr),
            format!("error: {message}\n")
        );
    }
}

#[cfg(target_os = "linux")]
mod init_output_regressions {
    use super::*;

    fn fixture() -> (PathBuf, PathBuf) {
        let data = init_fixture(
            "1.2.3",
            "[template]\npath = \"template\"\nentrypoint = \"src/main.typ\"",
        );
        let destination = data.join("created-project");
        (data, destination)
    }

    fn command(data: &std::path::Path, destination: &std::path::Path) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(["init", "@local/starter:1.2.3"])
            .arg(destination)
            .env("XDG_DATA_HOME", data)
            .env("XDG_CACHE_HOME", data.join("cache"))
            .env("NO_COLOR", "1");
        command
    }

    fn full() -> fs::File {
        fs::OpenOptions::new().write(true).open("/dev/full").unwrap()
    }

    fn assert_project(destination: &std::path::Path) {
        assert_eq!(
            fs::read(destination.join("src/main.typ")).unwrap(),
            b"Hello from template"
        );
        assert!(!destination.join("typst.toml").exists());
    }

    #[test]
    fn init_output_full_stdout_preserves_created_project() {
        let (data, destination) = fixture();
        let result = command(&data, &destination).stdout(full()).output().unwrap();
        assert_project(&destination);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stderr.is_empty(), "{:?}", result.stderr);
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn init_output_both_full_preserves_created_project() {
        let (data, destination) = fixture();
        let result = command(&data, &destination)
            .stdout(full())
            .stderr(full())
            .output()
            .unwrap();
        assert_project(&destination);
        assert_eq!(result.status.code(), Some(2));
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn init_output_broken_pipe_preserves_created_project() {
        use std::os::{fd::OwnedFd, unix::net::UnixStream};
        let (data, destination) = fixture();
        let (writer, reader) = UnixStream::pair().unwrap();
        drop(reader);
        let descriptor: OwnedFd = writer.into();
        let result = command(&data, &destination)
            .stdout(Stdio::from(descriptor))
            .output()
            .unwrap();
        assert_project(&destination);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stderr.is_empty(), "{:?}", result.stderr);
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn init_output_success_bytes_and_unused_stderr_failure_are_preserved() {
        for failed_stderr in [false, true] {
            let (data, destination) = fixture();
            let mut command = command(&data, &destination);
            if failed_stderr {
                command.stderr(full());
            }
            let result = command.output().unwrap();
            assert_project(&destination);
            assert_eq!(result.status.code(), Some(0));
            assert_eq!(
                result.stdout,
                format!(
                    "Successfully created project in {}\nEntrypoint: {}\n",
                    destination.display(),
                    destination.join("src/main.typ").display()
                )
                .as_bytes()
            );
            assert!(result.stderr.is_empty());
            fs::remove_dir_all(data).unwrap();
        }
    }

    #[test]
    fn init_output_initialization_errors_keep_healthy_and_failed_stderr_policy() {
        for failed_stderr in [false, true] {
            let (data, destination) = fixture();
            let mut command = Command::new(BIN);
            command
                .args(["init", "not-a-package"])
                .arg(&destination)
                .env("XDG_DATA_HOME", &data)
                .env("XDG_CACHE_HOME", data.join("cache"))
                .env("NO_COLOR", "1");
            if failed_stderr {
                command.stderr(full());
            }
            let result = command.output().unwrap();
            assert!(!destination.exists());
            assert_eq!(result.status.code(), Some(if failed_stderr { 2 } else { 1 }));
            assert!(result.stdout.is_empty());
            if !failed_stderr {
                assert_eq!(
                    result.stderr,
                    b"error: package specification must start with '@'\n"
                );
            }
            fs::remove_dir_all(data).unwrap();
        }
    }
}

mod cli_options_package {
    use super::BIN;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    fn project(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("tekt-cli-options-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("lib.typ"), "#let z = 1\n").unwrap();
        fs::write(dir.join("dep.typ"), "#import \"lib.typ\": z\n#z\n").unwrap();
        fs::write(dir.join("err.typ"), "#let x = 1\n#(x + \"a\")\n").unwrap();
        fs::write(
            dir.join("two.typ"),
            "#set page(width: 30pt, height: 30pt)\na\n#pagebreak()\nb\n",
        )
        .unwrap();
        dir
    }

    fn run(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut command = Command::new(BIN);
        command.current_dir(dir).args(args).env("NO_COLOR", "1");
        for (key, value) in env {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    #[test]
    fn short_diagnostics_follow_the_language() {
        let dir = project("short");
        for (args, env) in [
            (
                &["compile", "err.typ", "o.pdf", "--diagnostic-format", "short"][..],
                &[][..],
            ),
            (&["compile", "err.typ", "o.pdf"], &[("TYPST_DIAGNOSTIC_FORMAT", "short")]),
        ] {
            let output = run(&dir, args, env);
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(
                stderr(&output),
                "err.typ:2:2: error: cannot add integer and string\n"
            );
        }
        let output =
            run(&dir, &["eval", "1 + \"a\"", "--diagnostic-format", "short"], &[]);
        assert_eq!(output.status.code(), Some(1));
        assert!(stderr(&output).ends_with(": error: cannot add integer and string\n"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dependencies_are_written_in_every_format() {
        let dir = project("deps");
        let output = run(&dir, &["compile", "dep.typ", "o.pdf", "--deps", "d.json"], &[]);
        assert!(output.status.success(), "{}", stderr(&output));
        assert_eq!(
            fs::read_to_string(dir.join("d.json")).unwrap(),
            r#"{"inputs":["dep.typ","lib.typ"],"outputs":["o.pdf"]}"#
        );
        run(
            &dir,
            &["compile", "dep.typ", "o.pdf", "--deps", "d.d", "--deps-format", "make"],
            &[],
        );
        assert_eq!(
            fs::read_to_string(dir.join("d.d")).unwrap(),
            "o.pdf: dep.typ lib.typ\n"
        );
        run(
            &dir,
            &["compile", "dep.typ", "o.pdf", "--deps", "d.z", "--deps-format", "zero"],
            &[],
        );
        assert_eq!(fs::read(dir.join("d.z")).unwrap(), b"dep.typ\0lib.typ\0");
        let output =
            run(&dir, &["compile", "dep.typ", "o.pdf", "--make-deps", "m.d"], &[]);
        assert!(stderr(&output).contains(
            "warning: --make-deps is deprecated, use --deps and --deps-format instead"
        ));
        assert_eq!(
            fs::read_to_string(dir.join("m.d")).unwrap(),
            "o.pdf: dep.typ lib.typ\n"
        );
        let output = run(&dir, &["compile", "err.typ", "o.pdf", "--deps", "f.json"], &[]);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            fs::read_to_string(dir.join("f.json")).unwrap(),
            r#"{"inputs":["err.typ"],"outputs":null}"#
        );
        let output =
            run(&dir, &["compile", "two.typ", "t-{p}.png", "--deps", "p.json"], &[]);
        assert!(output.status.success(), "{}", stderr(&output));
        assert_eq!(
            fs::read_to_string(dir.join("p.json")).unwrap(),
            r#"{"inputs":["two.typ"],"outputs":["t-1.png","t-2.png"]}"#
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_remaining_options_are_accepted() {
        let dir = project("accepted");
        let output = run(
            &dir,
            &[
                "compile",
                "dep.typ",
                "o.pdf",
                "--creation-timestamp",
                "0",
                "--jobs",
                "2",
                "--ignore-system-fonts",
                "--ignore-embedded-fonts",
            ],
            &[],
        );
        assert!(output.status.success(), "{}", stderr(&output));
        let pdf = fs::read(dir.join("o.pdf")).unwrap();
        assert!(String::from_utf8_lossy(&pdf).contains("D:19700101"));
        let output =
            run(&dir, &["compile", "dep.typ", "o.pdf"], &[("TYPST_FEATURES", "html")]);
        assert!(output.status.success(), "{}", stderr(&output));
        for args in [
            &["eval", "1+1", "--root", "."][..],
            &["eval", "sys.inputs.k", "--input", "k=v"],
            &["eval", "1+1", "--ignore-system-fonts", "--jobs", "1"],
        ] {
            let output = run(&dir, args, &[]);
            assert!(output.status.success(), "{args:?}: {}", stderr(&output));
        }
        let output = run(
            &dir,
            &["eval", "sys.inputs.k", "--input", "k=v", "--format", "raw"],
            &[],
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "v");
        let output = run(&dir, &["eval", "1+1", "--target", "html"], &[]);
        assert_eq!(output.status.code(), Some(1));
        assert!(stderr(&output)
            .contains("html export is only available when `--features html` is passed"));
        let output = run(
            &dir,
            &["fonts", "--ignore-system-fonts", "--ignore-embedded-fonts"],
            &[],
        );
        assert!(
            output.status.success() && output.stdout.is_empty(),
            "{}",
            stderr(&output)
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn pages_imply_untagged_pdf_like_the_language() {
        let dir = project("pages");
        let output = run(&dir, &["compile", "two.typ", "o.pdf", "--pages", "1"], &[]);
        assert!(output.status.success());
        let text = stderr(&output);
        assert!(
            text.contains("warning: using `--pages` implies `--pdf-tagged=false`"),
            "{text}"
        );
        assert!(
            text.contains("add `--pdf-tagged=false` to silence this warning"),
            "{text}"
        );
        assert!(!text.contains("exporting a page range disables PDF tagging"), "{text}");
        fs::remove_dir_all(dir).unwrap();
    }
}

mod paths_package {
    use super::BIN;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    fn project(name: &str) -> PathBuf {
        let base = std::env::temp_dir()
            .join(format!("tekt-paths-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let proj = base.join("proj");
        fs::create_dir_all(proj.join("sub")).unwrap();
        fs::create_dir_all(proj.join("img")).unwrap();
        fs::create_dir_all(base.join("other")).unwrap();
        fs::write(
            proj.join("img/a.svg"),
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#,
        )
        .unwrap();
        fs::write(
            proj.join("main.typ"),
            "#image(\"img/a.svg\")\n#read(\"img/a.svg\").len()\n",
        )
        .unwrap();
        fs::write(proj.join("sub/s.typ"), "#image(\"/img/a.svg\")\n").unwrap();
        fs::write(proj.join("sub/up.typ"), "#image(\"../img/a.svg\")\n").unwrap();
        fs::write(base.join("other/o.typ"), "x\n").unwrap();
        base
    }

    fn run(dir: &Path, args: &[&str]) -> Output {
        Command::new(BIN)
            .current_dir(dir)
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    }

    fn first_error(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn relative_inputs_read_project_files() {
        let base = project("relative");
        let proj = base.join("proj");
        for (dir, args) in [
            (&proj, &["compile", "main.typ", "o.pdf"][..]),
            (&proj, &["compile", "./main.typ", "o.pdf"]),
            (&base, &["compile", "proj/main.typ", "o.pdf"]),
            (&proj.join("sub"), &["compile", "../main.typ", "o.pdf"]),
            (&proj, &["eval", "read(\"img/a.svg\").len()", "--in", "main.typ"]),
            (&proj, &["compile", "--root", ".", "sub/s.typ", "o.pdf"]),
            (&base, &["compile", "--root", "proj", "proj/sub/s.typ", "o.pdf"]),
            (&proj.join("sub"), &["compile", "--root", "..", "s.typ", "o.pdf"]),
        ] {
            let output = run(dir, args);
            assert!(output.status.success(), "{args:?}: {}", first_error(&output));
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&proj, base.join("link")).unwrap();
            let output = run(&base, &["compile", "link/main.typ", "o.pdf"]);
            assert!(output.status.success(), "symlink: {}", first_error(&output));
        }
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn path_errors_follow_the_language() {
        let base = project("errors");
        let proj = base.join("proj");
        for (dir, args, message) in [
            (
                &base,
                &["compile", "--root", "nope", "proj/main.typ", "o.pdf"][..],
                "error: root directory not found (searched at nope)",
            ),
            (
                &base,
                &["compile", "--root", "proj", "other/o.typ", "o.pdf"],
                "error: source file must be contained in project root",
            ),
            (
                &base,
                &["compile", "proj/missing.typ", "o.pdf"],
                "error: input file not found (searched at proj/missing.typ)",
            ),
            (
                &proj,
                &["compile", "sub/up.typ", "o.pdf"],
                "error: path `\"../img/a.svg\"` would escape the project root",
            ),
        ] {
            let output = run(dir, args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            assert_eq!(first_error(&output), message, "{args:?}");
        }
        let missing = proj.join("missing");
        for (source, message) in [
            (
                "#image(\"nope.png\")",
                format!(
                    "error: file not found (searched at {})",
                    missing.with_file_name("nope.png").display()
                ),
            ),
            (
                "#read(\"nope.txt\")",
                format!(
                    "error: file not found (searched at {})",
                    missing.with_file_name("nope.txt").display()
                ),
            ),
            (
                "#json(\"nope.json\")",
                format!(
                    "error: file not found (searched at {})",
                    missing.with_file_name("nope.json").display()
                ),
            ),
            (
                "#include \"nope.typ\"",
                format!(
                    "error: file not found (searched at {})",
                    missing.with_file_name("nope.typ").display()
                ),
            ),
            ("#image(\"img\")", "error: failed to load file (is a directory)".to_owned()),
        ] {
            fs::write(proj.join("q.typ"), source).unwrap();
            let output = run(&proj, &["compile", "q.typ", "o.pdf"]);
            assert_eq!(first_error(&output), message, "{source}");
        }
        fs::remove_dir_all(base).unwrap();
    }
}

// Import sources package (2026-11-30): file sources of `import` and `include`
// on a real project, with the language's messages.
mod import_sources_package {
    use super::BIN;
    use std::fs;
    use std::process::{Command, Output};

    fn run(dir: &std::path::Path, file: &str, text: &str) -> Output {
        fs::write(dir.join(file), text).unwrap();
        Command::new(BIN)
            .current_dir(dir)
            .args(["compile", file, "o.pdf"])
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    }

    fn first_error(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn file_sources_follow_the_language() {
        let dir = std::env::temp_dir()
            .join(format!("tekt-import-sources-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("folder")).unwrap();
        fs::write(dir.join("m.typ"), "#let v = 1\n").unwrap();
        for (file, text) in [
            ("dyn.typ", "#let p = \"m.typ\"\n#import p as q\n#assert.eq(q.v, 1)\n"),
            ("path.typ", "#import path(\"m.typ\"): v\n#assert.eq(v, 1)\n"),
        ] {
            let output = run(&dir, file, text);
            assert!(output.status.success(), "{file}: {}", first_error(&output));
        }
        for (file, text, message) in [
            (
                "dir-import.typ",
                "#import \"folder\"\n",
                "error: failed to load file (is a directory)",
            ),
            (
                "dir-include.typ",
                "#include \"folder\"\n",
                "error: failed to load file (is a directory)",
            ),
            ("cycle.typ", "#import \"cycle.typ\"\n", "error: cyclic import"),
        ] {
            let output = run(&dir, file, text);
            assert_eq!(output.status.code(), Some(1), "{file}");
            assert_eq!(first_error(&output), message, "{file}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

// Grid lines package (2026-11-30): line strokes and positions, line
// validation and per-side cell strokes, measured against the language.
mod grid_lines_package {
    use super::BIN;
    use std::fs;
    use std::process::{Command, Output};

    fn compile(name: &str, text: &str, out: &str) -> (Output, std::path::PathBuf) {
        let dir = std::env::temp_dir()
            .join(format!("tekt-grid-lines-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.typ"), text).unwrap();
        let output = Command::new(BIN)
            .current_dir(&dir)
            .args(["compile", "main.typ", out])
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        (output, dir)
    }

    fn first_error(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn line_positions_and_validation_follow_the_language() {
        for (index, (text, message)) in [
            ("#grid(columns: 2, grid.hline(position: horizon), [a], [b])",
             "error: expected `top` or `bottom`, found horizon"),
            ("#table(columns: 2, table.vline(position: center), [a], [b])",
             "error: expected `start`, `left`, `right`, or `end`, found center"),
            ("#grid(columns: 2, grid.hline(y: 3), [a], [b])",
             "error: cannot place horizontal line at invalid row 3"),
            ("#grid(columns: 2, grid.hline(y: 1, position: bottom), [a], [b])",
             "error: cannot place horizontal line at the 'bottom' position of the bottom border (y = 1)"),
            ("#grid(columns: 2, grid.vline(x: 3), [a], [b])",
             "error: cannot place vertical line at invalid column 3"),
            ("#grid(columns: 2, grid.vline(x: 2, position: end), [a], [b])",
             "error: cannot place vertical line at the 'end' position of the end border (x = 2)"),
            ("#set text(dir: rtl)\n#grid([a], grid.vline(position: left))",
             "error: cannot place vertical line at the 'end' position of the end border (x = 1)"),
            ("#grid(columns: 2, table.hline(), [a], [b])",
             "error: cannot use `table.hline` as a grid line"),
            ("#grid(columns: 2, table.vline(), [a], [b])",
             "error: cannot use `table.vline` as a grid line"),
            ("#table(columns: 2, grid.hline(), [a], [b])",
             "error: cannot use `grid.hline` as a table line"),
            ("#table(columns: 2, grid.vline(), [a], [b])",
             "error: cannot use `grid.vline` as a table line"),
            ("#grid(columns: 2, grid.hline(start: 2, end: 1), [a], [b])",
             "error: line cannot end before it starts"),
        ]
        .into_iter()
        .enumerate()
        {
            let (output, dir) = compile(&format!("error-{index}"), text, "o.pdf");
            assert_eq!(output.status.code(), Some(1), "{text}");
            assert_eq!(first_error(&output), message, "{text}");
            fs::remove_dir_all(dir).unwrap();
        }
        for (index, text) in [
            "#grid(columns: 2, grid.hline(stroke: (paint: red, thickness: 2pt)), [a], [b])",
            "#grid(columns: 2, grid.hline(stroke: tiling(size: (4pt, 4pt), square(size: 2pt))), [a], [b])",
            "#block(stroke: (paint: red, thickness: 2pt))[a]",
            "#grid(columns: 2, grid.vline(x: 1, position: end), [a], [b])",
            "#grid(columns: 2, grid.vline(x: 1, position: start), [a], [b])",
            "#grid(columns: 2, grid.hline(y: 1, position: top), [a], [b])",
        ]
        .into_iter()
        .enumerate()
        {
            let (output, dir) = compile(&format!("ok-{index}"), text, "o.pdf");
            assert!(output.status.success(), "{text}: {}", first_error(&output));
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn per_side_strokes_draw_like_the_language() {
        // Stroke segments per colour in the SVG, as the pinned vanilla draws
        // them on a page large enough for one page.
        for (index, (body, expected)) in [
            ("#table(columns: 2, stroke: (x: red), [a], [b])",
             &[("#000000", 2), ("#ff4136", 3)][..]),
            ("#table(columns: 2, table.cell(stroke: (left: red))[a], [b])",
             &[("#000000", 4), ("#ff4136", 1)]),
            ("#grid(columns: 2, stroke: (top: red), [a], [b])", &[("#ff4136", 1)]),
            ("#table(columns: 2, stroke: black, table.cell(stroke: red)[a], [b], [c], [d])",
             &[("#000000", 6), ("#ff4136", 4)]),
            ("#table(columns: 2, [a], table.cell(stroke: blue)[b], [c], [d])",
             &[("#000000", 6), ("#0074d9", 4)]),
            ("#table(columns: 2, stroke: (x, y) => if y == 0 { (bottom: blue) }, [a], [b], [c], [d])",
             &[("#0074d9", 1)]),
            ("#grid(columns: 2, stroke: (x, y) => (right: red), [a], [b])", &[("#ff4136", 2)]),
            ("#table(columns: 2, table.cell(stroke: (top: none))[a], [b])", &[("#000000", 5)]),
        ]
        .into_iter()
        .enumerate()
        {
            let text = format!("#set page(width: 80pt, height: 200pt, margin: 5pt)\n{body}\n");
            let (output, dir) = compile(&format!("sides-{index}"), &text, "o.svg");
            assert!(output.status.success(), "{body}: {}", first_error(&output));
            let svg = fs::read_to_string(dir.join("o.svg")).unwrap();
            let mut found = std::collections::BTreeMap::new();
            let mut rest = svg.as_str();
            while let Some(at) = rest.find("stroke=\"#") {
                let color = &rest[at + 8..at + 15];
                *found.entry(color.to_string()).or_insert(0) += 1;
                rest = &rest[at + 15..];
            }
            let expected: std::collections::BTreeMap<_, _> =
                expected.iter().map(|(c, n)| (c.to_string(), *n)).collect();
            assert_eq!(found, expected, "{body}");
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

/// Get-rules package: a settable field read in context gives the language's value.
mod get_rules_package {
    use super::BIN;
    use std::fs;
    use std::process::{Command, Output};

    fn compile(name: &str, text: &str) -> Output {
        let dir = std::env::temp_dir()
            .join(format!("tekt-get-rules-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.typ"), text).unwrap();
        let output = Command::new(BIN)
            .current_dir(&dir)
            .args(["compile", "main.typ", "o.pdf"])
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        fs::remove_dir_all(dir).unwrap();
        output
    }

    /// The first error, up to its location line.
    fn error(output: &Output) -> String {
        let stderr = String::from_utf8_lossy(&output.stderr);
        stderr
            .lines()
            .skip_while(|line| !line.starts_with("error"))
            .take_while(|line| !line.trim_start().starts_with('┌'))
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn hints(output: &Output) -> Vec<String> {
        let stderr = String::from_utf8_lossy(&output.stderr);
        stderr
            .lines()
            .skip_while(|line| !line.starts_with("error"))
            .take_while(|line| !line.starts_with("warning"))
            .filter_map(|line| line.trim().strip_prefix("= hint: ").map(str::to_owned))
            .collect()
    }

    #[test]
    fn reads_follow_the_language() {
        for (index, (text, message)) in [
            ("#set block(inset: 5pt); #context panic(repr(block.inset))",
             "error: panicked with: 0% + 5pt"),
            ("#set block(stroke: red); #set block(stroke: 2pt); #context panic(repr(block.stroke))",
             "error: panicked with: 2pt + rgb(\"#ff4136\")"),
            ("#set rect(stroke: red); #context panic(repr(rect.stroke))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set box(baseline: 2pt); #context panic(repr(box.baseline))",
             "error: panicked with: (shift: 0% + 2pt)"),
            ("#set heading(numbering: \"1.\"); #context panic(repr(heading.numbering))",
             "error: panicked with: \"1.\""),
            ("#set par(spacing: 2em); #context panic(repr(par.spacing))",
             "error: panicked with: 2em"),
            ("#set page(margin: 1cm); #context panic(repr(page.margin))",
             "error: panicked with: 0% + 28.35pt"),
            ("#set text(costs: (hyphenation: 50%)); #context panic(repr(text.costs))",
             "error: panicked with: (\n  hyphenation: 50%,\n  runt: 100%,\n  widow: 100%,\n  orphan: 100%,\n)"),
            ("#set block(above: 3pt); #context panic(repr(block.above))",
             "error: panicked with: 3pt"),
            ("#set block(spacing: 3pt); #context panic(repr(block.above))",
             "error: panicked with: 3pt"),
            ("#set block(spacing: 3pt, below: 1pt); #context panic(repr((block.above, block.below)))",
             "error: panicked with: (3pt, 1pt)"),
            ("#set block(width: 50%); #context panic(repr(block.width))",
             "error: panicked with: 50% + 0pt"),
            ("#context panic(repr(heading.body))",
             "error: function `heading` does not contain field `body`"),
            ("#panic(repr(heading.numbering))",
             "error: can only be used when context is known"),
            ("#set text(red); #context panic(repr(text.fill))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set block(inset: (left: 5pt)); #context panic(repr(block.inset))",
             "error: panicked with: (left: 0% + 5pt)"),
            ("#set block(inset: 5pt); #set block(inset: (left: 2pt)); #context panic(repr(block.inset))",
             "error: panicked with: (\n  left: 0% + 2pt,\n  top: 0% + 5pt,\n  right: 0% + 5pt,\n  bottom: 0% + 5pt,\n)"),
            ("#set block(inset: (x: 2pt, y: 3pt)); #context panic(repr(block.inset))",
             "error: panicked with: (\n  left: 0% + 2pt,\n  top: 0% + 3pt,\n  right: 0% + 2pt,\n  bottom: 0% + 3pt,\n)"),
            ("#set block(inset: (rest: 2pt)); #context panic(repr(block.inset))",
             "error: panicked with: 0% + 2pt"),
            ("#set block(inset: 10%); #context panic(repr(block.inset))",
             "error: panicked with: 10% + 0pt"),
            ("#set block(radius: 5pt); #context panic(repr(block.radius))",
             "error: panicked with: 0% + 5pt"),
            ("#set block(radius: (top-left: 5pt)); #context panic(repr(block.radius))",
             "error: panicked with: (top-left: 0% + 5pt)"),
            ("#set block(radius: (top: 5pt)); #context panic(repr(block.radius))",
             "error: panicked with: (top-left: 0% + 5pt, top-right: 0% + 5pt)"),
            ("#set block(stroke: (left: red)); #context panic(repr(block.stroke))",
             "error: panicked with: (left: rgb(\"#ff4136\"))"),
            ("#set block(stroke: red); #set block(stroke: (left: 2pt)); #context panic(repr(block.stroke))",
             "error: panicked with: (\n  left: 2pt + rgb(\"#ff4136\"),\n  top: rgb(\"#ff4136\"),\n  right: rgb(\"#ff4136\"),\n  bottom: rgb(\"#ff4136\"),\n)"),
            ("#set rect(stroke: red); #set rect(stroke: 4pt); #context panic(repr(rect.stroke))",
             "error: panicked with: 4pt + rgb(\"#ff4136\")"),
            ("#set rect(stroke: (left: red)); #context panic(repr(rect.stroke))",
             "error: panicked with: (left: rgb(\"#ff4136\"))"),
            ("#set line(stroke: red); #set line(stroke: 2pt); #context panic(repr(line.stroke))",
             "error: panicked with: 2pt + rgb(\"#ff4136\")"),
            ("#set block(stroke: none); #context panic(repr(block.stroke))",
             "error: panicked with: none"),
            ("#set box(baseline: 20%); #context panic(repr(box.baseline))",
             "error: panicked with: (shift: 20% + 0pt)"),
            ("#set box(baseline: bottom); #context panic(repr(box.baseline))",
             "error: panicked with: (at: bottom)"),
            ("#set block(above: 1fr); #context panic(repr(block.above))",
             "error: panicked with: 1fr"),
            ("#set block(height: 2pt); #context panic(repr(block.height))",
             "error: panicked with: 0% + 2pt"),
            ("#set page(margin: (left: 1cm)); #context panic(repr(page.margin))",
             "error: panicked with: (left: 0% + 28.35pt)"),
            ("#set page(margin: (x: 1cm)); #context panic(repr(page.margin))",
             "error: panicked with: (left: 0% + 28.35pt, right: 0% + 28.35pt)"),
            ("#set page(margin: (inside: 1cm)); #context panic(repr(page.margin))",
             "error: panicked with: (inside: 0% + 28.35pt)"),
            ("#set page(width: 10cm); #context panic(repr(page.width))",
             "error: panicked with: 283.46pt"),
            ("#set page(\"a5\"); #context panic(repr(page.width))",
             "error: panicked with: 419.53pt"),
            ("#set page(paper: \"a5\"); #context panic(repr(page.height))",
             "error: panicked with: 595.28pt"),
            ("#set par(first-line-indent: 1em); #context panic(repr(par.first-line-indent))",
             "error: panicked with: (amount: 1em, all: false)"),
            ("#set par(first-line-indent: (amount: 1em)); #context panic(repr(par.first-line-indent))",
             "error: panicked with: (amount: 1em, all: false)"),
            ("#set text(font: \"New Computer Modern\"); #context panic(repr(text.font))",
             "error: panicked with: \"new computer modern\""),
            ("#set text(font: (\"A\", \"B\")); #context panic(repr(text.font))",
             "error: panicked with: (\"a\", \"b\")"),
            ("#set text(weight: \"bold\"); #context panic(repr(text.weight))",
             "error: panicked with: \"bold\""),
            ("#set text(weight: 500); #context panic(repr(text.weight))",
             "error: panicked with: \"medium\""),
            ("#set text(variations: (wght: 300)); #set text(variations: (wdth: 50)); #context panic(repr(text.variations))",
             "error: panicked with: (wght: 300.0, wdth: 50.0)"),
            ("#set text(features: (\"frac\",)); #context panic(repr(text.features))",
             "error: panicked with: (frac: 1)"),
            ("#set text(stroke: red); #context panic(repr(text.stroke))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set text(tracking: 1pt); #context panic(repr(text.tracking))",
             "error: panicked with: 1pt"),
            ("#set text(size: 2em); #context panic(repr(text.size))",
             "error: panicked with: 22pt"),
            ("#set text(region: \"BR\"); #context panic(repr(text.region))",
             "error: panicked with: \"BR\""),
            ("#set text(top-edge: 2pt); #context panic(repr(text.top-edge))",
             "error: panicked with: 2pt"),
            ("#set grid(stroke: red); #context panic(repr(grid.stroke))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set grid(inset: 2pt); #context panic(repr(grid.inset))",
             "error: panicked with: 0% + 2pt"),
            ("#set table(fill: red); #context panic(repr(table.fill))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set heading(supplement: [X]); #context panic(repr(heading.supplement))",
             "error: panicked with: [X]"),
            ("#set list(marker: [-]); #context panic(repr(list.marker))",
             "error: panicked with: [-]"),
            ("#set enum(numbering: \"a)\"); #context panic(repr(enum.numbering))",
             "error: panicked with: \"a)\""),
            ("#set columns(gutter: 2pt); #context panic(repr(columns.gutter))",
             "error: panicked with: 0% + 2pt"),
            ("#set place(dx: 2pt); #context panic(repr(place.dx))",
             "error: panicked with: 0% + 2pt"),
            ("#set rect(width: 2pt); #context panic(repr(rect.width))",
             "error: panicked with: 0% + 2pt"),
            ("#set image(width: 2pt); #context panic(repr(image.width))",
             "error: panicked with: 0% + 2pt"),
            ("#set text(fill: gradient.linear(red, blue)); #context panic(repr(type(text.fill)))",
             "error: panicked with: gradient"),
            ("#set rect(stroke: red); #context panic(repr(type(rect.stroke)))",
             "error: panicked with: stroke"),
            ("#set rect(stroke: red); #context panic(rect.stroke == stroke(red))",
             "error: panicked with: true"),
            ("#set rect(stroke: red); #[#set rect(stroke: 4pt); #context panic(rect.stroke == 4pt + red)]",
             "error: panicked with: true"),
            ("#set heading(numbering: (..n) => n); #context panic(repr((heading.numbering)(1, 2)))",
             "error: panicked with: arguments(1, 2)"),
            ("#set heading(numbering: (..n) => none); #context heading.numbering(1)",
             "error: `numbering` is not a valid method for type `function`"),
            ("#set heading(numbering: \"1.\"); #context heading.numbering(1)",
             "error: `numbering` is not a valid method for type `function`"),
            ("#set heading(numbering: (..n) => none); #heading.numbering(1)",
             "error: can only be used when context is known"),
            ("#set heading(numbering: (..n) => none); #context $std.heading.numbering(#1)$",
             "error: `numbering` is not a valid method for type `function`"),
            ("#set heading(numbering: \"1.\"); #context $std.heading.numbering(#1)$",
             "error: `numbering` is not a valid method for type `function`"),
            ("#set math.equation(numbering: \"(1)\"); #context panic(repr(math.equation.numbering))",
             "error: panicked with: \"(1)\""),
            ("#set math.equation(block: true); #context panic(repr(math.equation.block))",
             "error: panicked with: true"),
            ("#set strong(delta: 100); #context panic(repr(strong.delta))",
             "error: panicked with: 100"),
            ("#set text(lang: \"de\"); #context panic(repr(text.lang))",
             "error: panicked with: \"de\""),
            ("#text(lang: \"es\", context panic(repr(text.lang)))",
             "error: panicked with: \"es\""),
            ("#text(fill: red, context panic(repr(text.fill)))",
             "error: panicked with: rgb(\"#ff4136\")"),
            ("#set text(size: 20pt); #context panic(repr(text.size))",
             "error: panicked with: 20pt"),
            ("#set rotate(45deg); #context panic(repr(rotate.angle))",
             "error: panicked with: 45deg"),
            ("#set scale(50%); #context panic(repr(scale.x))",
             "error: panicked with: 50%"),
            ("#set outline(indent: auto); #context panic(repr(outline.indent))",
             "error: panicked with: auto"),
            ("#show heading: set text(blue); #heading[A #context panic(repr(text.fill))]",
             "error: panicked with: rgb(\"#0074d9\")"),
            ("#show heading: set block(above: 7pt); #heading[A #context panic(repr(block.above))]",
             "error: panicked with: 7pt"),
            ("#set document(author: \"x\"); #context panic(repr(document.author))",
             "error: panicked with: (\"x\",)"),
            ("#set par(first-line-indent: 1em); #set par(first-line-indent: (all: true)); #context panic(repr(par.first-line-indent))",
             "error: panicked with: (amount: 1em, all: true)"),
            ("#set figure(supplement: \"Fig\"); #context panic(repr(figure.supplement))",
             "error: panicked with: [Fig]"),
            ("#set rect(radius: (left: 2pt)); #context panic(repr(rect.radius))",
             "error: panicked with: (top-left: 0% + 2pt, bottom-left: 0% + 2pt)"),
            ("#set text(costs: (hyphenation: 50%)); #set text(costs: (runt: 20%)); #context panic(repr(text.costs))",
             "error: panicked with: (\n  hyphenation: 50%,\n  runt: 20%,\n  widow: 100%,\n  orphan: 100%,\n)"),
            ("#context panic(repr(block.inset))",
             "error: panicked with: (:)"),
            ("#context panic(repr(text.font))",
             "error: panicked with: \"libertinus serif\""),
            ("#context panic(repr(page.number-align))",
             "error: panicked with: center + bottom"),
            ("#context panic(repr(par.justification-limits))",
             "error: panicked with: (\n  spacing: (min: 66.67% + 0pt, max: 150% + 0pt),\n  tracking: (min: 0pt, max: 0pt),\n)"),
            ("#context panic(repr(heading.body))",
             "error: function `heading` does not contain field `body`"),
            ("#context panic(repr(block.spacing))",
             "error: function `block` does not contain field `spacing`"),
            ("#context panic(repr(type(figure.caption)))",
             "error: panicked with: function"),
            ("#panic(repr(block.above))",
             "error: can only be used when context is known"),
        ]
        .into_iter()
        .enumerate()
        {
            let output = compile(&format!("read-{index}"), text);
            assert_eq!(error(&output), message, "{text}");
        }
    }

    #[test]
    fn calls_of_get_rules_follow_the_language() {
        let context = vec![
            "try wrapping this in a `context` expression".to_owned(),
            "the `context` expression should wrap everything that depends on this function".to_owned(),
        ];
        for (index, (text, message, expected)) in [
            ("#set heading(numbering: (..n) => none)\n#heading.numbering(1)",
             "error: can only be used when context is known", context.clone()),
            ("#text.lang", "error: can only be used when context is known", context.clone()),
            ("#block.above", "error: can only be used when context is known", context.clone()),
            ("#set heading(numbering: (..n) => none)\n#context heading.numbering(1)",
             "error: `numbering` is not a valid method for type `function`",
             vec!["to call the stored function, wrap the field access in parentheses: `(heading.numbering)(..)`".to_owned()]),
            ("#set heading(numbering: \"1.\")\n#context heading.numbering(1)",
             "error: `numbering` is not a valid method for type `function`",
             vec!["to access the `numbering` field, remove the function arguments: `heading.numbering`".to_owned()]),
            ("#set heading(numbering: (..n) => none)\n#context $std.heading.numbering(#1)$",
             "error: `numbering` is not a valid method for type `function`",
             vec!["to call the stored function, use code mode and wrap the field access in parentheses: `#(std.heading.numbering)(..)`".to_owned()]),
            ("#set heading(numbering: \"1.\")\n#context $std.heading.numbering(#1)$",
             "error: `numbering` is not a valid method for type `function`",
             vec!["try adding a space before the parentheses".to_owned()]),
        ]
        .into_iter()
        .enumerate()
        {
            let output = compile(&format!("call-{index}"), text);
            assert_eq!(error(&output), message, "{text}");
            assert_eq!(hints(&output), expected, "{text}");
        }
    }

    #[test]
    fn get_rules_compile_like_the_language() {
        for (index, text) in [
            "#set rect(stroke: red)\n#context { assert(type(rect.stroke) == stroke); assert(rect.stroke.paint == red) }\n#[#set rect(stroke: 4pt)\n#context assert(rect.stroke == 4pt + red)]\n#context assert(rect.stroke == stroke(red))",
            "#set heading(numbering: (..n) => n)\n#context assert((heading.numbering)(1, 2) == arguments(1, 2))",
            "#context assert(type(figure.caption) == function)",
            "#set block(spacing: 3pt)\n#context assert(block.above == 3pt and block.below == 3pt)",
        ]
        .into_iter()
        .enumerate()
        {
            let output = compile(&format!("ok-{index}"), text);
            assert!(output.status.success(), "{text}: {}", String::from_utf8_lossy(&output.stderr));
        }
    }
}

/// Math calls package: calls in math mode follow the language's rules.
mod math_calls_package {
    use super::BIN;
    use std::fs;
    use std::process::{Command, Output};

    fn compile(name: &str, text: &str) -> Output {
        let dir = std::env::temp_dir()
            .join(format!("tekt-math-calls-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.typ"), text).unwrap();
        let output = Command::new(BIN)
            .current_dir(&dir)
            .args(["compile", "main.typ", "o.pdf"])
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        fs::remove_dir_all(dir).unwrap();
        output
    }

    /// The first error, up to its location line.
    fn error(output: &Output) -> String {
        let stderr = String::from_utf8_lossy(&output.stderr);
        stderr
            .lines()
            .skip_while(|line| !line.starts_with("error"))
            .take_while(|line| !line.trim_start().starts_with('┌'))
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn hints(output: &Output) -> Vec<String> {
        let stderr = String::from_utf8_lossy(&output.stderr);
        stderr
            .lines()
            .filter_map(|line| line.trim().strip_prefix("= hint: ").map(str::to_owned))
            .collect()
    }

    #[test]
    fn math_calls_give_the_language_values_and_errors() {
        for (index, (text, message)) in [
            ("#let args(..b) = b; #let e = $args(a, b)$; #panic(e.body.text)",
             "error: panicked with: arguments([a], [b])"),
            ("#let args(..b) = b; #let e = $args(,x,,y,,)$; #panic(e.body.text)",
             "error: panicked with: arguments([], [x], [], [y], [])"),
            ("#let args(..b) = b; #let e = $args(a: b, 1, 2; 3, 4)$; #panic(e.body.text)",
             "error: panicked with: arguments(a: [b], ([1], [2]), ([3], [4]))"),
            ("#let args(..b) = b; #let e = $args(a;b)$; #panic(e.body.text)",
             "error: panicked with: arguments(([a],), ([b],))"),
            ("#let args(..b) = b; #let e = $args(a, b; c, d; e, f)$; #panic(e.body.text)",
             "error: panicked with: arguments(([a], [b]), ([c], [d]), ([e], [f]))"),
            ("#let args(..b) = b; #let e = $args(a;  ; c)$; #panic(e.body.text)",
             "error: panicked with: arguments(([a],), ([],), ([c],))"),
            ("#let args(..b) = b; #let e = $args(#false;)$; #panic(e.body.text)",
             "error: panicked with: arguments(false)"),
            ("#let args(..b) = b; #let e = $args(#true ;)$; #panic(e.body.text)",
             "error: panicked with: arguments((true,))"),
            ("#let args(..b) = b; #let e = $args(#true;;)$; #panic(e.body.text)",
             "error: panicked with: arguments((true,))"),
            ("#let args(..b) = (b.pos(), b.named()); #let e = $args(1, 2; a: b, 3, 4)$; #panic(e.body.text)",
             "error: panicked with: ((([1], [2]), ([3], [4])), (a: [b]))"),
            ("#let args(..b) = b; #let dict = (one: 1); #let e = $args(1; ..dict; 2;)$; #panic(e.body.text)",
             "error: panicked with: arguments(one: 1, ([1],), (), ([2],))"),
            ("#let func(a: 1, b: 1) = (a: a, b: b); #let dict = (a: 2, b: 2); #let e = $func(..dict)$; #panic(e.body.text)",
             "error: panicked with: (a: 2, b: 2)"),
            ("#let args(..b) = b; #let e = $args(a: b, ..#range(0, 4))$; #panic(e.body.text)",
             "error: panicked with: arguments(a: [b], 0, 1, 2, 3)"),
            ("$ phi(x, alpha: y) $",
             "error: named-argument syntax can only be used with functions"),
            ("$ phi(x, ..alpha) $",
             "error: spread-argument syntax can only be used with functions"),
            ("$ phi(x, alpha: y, ..z) $",
             "error: named-argument syntax can only be used with functions"),
            ("$ vec(#1) $",
             "error: expected content, found integer"),
            ("#let int = int; $ int(int()) $",
             "error: missing argument: value"),
            ("$ bracket.l(x, nope: #1) $",
             "error: unexpected argument: nope"),
            ("#let e = $bracket.l(x, size: #400%)$; #panic(repr(e.body.size))",
             "error: panicked with: 400% + 0pt"),
        ]
        .into_iter()
        .enumerate()
        {
            let output = compile(&format!("error-{index}"), text);
            assert_eq!(error(&output), message, "{text}");
        }
    }

    #[test]
    fn math_calls_compile_like_the_language() {
        for (index, text) in [
            "#let test(a, b) = if a != b { panic(\"Assertion failed: \" + repr(a) + \" != \" + repr(b)) }\n#test($sin(1)$, $sin(#1)$)",
            "#let test(a, b) = if a != b { panic(\"Assertion failed: \" + repr(a) + \" != \" + repr(b)) }\n#test($phi(a , b ; c)$, $phi/**/(a , b ; c)$)",
            "#let test(a, b) = if a != b { panic(\"Assertion failed: \" + repr(a) + \" != \" + repr(b)) }\n#test($ceil.l(x)$, $ceil(x)$)",
        ]
        .into_iter()
        .enumerate()
        {
            let output = compile(&format!("ok-{index}"), text);
            assert!(output.status.success(), "{text}: {}", String::from_utf8_lossy(&output.stderr));
        }
    }

    #[test]
    fn non_function_arguments_carry_the_language_hints() {
        let output = compile("hints", "$ phi(x, alpha: y, ..z) $");
        assert_eq!(
            hints(&output),
            [
                "`phi` is not a function",
                "to render the colon as text, escape it: `alpha\\: y`",
                "`phi` is not a function",
                "to render the dots as text, add a space: `.. z`",
            ]
        );
    }
}

/// Domain contracts pilot: `int`, `float` and `range` follow the clauses of
/// their L0 contracts, measured against the pinned vanilla.
mod domain_contracts_pilot {
    use super::BIN;
    use std::fs;
    use std::process::Command;

    #[test]
    fn reference_clauses_follow_the_language() {
        let dir =
            std::env::temp_dir().join(format!("tekt-contracts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut failures = Vec::new();
        for (index, (text, message, hints)) in [
            ("#panic(repr(int(5)))", "error: panicked with: 5", &[][..]),
            ("#panic(repr(int(-5)))", "error: panicked with: -5", &[][..]),
            ("#panic(repr(int(true)))", "error: panicked with: 1", &[][..]),
            ("#panic(repr(int(false)))", "error: panicked with: 0", &[][..]),
            ("#panic(repr(int(3.9)))", "error: panicked with: 3", &[][..]),
            ("#panic(repr(int(-3.9)))", "error: panicked with: -3", &[][..]),
            ("#panic(repr(int(1e300)))", "error: number too large", &[][..]),
            ("#panic(repr(int(float.nan)))", "error: panicked with: 0", &[][..]),
            ("#panic(repr(int(float.inf)))", "error: number too large", &[][..]),
            ("#panic(repr(int(decimal(\"2.7\"))))", "error: panicked with: 2", &[][..]),
            ("#panic(repr(int(decimal(\"-2.7\"))))", "error: panicked with: -2", &[][..]),
            // `int(decimal("1e30"))` stops in `decimal()`, another owner, outside the pilot.
            // Float and decimal bounds of `int`.
            ("#panic(repr(int(-9223372036854775809.5)))", "error: number too large", &[][..]),
            ("#panic(repr(int(-9223372036854775808.0)))", "error: number too large", &[][..]),
            ("#panic(repr(int(-9223372036854775807.0)))", "error: number too large", &[][..]),
            ("#panic(repr(int(-9223372036854774784.0)))", "error: panicked with: -9223372036854774784", &[][..]),
            ("#panic(repr(int(9223372036854775807.0)))", "error: number too large", &[][..]),
            ("#panic(repr(int(9223372036854774784.0)))", "error: panicked with: 9223372036854774784", &[][..]),
            ("#panic(repr(int(decimal(\"-9223372036854775808\"))))", "error: panicked with: -9223372036854775808", &[][..]),
            ("#panic(repr(int(decimal(\"-9223372036854775809\"))))", "error: number too large", &[][..]),
            // Rejection order (`rejects_order`), measured with further probes.
            ("#panic(repr(int(\"1\", base: \"x\")))", "error: expected integer, found string", &[][..]),
            ("#panic(repr(int(\"1\", base: 2.5)))", "error: expected integer, found float", &[][..]),
            ("#panic(repr(int(5pt, base: 1)))", "error: expected integer, boolean, float, decimal, or string, found length", &[][..]),
            ("#panic(repr(int(\"1\", base: 1, foo: 2)))", "error: unexpected argument: foo", &[][..]),
            ("#panic(repr(int(foo: 1)))", "error: missing argument: value", &[][..]),
            ("#panic(repr(int(1, 2, foo: 3)))", "error: unexpected argument", &[][..]),
            ("#panic(repr(int(foo: 3, 1, 2)))", "error: unexpected argument: foo", &[][..]),
            ("#panic(repr(int(5pt, 2)))", "error: expected integer, boolean, float, decimal, or string, found length", &[][..]),
            ("#panic(repr(int(5pt, foo: 1)))", "error: expected integer, boolean, float, decimal, or string, found length", &[][..]),
            ("#panic(repr(int(5pt, base: \"x\")))", "error: expected integer, boolean, float, decimal, or string, found length", &[][..]),
            ("#panic(repr(int(\"1\", 2, base: \"x\")))", "error: expected integer, found string", &[][..]),
            ("#panic(repr(int(value: 1, foo: 2)))", "error: the argument `value` is positional", &["try removing `value:`"][..]),
            ("#panic(repr(int(foo: 2, value: 1)))", "error: the argument `value` is positional", &["try removing `value:`"][..]),
            ("#panic(repr(float(foo: 1)))", "error: missing argument: value", &[][..]),
            ("#panic(repr(float(5pt, 2)))", "error: expected float, boolean, integer, decimal, ratio, or string, found length", &[][..]),
            ("#panic(repr(float(5pt, foo: 1)))", "error: expected float, boolean, integer, decimal, ratio, or string, found length", &[][..]),
            ("#panic(repr(range(foo: 1)))", "error: missing argument: end", &[][..]),
            ("#panic(repr(range(1.5, foo: 1)))", "error: expected integer, found float", &[][..]),
            ("#panic(repr(range(1, foo: 1, step: 0)))", "error: number must not be zero", &[][..]),
            ("#panic(repr(range(1, step: 0, foo: 1)))", "error: number must not be zero", &[][..]),
            ("#panic(repr(range(1, step: 1.5, inclusive: 2)))", "error: expected boolean, found integer", &[][..]),
            ("#panic(repr(range(1, inclusive: 2, step: 1.5)))", "error: expected boolean, found integer", &[][..]),
            ("#panic(repr(range(end: 1, foo: 2)))", "error: the argument `end` is positional", &["try removing `end:`"][..]),
            ("#panic(repr(int(\"42\")))", "error: panicked with: 42", &[][..]),
            ("#panic(repr(int(\"-42\")))", "error: panicked with: -42", &[][..]),
            ("#panic(repr(int(\"+42\")))", "error: panicked with: 42", &[][..]),
            ("#panic(repr(int(\"−42\")))", "error: panicked with: -42", &[][..]),
            ("#panic(repr(int(\" 42\")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(\"42 \")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(\"4_2\")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(\"\")))", "error: string must not be empty", &[][..]),
            ("#panic(repr(int(\"abc\")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(\"9223372036854775807\")))", "error: panicked with: 9223372036854775807", &[][..]),
            ("#panic(repr(int(\"9223372036854775808\")))", "error: integer value is too large", &["value does not fit into a signed 64-bit integer", "try using a floating point number"][..]),
            ("#panic(repr(int(\"-9223372036854775808\")))", "error: panicked with: -9223372036854775808", &[][..]),
            ("#panic(repr(int(\"-9223372036854775809\")))", "error: integer value is too small", &["value does not fit into a signed 64-bit integer", "try using a floating point number"][..]),
            ("#panic(repr(int(\"ff\", base: 16)))", "error: panicked with: 255", &[][..]),
            ("#panic(repr(int(\"FF\", base: 16)))", "error: panicked with: 255", &[][..]),
            ("#panic(repr(int(\"-ff\", base: 16)))", "error: panicked with: -255", &[][..]),
            ("#panic(repr(int(\"z\", base: 36)))", "error: panicked with: 35", &[][..]),
            ("#panic(repr(int(\"2\", base: 2)))", "error: string contains invalid digits for a base 2 integer", &[][..]),
            ("#panic(repr(int(\"10\", base: 1)))", "error: base must be between 2 and 36", &[][..]),
            ("#panic(repr(int(\"10\", base: 37)))", "error: base must be between 2 and 36", &[][..]),
            ("#panic(repr(int(10, base: 16)))", "error: base is only supported for strings", &[][..]),
            ("#panic(repr(int(\"\", base: 16)))", "error: string must not be empty", &[][..]),
            ("#panic(repr(int(\"0x10\")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(\"1.5\")))", "error: string contains invalid digits", &[][..]),
            ("#panic(repr(int(5pt)))", "error: expected integer, boolean, float, decimal, or string, found length", &[][..]),
            ("#panic(repr(int([5])))", "error: expected integer, boolean, float, decimal, or string, found content", &[][..]),
            ("#panic(repr(int(none)))", "error: expected integer, boolean, float, decimal, or string, found none", &[][..]),
            ("#panic(repr(int()))", "error: missing argument: value", &[][..]),
            ("#panic(repr(int(1, 2)))", "error: unexpected argument", &[][..]),
            ("#panic(repr(int(1, foo: 2)))", "error: unexpected argument: foo", &[][..]),
            ("#panic(repr(int(50%)))", "error: expected integer, boolean, float, decimal, or string, found ratio", &[][..]),
            ("#panic(repr(int(2fr)))", "error: expected integer, boolean, float, decimal, or string, found fraction", &[][..]),
            ("#panic(repr(int(int)))", "error: expected integer, boolean, float, decimal, or string, found type", &[][..]),
            ("#panic(repr(float(1.5)))", "error: panicked with: 1.5", &[][..]),
            ("#panic(repr(float(2)))", "error: panicked with: 2.0", &[][..]),
            ("#panic(repr(float(true)))", "error: panicked with: 1.0", &[][..]),
            ("#panic(repr(float(false)))", "error: panicked with: 0.0", &[][..]),
            ("#panic(repr(float(\"1.5\")))", "error: panicked with: 1.5", &[][..]),
            ("#panic(repr(float(\"-1.5\")))", "error: panicked with: -1.5", &[][..]),
            ("#panic(repr(float(\"−1.5\")))", "error: panicked with: -1.5", &[][..]),
            ("#panic(repr(float(\"1e3\")))", "error: panicked with: 1000.0", &[][..]),
            ("#panic(repr(float(\"inf\")))", "error: panicked with: float.inf", &[][..]),
            ("#panic(repr(float(\"-inf\")))", "error: panicked with: -float.inf", &[][..]),
            ("#panic(repr(float(\"nan\")))", "error: panicked with: float.nan", &[][..]),
            ("#panic(repr(float(\"NaN\")))", "error: panicked with: float.nan", &[][..]),
            ("#panic(repr(float(\"\")))", "error: invalid float: ", &[][..]),
            ("#panic(repr(float(\"abc\")))", "error: invalid float: abc", &[][..]),
            ("#panic(repr(float(\" 1.5\")))", "error: invalid float:  1.5", &[][..]),
            ("#panic(repr(float(decimal(\"1.5\"))))", "error: panicked with: 1.5", &[][..]),
            ("#panic(repr(float(50%)))", "error: panicked with: 0.5", &[][..]),
            ("#panic(repr(float(5pt)))", "error: expected float, boolean, integer, decimal, ratio, or string, found length", &[][..]),
            ("#panic(repr(float([1])))", "error: expected float, boolean, integer, decimal, ratio, or string, found content", &[][..]),
            ("#panic(repr(float(none)))", "error: expected float, boolean, integer, decimal, ratio, or string, found none", &[][..]),
            ("#panic(repr(float()))", "error: missing argument: value", &[][..]),
            ("#panic(repr(float(1, 2)))", "error: unexpected argument", &[][..]),
            ("#panic(repr(float(1, foo: 2)))", "error: unexpected argument: foo", &[][..]),
            ("#panic(repr(range(5)))", "error: panicked with: (0, 1, 2, 3, 4)", &[][..]),
            ("#panic(repr(range(2, 5)))", "error: panicked with: (2, 3, 4)", &[][..]),
            ("#panic(repr(range(5, 2)))", "error: panicked with: ()", &[][..]),
            ("#panic(repr(range(0, 10, step: 3)))", "error: panicked with: (0, 3, 6, 9)", &[][..]),
            ("#panic(repr(range(10, 0, step: -3)))", "error: panicked with: (10, 7, 4, 1)", &[][..]),
            ("#panic(repr(range(0, 5, step: 0)))", "error: number must not be zero", &[][..]),
            ("#panic(repr(range(0, 5, step: 1.5)))", "error: expected integer, found float", &[][..]),
            ("#panic(repr(range(1.5)))", "error: expected integer, found float", &[][..]),
            ("#panic(repr(range(\"5\")))", "error: expected integer, found string", &[][..]),
            ("#panic(repr(range()))", "error: missing argument: end", &[][..]),
            ("#panic(repr(range(1, 2, 3)))", "error: unexpected argument", &[][..]),
            ("#panic(repr(range(0, 5, foo: 1)))", "error: unexpected argument: foo", &[][..]),
            ("#panic(repr(range(-3)))", "error: panicked with: ()", &[][..]),
            ("#panic(repr(range(0)))", "error: panicked with: ()", &[][..]),
            ("#panic(repr(range(2, 3, step: 9223372036854775807)))", "error: panicked with: (2,)", &[][..]),
            ("#panic(repr(int(value: 5)))", "error: the argument `value` is positional", &["try removing `value:`"][..]),
            ("#panic(repr(float(value: 5)))", "error: the argument `value` is positional", &["try removing `value:`"][..]),
            ("#panic(repr(range(end: 3)))", "error: the argument `end` is positional", &["try removing `end:`"][..]),
            ("#panic(repr(range(start: 1, end: 3)))", "error: the argument `end` is positional", &["try removing `end:`"][..]),
            ("#panic(repr(range(0, 3, inclusive: true)))", "error: panicked with: (0, 1, 2, 3)", &[][..]),
            ("#panic(repr(range(5, inclusive: true)))", "error: panicked with: (0, 1, 2, 3, 4, 5)", &[][..]),
            ("#panic(repr(range(0, 3, inclusive: 1)))", "error: expected boolean, found integer", &[][..]),
            ("#panic(repr(range(0, 3, step: 1, inclusive: true)))", "error: panicked with: (0, 1, 2, 3)", &[][..]),
        ]
        .into_iter()
        .enumerate()
        {
            let file = format!("case-{index}.typ");
            fs::write(dir.join(&file), text).unwrap();
            let output = Command::new(BIN)
                .current_dir(&dir)
                .args(["compile", &file, "o.pdf"])
                .env("NO_COLOR", "1")
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            let first = stderr.lines().find(|line| line.starts_with("error")).unwrap_or_default();
            let got: Vec<&str> = stderr
                .lines()
                .skip_while(|line| !line.starts_with("error"))
                .take_while(|line| !line.starts_with("warning"))
                .filter_map(|line| line.trim().strip_prefix("= hint: "))
                .collect();
            if first != message || got != hints {
                failures.push(format!("{text}\n  want: {message} {hints:?}\n  got:  {first} {got:?}"));
            }
        }
        fs::remove_dir_all(dir).unwrap();
        assert!(
            failures.is_empty(),
            "{} clause cases differ:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}

/// The message locale mode (ADR-0133 section 3): `--locale` and `TYPST_LOCALE`.
mod message_locale_mode {
    use super::BIN;
    use std::fs;
    use std::process::Command;

    const ENGLISH: &str = "error: missing argument: x\n";
    const PORTUGUESE: &str = "erro: argumento ausente: x\n";

    fn compile(name: &str, args: &[&str], env: Option<&str>) -> (Option<i32>, String) {
        let dir = std::env::temp_dir()
            .join(format!("typst-locale-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.typ"), "#let f(x) = x\n#f()\n").unwrap();
        let mut command = Command::new(BIN);
        command
            .current_dir(&dir)
            .env("NO_COLOR", "1")
            .env_remove("TYPST_LOCALE")
            .arg("compile")
            .args(args)
            .args(["main.typ", "out.pdf"]);
        if let Some(value) = env {
            command.env("TYPST_LOCALE", value);
        }
        let output = command.output().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        (output.status.code(), String::from_utf8_lossy(&output.stderr).into_owned())
    }

    #[test]
    fn the_default_and_the_english_locale_print_the_vanilla_text() {
        let (code, default) = compile("default", &[], None);
        assert_eq!(code, Some(1));
        assert!(default.starts_with(ENGLISH), "{default}");
        let (_, explicit) = compile("en", &["--locale", "en"], None);
        assert_eq!(explicit, default);
        let (_, from_env) = compile("env-en", &[], Some("en"));
        assert_eq!(from_env, default);
    }

    #[test]
    fn the_locale_option_selects_the_message_language() {
        let (code, stderr) = compile("flag", &["--locale", "pt-BR"], None);
        assert_eq!(code, Some(1));
        assert!(stderr.starts_with(PORTUGUESE), "{stderr}");
        assert!(stderr.contains("2 │ #f()"), "the source excerpt is unchanged: {stderr}");
        let (_, lower) = compile("flag-lower", &["--locale", "pt-br"], None);
        assert_eq!(lower, stderr);
    }

    #[test]
    fn the_environment_variable_selects_the_message_language() {
        let (_, stderr) = compile("env", &[], Some("pt-BR"));
        assert!(stderr.starts_with(PORTUGUESE), "{stderr}");
        let (_, overridden) = compile("env-override", &["--locale", "en"], Some("pt-BR"));
        assert!(overridden.starts_with(ENGLISH), "{overridden}");
    }

    #[test]
    fn the_short_format_and_the_cli_own_errors_use_the_locale() {
        let (_, short) = compile(
            "short",
            &["--locale", "pt-BR", "--diagnostic-format", "short"],
            None,
        );
        assert!(short.contains("main.typ:2:2: erro: argumento ausente: x"), "{short}");
        let dir = std::env::temp_dir()
            .join(format!("typst-locale-missing-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let output = Command::new(BIN)
            .current_dir(&dir)
            .env_remove("TYPST_LOCALE")
            .args(["compile", "--locale", "pt-BR", "absent.typ", "out.pdf"])
            .output()
            .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.starts_with("erro: arquivo de entrada não encontrado"),
            "{stderr}"
        );
    }

    fn run_with(source: &str, name: &str, args: &[&str]) -> (Option<i32>, String) {
        let dir = std::env::temp_dir()
            .join(format!("typst-locale-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.typ"), source).unwrap();
        let output = Command::new(BIN)
            .current_dir(&dir)
            .env("NO_COLOR", "1")
            .env_remove("TYPST_LOCALE")
            .arg("compile")
            .args(args)
            .args(["main.typ", "out.pdf"])
            .output()
            .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        (output.status.code(), String::from_utf8_lossy(&output.stderr).into_owned())
    }

    #[test]
    fn labels_and_traces_follow_the_locale() {
        let source = "#let f(x) = int(\"99999999999999999999\")\n#f(1)\n";
        let (_, english) = run_with(source, "labels-en", &[]);
        assert!(english.starts_with("error: integer value is too large\n"), "{english}");
        assert!(
            english.contains("  = hint: try using a floating point number\n"),
            "{english}"
        );
        assert!(english.contains("  while calling `f` at main.typ:2:1\n"), "{english}");
        let (code, pt) = run_with(source, "labels-pt", &["--locale", "pt-BR"]);
        assert_eq!(code, Some(1));
        assert!(pt.starts_with("erro: "), "{pt}");
        assert!(
            pt.contains("  = dica: tente usar um número de ponto flutuante\n"),
            "{pt}"
        );
        assert!(pt.contains("  ao chamar `f` em main.typ:2:1\n"), "{pt}");
        assert!(!pt.contains("hint") && !pt.contains("while calling"), "{pt}");
    }

    #[test]
    fn pages_value_errors_follow_the_locale() {
        let (code, pt) =
            run_with("x", "pages-pt", &["--pages", "0", "--locale", "pt-BR"]);
        assert_eq!(code, Some(2));
        assert!(
            pt.contains("invalid value '0' for '--pages <PAGES>': os números de página começam em um"),
            "{pt}"
        );
        let (_, english) = run_with("x", "pages-en", &["--pages", "0"]);
        assert!(
            english.contains(
                "invalid value '0' for '--pages <PAGES>': page numbers start at one"
            ),
            "{english}"
        );
    }

    #[test]
    fn an_unknown_locale_is_a_value_error() {
        let (code, stderr) = compile("bad", &["--locale", "fr"], None);
        assert_eq!(code, Some(2));
        assert!(
            stderr.contains("invalid value 'fr' for '--locale <LOCALE>'"),
            "{stderr}"
        );
        assert!(stderr.contains("[possible values: en, pt-BR]"), "{stderr}");
        let (code, stderr) = compile("bad-env", &[], Some("fr"));
        assert_eq!(code, Some(2));
        assert!(stderr.contains("invalid value 'fr'"), "{stderr}");
    }
}

/// Locatable elements parity (2026-12-04): number of elements of the
/// top-level JSON array that `typst query` prints.
fn query_count(input: &PathBuf, selector: &str) -> Result<usize, String> {
    let result = Command::new(BIN)
        .arg("query")
        .arg(input)
        .arg(selector)
        .output()
        .unwrap();
    if result.status.code() != Some(0) {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    let (mut depth, mut count, mut in_string, mut escaped) =
        (0usize, 0usize, false, false);
    for c in String::from_utf8_lossy(&result.stdout).chars() {
        if in_string {
            escaped = !escaped && c == '\\';
            in_string = escaped || c != '"';
            continue;
        }
        match c {
            '"' => in_string = true,
            '[' | '{' => {
                if depth == 1 {
                    count += 1;
                }
                depth += 1;
            }
            ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    Ok(count)
}

/// Locatable elements parity (2026-12-04): the probe document of the owner's
/// measurement and the counts of the pinned vanilla for each selector.
#[test]
fn locatable_elements_query_counts_follow_vanilla() {
    let probe = "#set heading(numbering: \"1.\")\n#set math.equation(numbering: \"(1)\")\n#title[T]\n= H <h>\nPar one #emph[e] #strong[s] #link(\"https://x.y\")[l] #underline[u] #overline[o] #strike[k] #highlight[g] `raw`\n\n- a\n+ b\n/ t: d\n\n#quote[q]\n#figure(rect(), caption: [c]) <f>\n@f #footnote[fn]\n$ x $\n#divider()\n#metadata(1)\n#outline()\n#table([a])\n";
    let input = temp_typ("locatable-probe", probe);
    let expected = [
        ("title", 1),
        ("strong", 2),
        ("link", 1),
        ("underline", 1),
        ("overline", 1),
        ("strike", 1),
        ("highlight", 1),
        ("raw", 1),
        ("list", 1),
        ("enum", 1),
        ("quote", 1),
        ("figure.caption", 1),
        ("ref", 1),
        ("footnote.entry", 1),
        ("terms", 1),
        ("divider", 1),
        ("heading", 2),
        ("emph", 1),
        ("figure", 1),
        ("footnote", 1),
        ("math.equation", 1),
        ("metadata", 1),
        ("outline", 1),
        ("outline.entry", 1),
        ("table", 1),
    ];
    let actual: Vec<_> = expected
        .iter()
        .map(|(selector, _)| (*selector, query_count(&input, selector)))
        .collect();
    cleanup(&[&input]);
    for ((selector, count), (_, got)) in expected.iter().zip(actual) {
        assert_eq!(got, Ok(*count), "typst query {selector}");
    }
}

/// Locatable elements parity (2026-12-04): query output names a footnote
/// entry `entry`, the element name the pinned vanilla prints.
#[test]
fn locatable_footnote_entry_query_names_the_element_entry() {
    let input = temp_typ("locatable-footnote-entry", "A#footnote[fn]\n");
    let result = Command::new(BIN)
        .arg("query")
        .arg(&input)
        .arg("footnote.entry")
        .output()
        .unwrap();
    cleanup(&[&input]);
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(stdout.contains("\"func\":\"entry\""), "{stdout}");
    assert!(!stdout.contains("\"footnote.entry\""), "{stdout}");
}

/// Locatable elements parity (2026-12-04): `here()` inside a show rule and
/// the shown element's own location, measured with the pinned vanilla.
#[test]
fn locatable_elements_show_rule_locations_follow_vanilla() {
    let rule = |name: &str| {
        format!(
            "#show {name}: it => [#it#context [#metadata((\"{name}\", here().page(), it.location().page())) <m>]]\n"
        )
    };
    let mut document: String =
        ["link", "raw", "list", "quote", "divider", "terms", "title", "underline"]
            .iter()
            .map(|name| rule(name))
            .collect();
    document.push_str(
        "x\n#pagebreak()\n#link(\"https://a.b\")[l] `r` #underline[u] #quote[q]\n- a\n#pagebreak()\n#divider()\n/ t: d\n#title[X]\n",
    );
    let input = temp_typ("locatable-show-here", &document);
    let result = Command::new(BIN)
        .arg("eval")
        .arg("query(<m>).map(m => m.value)")
        .arg("--in")
        .arg(&input)
        .output()
        .unwrap();
    cleanup(&[&input]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "[[\"link\",2,2],[\"raw\",2,2],[\"underline\",2,2],[\"quote\",2,2],[\"list\",2,2],[\"divider\",3,3],[\"terms\",3,3],[\"title\",3,3]]"
    );
}
