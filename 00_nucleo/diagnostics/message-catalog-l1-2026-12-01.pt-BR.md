# Catálogo de saídas de diagnóstico do L1 (fase 1 dos contratos de domínio)

**1º de dezembro de 2026 · fase 1 do [plano de contratos em todo o L1](domain-contracts-l1-plan-2026-12-01.pt-BR.md), pedida no chat (“Faça a fase 1”)**

A premissa central da proposta de ADR-0006 do Tekt é que o conjunto de saídas de um dono é fechado e vem da referência ou do domínio. Esta fase mede essa premissa em todos os donos do L1, para as saídas de erro e aviso. Nenhum código de produto mudou.

## Ferramenta

[`lab/tools/contracts/message_catalog.py`](../../lab/tools/contracts/message_catalog.py) (SHA-256 com prefixo `268704bd31333839`):

1. **Leitura das chamadas.** Para cada arquivo de `01_core/src`, sem os módulos e arquivos de teste, encontra as chamadas que constroem diagnósticos:
   - `SourceDiagnostic::error` e `warning`;
   - `with_hint`, `warn_note`, `warn_note2` e `warn_at`;
   - os auxiliares `err` e `fail`.

   Lê os argumentos de mensagem com parênteses balanceados e sintaxe de strings do Rust (escapes, continuação de linha, strings cruas), e entende `format!` e `eco_format!`.
2. **Normalização.** Os campos variáveis viram lacunas. Strings vazias, que o código usa como "sem dica", são descartadas.
3. **Catálogo.** Reúne todos os literais de texto das crates do vanilla fixado (`lab/typst-original/crates`, sem testes): 4.080 modelos.
4. **Classificação** de cada mensagem:

| Classe | Critério |
|---|---|
| `reference` | O texto existe no vanilla, exato ou como instância de um modelo com lacunas que tem pelo menos 10 letras fixas. |
| `cast` | Tem a forma `expected T, U, or V[, found W]`, com nomes de tipo da linguagem ou literais. No vanilla essa forma é gerada a partir dos metadados de conversão, não escrita como literal. |
| `invented` | Um literal ou modelo que não está em nenhuma das duas. |
| `dynamic` | Não é literal, ou é um modelo quase só de lacunas. Não dá para julgar. |

## Confiabilidade

A meta do plano era menos de 5% de falsos positivos na classe `invented`. Fiz três amostras sorteadas, cada uma rotulada à mão e conferida na fonte do vanilla:

| Amostra | Falsos positivos | Causa | Correção |
|---|---|---|---|
| 60 itens, semente 11 | 3 (5%) | Strings vazias usadas como "sem dica" | Descartar literais vazios |
| 60 itens, semente 29 | 2 (3,3%) | Uma lacuna do vanilla que pode ficar vazia (`to call the stored function, {}wrap…`) e uma mensagem montada com uma constante (`{}, found {}`) | Lacunas aceitam texto vazio; modelos quase só de lacunas vão para `dynamic` |
| 60 itens, semente 101 | **0** | — | — |

Na amostra final, os 60 textos `invented` conferidos não existem no vanilla. Com 60 itens, o limite superior de confiança de 95% fica em cerca de 5%.

Antes, duas correções de método tinham vindo da atribuição dos casamentos:
- **Modelos abertos demais:** `expected {}` sozinho aceitava 277 mensagens, e `{} and {}` ou `page {}` aceitavam quase qualquer texto. Agora, modelos com lacuna precisam de pelo menos 10 letras fixas.
- **Mensagens `expected …`:** só valem pelo texto exato ou pela regra de cast.

**Precisão de `reference`:** uma amostra de 40 deu 40 mensagens legítimas da linguagem.

## Resultado

HEAD `167d41e39`. A árvore só tem a alteração de outra autoria em `layout/decorations`, e a ferramenta é um arquivo novo. Rodada às 17:33. O JSON bruto está em `lab/results/construction/diagnostics/message-catalog-2026-12-01/messages.json` (SHA-256 com prefixo `4e4a03a0d061ba1a`).

| Medida | Valor |
|---|---|
| Mensagens de diagnóstico no L1 | 2.073 |
| Julgáveis (`reference` + `cast` + `invented`) | 1.901 |
| Da linguagem (`reference` + `cast`) | 1.044 (54,9%) |
| **Inventadas** | **857 (45,1%)** |
| … com cara de português | 605 |
| … em inglês | 252 |
| Não julgáveis (`dynamic`) | 172 |
| Donos que emitem diagnóstico | 250 |
| **Donos com pelo menos uma inventada** | **170** |
| Donos só com saídas da linguagem | 66 |
| Donos que concentram metade das inventadas | 32 |

| Área | Mensagens | reference | cast | invented | (português) | dynamic |
|---|---|---|---|---|---|---|
| `compiler/stdlib` | 1.416 | 471 | 176 | 680 | 557 | 89 |
| `compiler/eval` | 473 | 257 | 51 | 102 | 46 | 63 |
| `compiler/layout` | 101 | 50 | 0 | 43 | 1 | 8 |
| `compiler/realize` | 34 | 14 | 3 | 13 | 0 | 4 |
| `entities` | 27 | 8 | 2 | 9 | 1 | 8 |
| `compiler/introspect` | 11 | 0 | 1 | 10 | 0 | 0 |
| `lang`, `text_costs`, `parse` | 11 | 7 | 4 | 0 | 0 | 0 |

**Os 15 donos com mais mensagens inventadas:**

