# Piloto: contratos de domínio no L0 (proposta ADR-0006 do Tekt)

**1º de dezembro de 2026 · fases 1 e 2 concluídas; fase 2 aprovada pelo dono em 1º/12/2026 (“Aprovo A–C”) sob a [ADR-0127](../adr/adr-0127-l0-gate-stop-vs-continuous-flow.md) §1 (diagnósticos observáveis)**

Pedido no chat em 1º/12/2026 (“Vamos testar isso no typst tekt antes de entrar para o tekt”). A proposta em teste é a ADR-0006 do repositório do Tekt (`/repos/Antigravity/Tekt/00_nucleo/adr/0006-domain-contracts-in-l0.md`, status `PROPOSED`). Ela propõe uma seção `## Contracts` no L0 dono, com cláusulas `requires`, `ensures`, `rejects`, `modifies` e `free`. Cada cláusula declara a fonte:

- **`reference`:** convenção medida no vanilla fixado. O executor reproduz exatamente.
- **`domain`:** invariante matemático ou tipográfico. O executor pode raciocinar a partir dela.

O objetivo é reduzir o que o executor (o LLM) inventa ao escrever o código.

## Escolha do dono

[cast.rs](../../01_core/src/compiler/stdlib/foundations/cast.rs), com as operações `int`, `float` e `range`. É o dono que a ADR-0006 indica como piloto:

- tem muitas mensagens próprias em português, divergentes do vanilla;
- as operações são pequenas e de domínio claro;
- `bytes`, `datetime` e `symbol`, do mesmo arquivo, ficam para depois.

## Fase 1: medição e contratos

**Medição.** HEAD `0eeecfa6e`, árvore com a alteração de outra autoria em `layout/decorations` (5 arquivos, nenhum de `foundations`). Cristalino release `ffd881f6b8cd8fd7…`, compilado do mesmo código Rust que `0eeecfa6e`. Vanilla fixado em `lab/parity/vanilla.json` (commit `a6dcd829`). Foram 83 sondas `#panic(repr(EXPR))`, nos dois binários, em 1º/12/2026 (`castcases.txt` e `cast-probe.json`, SHA-256 com prefixos `71973f47db0d2ba6` e `c08e941742f49721`, no scratchpad da sessão).

| Resultado | Sondas |
|---|---|
| Iguais | 49 |
| Mensagem de erro diferente | 29 |
| O vanilla aceita e o cristalino recusa | 5 |

**Os 5 valores que o cristalino recusa:**

| Entrada | Vanilla | Cristalino |
|---|---|---|
| `float(true)`, `float(false)` | `1.0`, `0.0` | `float() não suporta bool` |
| `float("−1.5")` (sinal U+2212) | `-1.5` | `float() não consegue parsear "−1.5"` |
| `float(decimal("1.5"))` | `1.5` | `float() não suporta decimal` |
| `float(50%)` | `0.5` | `float() não suporta ratio` |

**As 29 mensagens** são todas próprias, em português. Exemplos:

- `int() não consegue parsear "abc"`, onde o vanilla diz `string contains invalid digits`;
- `int() base deve estar entre 2 e 36, recebeu 1`, onde o vanilla diz `base must be between 2 and 36`;
- `int() não suporta length`, onde o vanilla diz `expected integer, boolean, float, decimal, or string, found length`;
- no overflow, o vanilla dá `integer value is too large`, com as dicas `value does not fit into a signed 64-bit integer` e `try using a floating point number`.

Uma das 29 é de outro dono: `int(decimal("1e30"))` falha antes, em `decimal()`, com `decimal(): string inválida: '1e30'`.

**Contratos escritos.** Estão na seção `## Contracts` de [cast.md](../prompts/core/compiler/stdlib/foundations/cast.md). O selo foi refeito e o lint e a linhagem estão limpos.

| Operação | Cláusulas | `reference` | `domain` |
|---|---|---|---|
| `int` | 22 | 19 | 3 |
| `float` | 14 | 10 | 4 |
| `range` | 8 | 6 | 2 |

Cada operação também declara `modifies = []` e uma lista `free`. Ficaram fora da formalização os spans dos diagnósticos e a ordem entre verificações independentes.

## O que a fase 1 já mostra

