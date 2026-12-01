# Proposta de pacote: fontes e itens de `import`

**30 de novembro de 2026 · aprovado pelo dono em 30/11/2026 (“Aprovo A–C”, no chat) sob a [ADR-0127](../adr/adr-0127-l0-gate-stop-vs-continuous-flow.md) §1 (diagnósticos observáveis)**

Escolhido pela revisão de L1 depois do [pacote de trechos de texto](text-runs-package-2026-11-26.pt-BR.md). Na suíte oficial, é o maior grupo de testes com uma causa só em L1. São 31 testes de `scripting/import.typ` e `closure.typ` que falham com a mesma mensagem do Tekt, `import: a fonte tem de ser um caminho string ou um módulo`. O segundo maior grupo, chamadas em modo math (`math/call.typ`, 10 testes), fica para depois.

## Os problemas

1. **`import` só aceita uma string literal ou um módulo.** O vanilla aceita qualquer expressão que dê caminho, string, módulo, função nativa ou tipo. Por isso o Tekt rejeita:
   - **string em variável:** `#let p = "m.typ"` seguido de `#import p as q`;
   - **caminho:** `#import path("m.typ"): v`;
   - **escopo de função:** `#import enum: item`, `#import table.cell`;
   - **escopo de tipo:** `#import array: zip`, `#import str: from-unicode`.
2. **Os itens não percorrem caminhos aninhados.** `#import std: calc.pow` e `#import "module.typ": chap2.chap1.name` dão `unresolved import`.
3. **`as` com itens não liga o módulo.** Depois de `#import "m.typ" as mm: v`, `mm` não existe no Tekt.
4. **Mensagens diferentes das da linguagem:** importação cíclica, diretório, item ausente, fonte inválida, closure, `include` de tipo inválido, e o aviso de renomear para o mesmo nome, que o Tekt não emite.

## Medição

HEAD `5252a1518`, árvore com a alteração de outra autoria em `layout/decorations` (`git diff HEAD --stat`: 5 arquivos, nenhum de `eval`). Cristalino debug `8d59ccfa8209d7a22f166fa81e73d891c15beb33e77656da6dc0bbe07180bec4`, compilado em 26/11 do mesmo código Rust que `5252a1518`, com a mesma alteração de outra autoria. Vanilla `lab/typst-original/target/release/typst`. Sondas de 20:40 a 21:08 de Brasília.

**Os testes de `scripting/import.typ` com os arquivos de apoio.** Medi com um script descartável que roda cada teste num diretório com `module.typ` e `modules/`. Ele também acrescenta, no topo de cada arquivo, as definições do harness do upstream (`test`, `conifer`, `forest`, de `tests/src/world.rs:233-284`). Assim, a comparação é com o arquivo de apoio presente, e não com o `file not found` da suíte isolada.

- **Saída:** 55 de 101 testes saem iguais e 46 diferentes, em código de saída ou na primeira mensagem (`imp-now.txt`, SHA-256 com prefixo `d3b3aa1a9f6df587`, no scratchpad da sessão).
- **Causa de 43 dos 46:** os problemas 1 a 4. Os 3 restantes (`issue-7393-*`, string não fechada) são do parser.

Sondas avulsas:

| Fonte | Vanilla | Cristalino |
|---|---|---|
| `#import array: *` | compila | `…recebeu type` |
| `#import enum: *` | compila | `…recebeu function` |
| `#import str: from-unicode` | compila | `…recebeu type` |
| `#import calc: pow` | compila | compila |
| `#import std: calc.pow` | compila | `unresolved import: `pow`` |
| `#import "m.typ" as mm: v` e depois `mm.v` | compila | `unknown variable `mm`` |
| `#let p = "m.typ"` e `#import p as q` | compila | `…recebeu str` |
| `#import path("m.typ"): v` | compila | `…recebeu path` |
| `#import p`, sem nome | `dynamic import requires an explicit name` | `…recebeu str` |
| `#let f(x) = x` e `#import f: *` | `cannot import from user-defined functions` | `…recebeu function` |
| `#import 1: a` | `expected path, module, function, or type, found integer` | `…recebeu int` |
| `#import std: calc.pi.x` | `expected module, function, or type, found float` | `unresolved import: `x`` |
| `#import "c.typ"` dentro de `c.typ` | `cyclic import` | `ciclo de importação detectado: ficheiro FileId(2) já está na cadeia de avaliação activa` |
| `#import "dir"` e `#include "dir"` | `failed to load file (is a directory)` | `Is a directory (os error 21)` |
| `#import "m.typ": nope` | `unresolved import` | `unresolved import: `nope`` |
| `#import "m.typ": v as v` | aviso `unnecessary import rename to same name` | sem aviso |
| `#include 1` | `expected path or module, found integer` | `include: caminho deve ser path ou string, recebeu int` |
| `#import std: html`, sem a feature | `cannot import `html` because the `html` feature is not enabled` | compila |