| Dono | Inventadas | Da linguagem |
|---|---|---|
| `compiler/stdlib/structural/table_grid.rs` | 24 | 14 |
| `compiler/stdlib/counter.rs` | 22 | 5 |
| `compiler/stdlib/structural/bibliography.rs` | 22 | 0 |
| `compiler/stdlib/state.rs` | 21 | 2 |
| `compiler/stdlib/shapes/curve.rs` | 19 | 2 |
| `compiler/stdlib/layout/stroke.rs` | 17 | 1 |
| `compiler/stdlib/structural/outline.rs` | 15 | 18 |
| `compiler/eval/font_dict.rs` | 14 | 0 |
| `compiler/layout/format_options.rs` | 14 | 0 |
| `compiler/stdlib/visualize.rs` | 14 | 0 |
| `compiler/stdlib/layout/casting.rs` | 14 | 2 |
| `compiler/stdlib/layout/block.rs` | 14 | 0 |
| `compiler/stdlib/calc/power.rs` | 14 | 3 |
| `compiler/stdlib/calc/round.rs` | 14 | 0 |
| `compiler/eval/call_dispatch/value_methods.rs` | 13 | 18 |

## O que a medição mostra

1. **A premissa da ADR-0006 vale como diagnóstico em todo o L1.** Quase metade das saídas de erro julgáveis (45%) não existe na linguagem, e isso está em 170 dos 250 donos que emitem diagnóstico. É o efeito de um conjunto de saídas deixado aberto, como a ADR descreve, e está espalhado, não concentrado em poucos donos.
2. **Português é a maior parte, mas não tudo.** As 252 inventadas em inglês têm dois tipos, nas amostras:
   - textos parecidos com os do vanilla, mas diferentes, como `cannot sum an empty array without a default value` e `counter.get() can only be used inside context`;
   - erros internos de invariante, como `invalid source-part route` e `page running allocation frame belongs to another arena`.

   O segundo tipo concentra-se em `layout`, `realize` e `introspect`. Um contrato precisaria declará-los como saídas internas, inalcançáveis por documentos válidos.
3. **As áreas de sintaxe já estão fechadas.** Léxico, parser e `lang` emitem só textos da linguagem. Isso combina com a origem desse código, portado do vanilla.
4. **A verificação mecânica é barata.** A ferramenta roda em cerca de 2 segundos para todo o L1. É o tipo de lastro que a ADR-0006 pode exigir para a cláusula `rejects`: todo texto emitido tem de estar no catálogo do contrato.

## Limites

- **`cast` confere só a forma.** A ferramenta não verifica se a lista de tipos é a mesma do vanilla naquela função. O piloto mostrou listas certas e erradas com a mesma forma, como `int() não suporta length` contra a lista completa do vanilla.
- **`dynamic` (172 mensagens)** não foi julgado: mensagens vindas de variáveis, de constantes ou montadas por partes.
- **Os spans e a ordem entre erros** não são medidos.
- **Avisos** contam junto com erros. O catálogo só cobre texto, não o momento em que a mensagem aparece.
- **Saídas que não são diagnóstico** (valores, `repr`, layout) ficam fora desta fase. Elas são o objeto da amostra estratificada da fase 2.

## Próximo passo

A fase 2 do plano escolhe donos por tipo. Esta medição sugere começar pelos que concentram inventadas e têm referência clara no vanilla: `counter.rs`, `state.rs` e `table_grid.rs` como nativas, e `layout/format_options.rs` como layout com invariantes internos. A escolha final fica para a decisão da fase 2.

## Origem das mensagens inventadas em inglês

Pedido no chat (“Rode o script de origem das mensagens”), para testar a hipótese de que parte das mensagens em inglês seria tradução ruim de mensagens escritas primeiro em português.

**Ferramenta:** [`lab/tools/contracts/message_origin.py`](../../lab/tools/contracts/message_origin.py) (SHA-256 com prefixo `1c4ee6ef0ce363db`). Para cada mensagem `invented` que não tem cara de português:
- acha o commit que a introduziu (`git log -S` com o trecho fixo mais longo do texto);
- procura, nesse commit inteiro, uma mensagem de diagnóstico em português que tenha sido removida;
- considera candidata a tradução a removida que compartilha pelo menos dois identificadores com a nova, contando em dobro nomes de função ou de campo.

O caminho atual do arquivo não serve para essa busca: 166 das mensagens estão em arquivos que mudaram de lugar desde a origem.

**Resultado** (HEAD `167d41e39`, 18:31; `lab/results/construction/diagnostics/message-catalog-2026-12-01/origin.json`, SHA-256 com prefixo `dbed36e23cdd7db6`):

| Origem | Mensagens |
|---|---|
| O commit não removeu nenhuma mensagem em português | 104 |
| O commit removeu mensagens em português, mas sem identificador em comum | 134 |
| O commit removeu uma mensagem em português com identificadores em comum | 13 |
| Sem commit encontrado | 1 |

**Os 13 candidatos, lidos um a um, não são traduções.** Falam da mesma função, mas de outro erro. Por exemplo:
- `counter.update requires exactly one update` contra a removida `counter.update() requer inteiro, recebeu {}`;
- `font dict missing field 'family'` contra `font dict key must be string or regex, recebeu {}`.

**Detector de português.** Na releitura, 26 das 252 mensagens contadas como inglês estão em português com palavras que o filtro não pegava: `demasiado`, `fora do alcance`, `valor inesperado`, `forma desconhecida`. A contagem corrigida fica em cerca de **631 em português e 226 em inglês**.

**Conclusão:** a hipótese de tradução ruim não se sustenta nos dados. As mensagens inventadas em inglês foram escritas direto em inglês pelo executor, junto com o código novo. Quase metade veio de quatro commits grandes (`f4d0e5c7a`, `212aed044`, `9c1f722e5` e `3c6b0ce7b`). Não são versões de mensagens portuguesas anteriores. O que explica as duas línguas é a ausência de um catálogo fechado, e não uma tradução malfeita.
