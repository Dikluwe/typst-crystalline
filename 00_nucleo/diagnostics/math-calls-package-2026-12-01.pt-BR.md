# Proposta de pacote: chamadas em modo math

**1º de dezembro de 2026 · aprovado pelo dono em 1º/12/2026 (“Aprovo A–D”, no chat) sob a [ADR-0127](../adr/adr-0127-l0-gate-stop-vs-continuous-flow.md) §1 (comportamento da linguagem e diagnósticos observáveis)**

Escolhido pela revisão de L1 depois do [pacote de regras de leitura](get-rules-package-2026-12-01.pt-BR.md). Na suíte oficial, as chamadas em modo math somam cerca de 21 testes que dão erro onde o vanilla compila, ou o contrário. Todos têm a mesma causa em L1: o cristalino avalia `f(…)` dentro de `$…$` de um jeito próprio, diferente da regra da linguagem. A regra está em `crates/typst-eval/src/call.rs:146-163`, `:460-542` e `:546-602`.

O grupo seguinte é o construtor `symbol` com variantes que são símbolos, com 9 testes em `scripting/methods.typ`. Ele fica para depois porque a causa é outra.

## A regra da linguagem

1. **Função como alvo:** os argumentos são avaliados como argumentos de math (`MathArgs`) e a função é chamada. O resultado é um valor qualquer, que o math mostra com `Value::display`, como faz com `$#x$`.
2. **Argumentos bidimensionais:** um `;` fecha uma linha, e cada linha vira um array posicional. Os argumentos nomeados ficam de fora das linhas.
3. **Alvo que não é função** (`phi(x)`, `sin(1)`, `epsilon.alt(x)`, `ceil.l(x)`): mostra o alvo e, em seguida, os argumentos e a pontuação como conteúdo, dentro de `lr`. Argumento nomeado e espalhado dão erro, com duas dicas.

## Medição

HEAD `107e0b91f`, árvore com a alteração de outra autoria em `layout/decorations` (`git diff HEAD --stat`: 5 arquivos, nenhum de math ou avaliação). Cristalino release `2d3f32ea8e71fd8811ed562bd3a013508fa7254a296f337046f6e7abe7218613`, compilado do mesmo código Rust que `107e0b91f`, com a mesma alteração de outra autoria. Vanilla `lab/typst-original/target/release/typst`. Sondas de 13:15 a 13:33 de Brasília.

| Fonte | Vanilla | Cristalino |
|---|---|---|
| `#let args(..b) = b` e `$args(a, b)$` | conteúdo com `arguments([a], [b])` | `args() em modo math deve devolver content, recebeu arguments` |
| `#let f(..a) = a` e `$f(a; b)$` (pela suíte: `args(a;b)`) | `arguments(([a],), ([b],))` | linhas com `none` |
| `$phi(x, alpha: y)$` | `named-argument syntax can only be used with functions`, com duas dicas | compila |
| `$phi(x, ..alpha)$` | `spread-argument syntax can only be used with functions`, com duas dicas | compila |
| `$epsilon.alt(x)$` | `sequence([ϵ], lr(body: sequence([(], [x], [)])))` | `chamada em modo math espera função, recebeu symbol` |
| `$sin(1)$` | igual a `$sin(#1)$` | `("1")` em vez de `([1])` |
| `$vec(#1)$` | `expected content, found integer` | compila |
| `#let int = int` e `$int(int())$` | `missing argument: value` | compila |

**Na suíte oficial** (`pdf-get.json`, SHA-256 com prefixo `202af0a858508d10`, a medição de fechamento do pacote de regras de leitura, com o mesmo binário):

- **7 testes** param porque o resultado da chamada não é conteúdo:
  - `math-call-basic`, `math-call-empty-args`, `math-call-named-basic`
  - `math-call-named-spread-override`, `math-call-2d-semicolon-embedded-code`, `math-call-2d-named`
  - `math-field-call-mut-access-module-push`
- **5 testes** dependem dos argumentos bidimensionais: `math-call-2d-basic`, `math-call-2d-spread-pos`, `math-call-2d-spread-named`, `math-call-non-func-2d` e `math-call-non-func-spacing`.
- **6 testes** chamam algo que não é função:
  - `math-call-non-func-named`, `math-call-non-func-spread`
  - `math-lr-sym-call`, `math-lr-sym-call-size`
  - `mozilla-mathml-test-30`, `math-field-call-accent-non-func`