## Causa

- **Fonte:** `eval_module_import` aceita só `Expr::Str` como caminho. Para qualquer outra expressão, avalia e exige `Value::Module`; o resto dá a mensagem em português (`01_core/src/compiler/eval/modules.rs:126-224`). O vanilla avalia a fonte e decide pelo valor: string ou caminho carregam o arquivo, e função nativa, tipo e módulo dão o seu escopo (`lab/typst-original/crates/typst-eval/src/import.rs:23-59`).
- **Itens:** cada item procura só `original_name` no escopo do módulo (`modules.rs:245-257`). O vanilla percorre o caminho do item componente por componente e entra em submódulos, funções e tipos (`import.rs:113-168`).
- **`as` com itens:** o Tekt usa o novo nome só no import simples (`modules.rs:227-239`). O vanilla liga a fonte sob o novo nome antes de tratar os itens (`import.rs:62-77`).
- **O que já existe para isso:**
  - funções nativas já têm escopo, `Func::namespace` (`01_core/src/entities/func.rs:378-388`);
  - tipos não têm escopo enumerável: os campos de tipo são um `match` fixo (`01_core/src/compiler/eval/bindings/field_access/fields.rs:420`);
  - a trava de feature já existe para campos de módulo (`fields.rs:9`).
- **Mensagens:** são literais do consumidor (`modules.rs:150-160` e `:327`). O L0 dono as trata como observáveis (`00_nucleo/prompts/core/compiler/eval/modules.md:73-87`). O mesmo L0 deixa explícito que o aviso de renomear não foi generalizado. Por isso este pacote pede aprovação.

## Escopo proposto

| Parte | Mudança |
|---|---|
| A | A fonte de `import` é qualquer expressão, decidida pelo valor. String e caminho carregam arquivo ou pacote, com `dynamic import requires an explicit name` quando não há nome. Módulo, função nativa e tipo dão o seu escopo. Closure dá `cannot import from user-defined functions`. O resto dá `expected path, module, function, or type, found …`. Os tipos ganham um escopo enumerável, resolvido pelo mesmo acesso a campo, para que `*` funcione. |
| B | Itens com caminho aninhado (`a.b.c`) entram em módulos, funções e tipos, com `unresolved import` e `expected module, function, or type, found …` no componente que falha. A trava de feature vale para itens, como já vale para campos. `as` com itens liga também a fonte. O aviso `unnecessary import rename to same name` vale para `x as x` e `item as item`. |
| C | Mensagens da linguagem: `cyclic import`, `failed to load file (is a directory)` em `import` e `include`, `expected path or module, found …` em `include`, que passa também a aceitar módulo. |

## Compatibilidade e contrato

- **A e B fazem compilar documentos que hoje falham.** Nenhum documento que hoje compila muda, exceto os que importam `std: html` sem a feature: esses passam a dar o erro da linguagem.
- **C e o aviso de B mudam o texto de diagnósticos,** que é contrato observável, para o texto da linguagem.
- **Nada mais muda:** não há flag, padrão, fase nem dependência nova.

## Fora

- **Strings não fechadas em `import`** (`issue-7393-*`): o erro vem do parser e tem outro dono.
- **Chamadas em modo math** (`math/call.typ`): ficam para um pacote próprio.
- **Pacotes locais e `--package-path`:** como no pacote de caminhos.

## Aceitação

1. L0 primeiro, com selos e linhagem limpos: `eval/modules`, mais o dono do escopo de tipo e o de `field_access`, se forem tocados.
2. RED em L1 para cada linha da tabela de sondas: o mesmo resultado do vanilla em sucesso, mensagem e aviso.
3. Os 43 testes de `scripting/import.typ` com os problemas 1 a 4 saem iguais ao vanilla na mesma sonda com arquivos de apoio. Na suíte oficial, nenhum teste que hoje passa pode piorar.
4. Suíte completa do projeto, lint e linhagem reversa, com build em RAM.

## Decisão pedida

Aprovar A–C. A alternativa é aprovar só A e B, que fazem compilar documentos válidos, deixando o texto das mensagens para depois.