1. **A medição para escrever o contrato encontrou 34 divergências em 83 entradas.** Nenhuma estava registrada no L0, que dizia só *“int accepts Int, Bool, Float, Decimal and String”* e *“Preserve … diagnostic ordering”*. A prosa anterior estava certa no que dizia, mas deixava aberto o texto dos erros, que é onde estavam 29 das 34 diferenças.
2. **Uma cláusula de domínio liga dois donos.** O invariante `∀ x: float. finite(x) ⇒ float(str(x)) == x` vale hoje no cristalino só por acaso: o `str(-1.5)` do cristalino dá `"-1.5"`, com hífen ASCII, e o `float()` dele lê esse texto. O vanilla dá `"−1.5"`, com o sinal U+2212, e o seu `float()` lê esse sinal. Quando o dono de `str` seguir o vanilla, o `float()` atual quebrará a ida e volta. A cláusula de domínio marca essa dependência entre os dois donos. A cláusula `reference` `string`, que lê U+2212 como `-`, fecha o defeito antes de ele aparecer. A primeira versão deste registro dizia que a cláusula já falhava no cristalino. A sonda de `str(-1.5)` refutou isso, e o texto foi corrigido.
3. **Algumas convenções do vanilla não têm razão de domínio.** Duas se destacam:
   - `int(float.nan)` dá `0`, uma conversão que satura. Ficou registrada como `reference`.
   - `float(50%)` dá `0.5`.

   Pela regra de conflito da ADR-0006, a referência vence, porque nenhuma cláusula de domínio diz o contrário. Se o dono quiser tratar NaN como erro, o lugar certo é uma cláusula `domain` explícita, com a divergência registrada.
4. **Custo:** escrever as 44 cláusulas exigiu medir primeiro (83 sondas) e escrever cerca de 330 linhas de TOML. Parte do vocabulário ficou semiformal, como em `range`/`progression` e `int`/`string-grammar`. Isso precisa de refinamento antes de a gramática de predicados ser fechada.

## Fase 2 proposta: implementar a partir dos contratos

| Parte | Mudança |
|---|---|
| A | **Testes derivados dos contratos:** um caso por cláusula `reference`, com a mensagem e as dicas exatas, e testes de propriedade para as cláusulas `domain` (as duas idas e voltas, e o valor inteiro por base). Devem falhar antes (RED). |
| B | **`int` e `float` cumprem os contratos:** as mensagens do vanilla, com as dicas de overflow, e as 5 entradas que hoje são recusadas. `range` muda só a mensagem do argumento nomeado desconhecido. |
| C | **Métricas do piloto:** tempo e contexto lidos na implementação, cláusulas que ficaram sem lastro, e defeitos que os contratos evitaram em comparação com a implementação anterior. O registro fica neste diagnóstico, para a decisão sobre a ADR-0006 no Tekt. |

**Compatibilidade.** B muda o texto de diagnósticos, que é contrato observável, para o texto da linguagem, e faz compilar documentos que hoje falham (`float(true)` e similares). Não há flag, padrão, fase nem dependência nova.

**Fora:** `bytes`, `datetime`, `symbol` e a mensagem de `decimal()`, que é de outro dono.

## Decisão pedida

Aprovar A–C da fase 2.

## Fase 2: execução e métricas

**Aprovada em 1º/12/2026 (“Aprovo A–C”).** Árvore não commitada sobre `0eeecfa6e`, com a alteração de outra autoria intacta (`git diff HEAD --stat` às 16:46: 11 arquivos, 1.252 inserções e 178 remoções, contando os 5 arquivos da outra autoria). Cristalino release `866f0b754c5d3531…`, compilado às 16:46 desse estado. As sondas finais (`castcases.txt` e `cast-after.json`, SHA-256 com prefixos `3ef9fc09d03feb3f` e `19a4f7cb9f49611e`) e a suíte oficial (`pdf-contracts.json`, prefixo `c576a507d66062ff`) estão no scratchpad da sessão anterior.

### O que foi feito

- **A, testes derivados dos contratos:**
  - **Referência:** o módulo `domain_contracts_pilot` do CLI tem um caso por sonda `reference` (121 casos), com mensagem e dicas exatas do vanilla.
  - **Domínio:** o módulo `contract_domain_properties` de `cast.rs` tem 5 testes de propriedade, com gerador determinístico, que cobrem as 9 cláusulas `domain`.
  - **RED:** antes da mudança, falhavam 39 casos de referência e 2 propriedades de domínio, `float` com U+2212 e `float(decimal)`.