- **3 testes** dependem da conversão para conteúdo: `math-call-value-error`, `math-call-value-non-func` e `math-call-error-inside-func`.

Com uma correção provisória só da parte A, os 6 primeiros testes passaram a sair como o vanilla em `math/call.typ`. A correção foi desfeita em seguida. Os testes que dependem do `repr` de `sequence` (`math-call-escape`, `math-call-spread-empty`) e de `array.chunks` (`math-call-spread-basic`) têm outra causa.

## Causa

- **Resultado:** os três caminhos de chamada com alvo função recusam um resultado que não seja conteúdo (`01_core/src/compiler/eval/math/expression_call.rs:47-58` e `:203-212`; `01_core/src/compiler/eval/math/call_fallback.rs:64-75` e `:115-126`). A mostragem que a linguagem usa já existe em `value_to_display_content` (`01_core/src/compiler/eval/markup_stream.rs:705`), que `$#x$` usa (`01_core/src/compiler/eval/math/expression.rs:181-188`).
- **Argumentos:** `eval_p1293_math_args` (`01_core/src/compiler/eval/math/arguments.rs:118-176`) avalia positivos, nomeados e espalhados, mas não agrupa as linhas separadas por `;`. A forma bidimensional existe só para `mat` (`:182`).
- **Alvo que não é função:** com alvo símbolo ou valor, o caminho com campo dá `chamada em modo math espera função` (`01_core/src/compiler/eval/math/expression_call.rs:186-196`). O caminho sem campo junta os argumentos com `, ` próprio e não dá os erros de argumento nomeado e espalhado (`01_core/src/compiler/eval/math/call_fallback.rs:128-150`).
- **Conversão para conteúdo:** os construtores de math que exigem conteúdo aceitam outros valores sem erro. Um argumento `1` sem `#` vira texto e não conteúdo.

## Escopo proposto

| Parte | Mudança |
|---|---|
| A | **Resultado:** com alvo função, o valor devolvido é mostrado como o vanilla (`Value::display`), sem erro. |
| B | **Argumentos bidimensionais:** os argumentos de math agrupam as linhas separadas por `;` em arrays posicionais, como `MathArgs` do vanilla, com nomeados e espalhados fora das linhas. Vale para funções do usuário e nativas, mantendo o caminho de `mat`. |
| C | **Alvo que não é função:** com ou sem campo (`phi(x)`, `epsilon.alt(x)`, `ceil.l(x)`), mostra o alvo e os argumentos com a pontuação original dentro de `lr`, como o vanilla. Argumento nomeado e espalhado dão os erros do vanilla, com as duas dicas. |
| D | **Conversão para conteúdo:** os argumentos de alvos que não são função usam a mesma mostragem de `$#x$`. `vec`, `cases` e os demais construtores de math que pedem conteúdo dão `expected content, found …`, e os erros dentro dos argumentos aparecem. |

## Compatibilidade e contrato

- **A, B e C fazem compilar documentos que hoje falham.** C muda o desenho de chamadas de símbolo com argumentos, para o do vanilla.
- **C e D fazem falhar documentos que hoje compilam**, com as mensagens do vanilla: argumento nomeado ou espalhado num alvo que não é função, e valor que não é conteúdo em `vec` e afins.
- **C, D e a remoção das mensagens em português mudam o texto de diagnósticos,** que é contrato observável, para o texto da linguagem.
- **Nada mais muda:** não há flag, padrão, fase nem dependência nova.

## Fora

- O `repr` de `sequence` (`[a][;][b]` no lugar de `sequence([a], [;], [b])`) e `array.chunks`, que têm causas próprias.
- O construtor `symbol` com variantes que são símbolos.
- `mat`, que já tem caminho bidimensional próprio e testes em `mat.typ`.

## Aceitação

1. L0 primeiro, com selos e linhagem limpos: `math/expression_call`, `math/call_fallback`, `math/arguments` e os construtores tocados.
2. RED em L1 para cada linha da tabela de medição, com o mesmo resultado do vanilla em `repr` ou mensagem.
3. Os 21 testes listados saem com o resultado do vanilla, ou o relatório nomeia a outra causa em que param. Nenhum teste que hoje passa piora.
4. Suíte completa do projeto, lint e linhagem reversa, com build em RAM.