## Execução

**30 de novembro de 2026.** HEAD `5252a1518`, árvore não commitada com A–C e a alteração de outra autoria (`git diff HEAD --stat`: 23 arquivos, 5 deles da outra autoria; mais este diagnóstico, não rastreado). Cristalino debug `d5dc20be18ba303b700cfeee8157cf687309399c22eec95856210fcfb07d0358`, compilado em RAM às 21:28.

- **Suíte do projeto:** 11.015 aprovados, 0 falhas, 7 ignorados; doc-tests 5.
- **Lint:** sem violações; só o V17 anterior em `realize/recipes.rs:301`.
- **Linhagem reversa:** 1.034 consumidores, 0 erros.

**Sondas.** Às 21:31, as 19 linhas da tabela de sondas saem iguais ao vanilla em sucesso, mensagem e aviso. Na sonda de `scripting/import.typ` com arquivos de apoio, os testes diferentes do vanilla caíram de 46 para 6 (`imp-after.txt`, no scratchpad da sessão). Os 6 restantes são:

- **`issue-7393-*` (3 testes):** string não fechada; o erro vem do parser, fora do pacote.
- **`import-from-type-scope-item-renamed` e `-nested-import`:** chamam `array.pop` guardado em outro nome. Isso falha no Tekt também sem `import` (`#let p = array.pop` e depois `p((1, 2))` dá `type array has no method `pop``). O defeito já existia na chamada de membros de tipo.
- **`import-nested-item`:** importar o mesmo arquivo duas vezes dá módulos diferentes no Tekt e iguais no vanilla, também sem itens aninhados. O defeito já existia na identidade de módulos.

**Suíte oficial.** De 21:29:24 a 21:31:25, via PDF (`pdf-import.json`, SHA-256 `af4d4697b6e32754c7c6f024ecbd53b6c02c077939fa3e371bdd3cdbb4fa427a`), comparada com `pdf-runs.json`.

- **Melhoraram 29 testes, e nenhum piorou.** Todos são de `scripting/import.typ`.
- **Idênticos ao vanilla:** passaram de 966 para 977.
- **Erros com a mesma mensagem do vanilla:** passaram de 604 para 622.
- **Escopo da suíte:** ela roda cada teste isolado, sem os arquivos de apoio. Por isso, os imports de arquivo continuam terminando em `file not found` dos dois lados.

**Como ficou.**

- **A:**
  - `eval_module_import` avalia a fonte e decide pelo valor.
  - `str` e `path` carregam o arquivo ou pacote. O módulo leva o stem do caminho ou o nome do pacote, e esse nome não barra mais `as` nem itens. Por exemplo, `#import "1.typ" as one` compila.
  - Módulo, função nativa e tipo usam o seu escopo, por `value_scope` em `field_access/fields.rs`.
  - A tabela do escopo de cada tipo foi medida contra o vanilla: 37 tipos, com cada nome candidato tirado dos blocos `#[scope]` do upstream. O Tekt já resolvia exatamente os mesmos membros por acesso a campo.
- **B:**
  - Os itens percorrem o caminho componente a componente, e os erros de todos os itens são devolvidos juntos.
  - A trava de feature dos campos de módulo virou `module_field_gate`, usada pelo acesso a campo, sem mudar as mensagens dele, e pelo `import`.
  - `as` liga a fonte antes dos itens. O aviso de renomear para o mesmo nome vale para fonte identificador e para itens.
- **C:**
  - `cyclic import` vale em `import` e `include`, no trecho da fonte.
  - Em L3, ler um diretório como fonte dá `is a directory`, e `include_source` e `include_path` relatam `failed to load file (…)`.
  - `include` de valor inválido dá `expected path or module, found …`.

**Testes antigos ajustados à linguagem.**

- Três testes de `eval/tests.rs` e um de `stdlib_snapshot/tests.rs` esperavam as mensagens em português de ciclo e de fonte inválida.
- O teste de formas de import sem aviso esperava nenhum aviso em `import std as std`. O vanilla avisa `unnecessary import rename to same name` ali (medido às 21:20), e o teste agora espera esse aviso.

**O que mudou em relação à proposta.** `include` de um módulo continua fora. Os módulos importados são avaliados sem show rules e descartam o conteúdo, então incluir esse conteúdo daria um resultado diferente de incluir o arquivo. O Tekt dá `cannot include a module value`, com a dica de incluir o caminho do arquivo. Nenhum teste da suíte oficial usa essa forma.