- **B, código:** `int`, `float` e `range` foram reescritos a partir dos contratos. As mensagens e o domínio seguem as cláusulas, e as rejeições seguem `rejects_order`.
- **Resultado:**
  - Sondas: 121 de 122 iguais ao vanilla. A única diferença é `int(decimal("1e30"))`, que para em `decimal()`, de outro dono, fora do piloto e excluída do teste.
  - Suíte do projeto: 11.033 testes passaram, sem falhas, e os doc tests também (5). Lint e linhagem estão limpos.
  - Suíte oficial, em relação a `pdf-math.json`: **12 testes melhoraram e nenhum piorou**. Os iguais passaram de 1.004 para 1.005, e os erros com a mesma mensagem de 653 para 664.
  - O que resta em `foundations/int.typ` e `float.typ` é de outros donos: literais numéricos no lexer e no parser, e a aritmética de `ratio`.
- Um teste do projeto (`collections/validation.rs`) esperava a mensagem antiga, em português, e foi atualizado para a do contrato.

### Métricas do piloto

**Contexto lido para implementar:**
- o contrato (310 linhas de TOML);
- as funções de `cast.rs` (cerca de 240 linhas) e o arnês de teste do arquivo (cerca de 100);
- `expect_no_named` em `stdlib/mod.rs` e a API pública de `Decimal` (cerca de 50 linhas).

Não foi preciso ler nenhum chamador nem nenhum outro corpo para saber o que entra e o que sai. A fonte do vanilla só foi lida uma vez, depois da regressão descrita abaixo, e foram 20 linhas.

**Tempo:** a fase 2 levou de 16:20 a 16:49 de Brasília, incluindo a geração dos testes e duas correções do contrato. A rodada final da suíte oficial foi interrompida por queda de sessão e repetida.

**Lacunas do contrato, que é o achado principal:**

| Lacuna | Como apareceu | Efeito |
|---|---|---|
| `range` aceita `inclusive:` | Ao ler o código existente | O contrato dizia que só `step` era aceito; foi corrigido antes de implementar. |
| `the argument X is positional`, com dica | Em sondas feitas durante a revisão | Faltava em `int`, `float` e `range`; foi acrescentado ao contrato. |
| **Ordem entre verificações**, deixada sem formalizar | Em 23 sondas de ordem | **12 escolhas de ordem minhas estavam erradas.** Por exemplo, `int(5pt, base: 1)` e `int(foo: 1)`. Foi preciso criar a chave `rejects_order`, que o vocabulário da ADR-0006 não tinha. |
| O limite de `float` → `int` é (−2⁶³, 2⁶³), e não [i64.min, i64.max] | Na suíte oficial: `int-constructor-float-too-large-min` piorou | O contrato estava errado na borda. O código antigo, escrito a partir da fonte do vanilla, estava certo. Contrato e código foram corrigidos, com 8 sondas de borda. |

**Saídas inventadas na implementação:** só uma. A mensagem `expected integer, found {type}` para `base` de tipo errado não estava no contrato; a sonda posterior mostrou que ela coincide com o vanilla, e a cláusula `base-type` foi acrescentada.

**Lastro:** todas as 52 cláusulas têm lastro. As 43 de referência têm casos diferenciais, e as 9 de domínio têm testes de propriedade.

**Custo:** o contrato final tem 310 linhas de TOML para três funções pequenas. É mais que o código delas, que tem cerca de 250 linhas depois da reescrita.

### Conclusões para a ADR-0006

1. **A premissa se confirma, e foi justamente onde o contrato falhou.** As cláusulas formalizadas foram implementadas sem nenhuma divergência. As 12 divergências de ordem e o erro de borda ficaram nas partes que o contrato não formalizou ou formalizou errado. O executor erra onde o contrato deixa espaço.
2. **Cláusulas `reference` não podem vir só de sondas.** As sondas perderam um parâmetro (`inclusive`) e uma borda (−2⁶³), e a fonte da referência daria os dois. A ADR deve exigir que a lista de parâmetros e as bordas venham da fonte da referência, com as sondas para confirmar.
3. **A ordem das rejeições é parte da saída observável.** O vocabulário precisa de `rejects_order`, ou de uma forma equivalente.
4. **O teste diferencial gerado do contrato pegou tudo**, inclusive a regressão de borda, mas só porque a suíte oficial cobria aquela borda. Uma sonda de borda por limite numérico deve fazer parte do padrão mínimo de medição.
5. **O custo é alto para funções pequenas.** Vale começar pelos donos com muitas saídas de referência (mensagens, conversões) e deixar o resto em prosa marcada `unformalized`.