## Decisão pedida

Aprovar A–D. A alternativa é aprovar A–C, deixando D, que faz falhar documentos que hoje compilam, para um pacote próprio.

## Execução

**Aprovado em 1º/12/2026 (“Aprovo A–D”).** Árvore não commitada sobre `107e0b91f`, com a alteração de outra autoria em `layout/decorations` intacta. `git diff HEAD --stat` às 14:29: 23 arquivos, 900 inserções e 196 remoções, contando os 5 arquivos da outra autoria. Cristalino release `ffd881f6b8cd8fd7a56c68ca4eed35642c1578e289881ba7381c22baf4529c1b`, compilado às 14:29 desse estado. A suíte oficial rodou de 14:29 a 14:32.

### O que mudou

- **A:** com alvo função, o valor devolvido é mostrado como em `$#x$`. As mensagens em português de “deve devolver content” saíram dos três caminhos.
- **B:** os argumentos de math seguem `MathArgs`. A lista é lida plana através das linhas que o parser embrulha. Cada `;` fecha uma linha, e os nomeados e espalhados de dicionário ficam fora das linhas e vêm primeiro. Um `;` colado a uma expressão de código embutida fecha a expressão, e não uma linha. Uma chamada ou acesso a campo com raiz em identificador de código (`..#range(0, 4)`) é avaliado como código.
- **C:** um alvo que não é função, local, por campo ou símbolo de math, é mostrado e seguido dos argumentos com a pontuação original entre parênteses. Argumento nomeado e espalhado dão os erros do vanilla, com as duas dicas.
  - **Diferença de C em relação à proposta:** símbolos delimitadores (`ceil.l`, `bracket.l`, `paren.l` e os demais pares da linguagem) são chamáveis no vanilla (`get_lr_wrapper_func`). Agora são chamáveis também no cristalino, com `size` e as mensagens do vanilla. A proposta os tratava como alvos que não são função.
- **D:**
  - Um tipo local (`#let int = int`) é chamado como construtor com os argumentos de math.
  - `vec` converte cada filho para conteúdo e dá `expected content, found TYPE`.
  - `int()` e `float()` sem valor dão `missing argument: value`, no lugar das mensagens em português, com o span da chamada.
  - O `repr` de texto de math passou de `"1"` para `[1]`, como o vanilla.

### Medição

- **Suíte oficial** (`pdf-math.json`, SHA-256 com prefixo `208c39de83d792d6`):
  - **21 testes melhoraram e nenhum piorou** em relação a `pdf-get.json`.
  - Os testes iguais passaram de 992 para 1.004, e os erros com a mesma mensagem de 647 para 653.
  - Dos 21 testes listados, 17 melhoraram. Também melhoraram `math-mat-spread`, `issue-7437-math-accent-trailing-text`, `math-call-spread-basic` e `math-lr-sym-call-extra-arg`.
- **Suíte do projeto:** 11.027 testes passaram, sem falhas, e os doc tests também passaram (5). O módulo `math_calls_package` do CLI compara cada caso com a mensagem do vanilla.
- **Lint:** só aparece o V17 que já existia.
- **Linhagem reversa:** 1.034 consumidores, sem erros.

### Limites

- `math-call-named-basic`, `math-call-2d-basic`, `math-call-2d-semicolon-embedded-code`, `math-call-escape` e `math-call-spread-empty` param só no `repr` de `sequence`: o cristalino escreve `[a][b]`, e o vanilla, `sequence([a], [ ], [b])`. Os valores são os do vanilla.
- `math-field-call-mut-access-module-push` depende de um arquivo de apoio que o harness não copia. O vanilla também falha nele.
- O cristalino não tem dica com span próprio. A dica `` `phi` is not a function `` sai como `= hint:`, e não como rótulo no alvo, como no vanilla.
- No math da linguagem, um identificador de uma letra é sempre texto. O cristalino ainda lê o valor local, por exemplo em `..d`.
- `int(content)` ainda dá a mensagem própria `int() não suporta content`. Ela entra no grupo de mensagens de `foundations`.
