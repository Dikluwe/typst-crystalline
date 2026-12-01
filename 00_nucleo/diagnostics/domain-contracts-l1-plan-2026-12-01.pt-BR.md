# Plano: contratos de domínio em todo o L1

**1º de dezembro de 2026 · fase 1 aprovada (“Faça a fase 1”) e concluída: [catálogo de saídas do L1](message-catalog-l1-2026-12-01.pt-BR.md); fases 2 e 3 aguardam decisão**

Pedido no chat em 1º/12/2026 (“Vamos testar em todo o L1 antes de incluir na arquitetura tekt”). Continua o [piloto em `int`, `float` e `range`](domain-contracts-pilot-2026-12-01.pt-BR.md) (commit `167d41e39`) da proposta de ADR-0006 do Tekt, que segue `PROPOSED` em `/repos/Antigravity/Tekt/00_nucleo/adr/0006-domain-contracts-in-l0.md`.

## Tamanho do L1

HEAD `167d41e39`. Contagem às 17:09 em `01_core/src`, sem arquivos e módulos de teste:

| Área | Arquivos | Funções públicas | Nativas da linguagem | Linhas |
|---|---|---|---|---|
| `entities` | 226 | 1.109 | 5 | 39.919 |
| `compiler/stdlib` | 195 | 648 | 237 | 36.035 |
| `compiler/layout` | 137 | 465 | 0 | 41.282 |
| `compiler/eval` | 103 | 315 | 6 | 35.974 |
| demais (`realize`, `parse`, `math`, `lexer`, `introspect`, `lang` …) | 96 | 358 | 0 | 23.898 |
| **Total** | **757** | **2.895** | **248** | **177.108** |

## Por que não contratos completos em tudo

O piloto escreveu 310 linhas de TOML e mediu 122 sondas para 3 funções nativas pequenas. Isso é mais que o código delas, que tem cerca de 250 linhas. Mantido o ritmo:

- as 248 nativas pediriam cerca de 25 mil linhas de contrato;
- as 2.895 funções públicas do L1 pediriam algumas centenas de milhares, mais que o próprio L1.

Isso não seria um teste da ideia, e sim um projeto inteiro. E o piloto já indicou que a forma completa só compensa em donos com muitas saídas de referência.

“Testar em todo o L1” precisa então de dois instrumentos:

1. **Uma medição mecânica que cubra todos os donos**, da premissa central da ADR-0006: o conjunto de saídas é fechado e vem da referência ou do domínio.
2. **Contratos completos numa amostra estratificada por tipo de dono**, para testar se o vocabulário e o método servem fora das conversões.

## Medição preliminar: a premissa em todo o L1

**Protótipo** (`msgcat.py`, SHA-256 com prefixo `062fe1ceaf612b9e`, no scratchpad da sessão):
- extrai os literais de texto passados aos construtores de diagnóstico de cada arquivo L1: `SourceDiagnostic::error`, `warning`, `with_hint`, `err`, `fail`;
- compara cada um, com os campos variáveis normalizados, ao catálogo de textos das crates do vanilla fixado (4.155 modelos);
- roda em cerca de 1 segundo para todo o L1.

**Resultado** (`msgcat.json`, prefixo `6b72b73433fa5244`):

| Medida | Valor |
|---|---|
| Literais de diagnóstico no L1 | 1.879 |
| Presentes no catálogo do vanilla | 1.070 (57%) |
| Ausentes | 809 |
| … com cara de português | 561 |
| Donos que emitem diagnóstico | 227 |
| … com pelo menos um texto ausente do vanilla | 159 |

| Área | Literais | No vanilla |
|---|---|---|
| `compiler/stdlib` | 1.315 | 50% |
| `compiler/eval` | 421 | 75% |
| `compiler/layout` | 55 | 60% |
| `compiler/realize` | 32 | 62% |
| `entities` | 20 | 60% |
| `compiler/introspect` | 10 | 20% |
| `lexer`, `lang`, `parse` | 24 | 96% |

**Confiabilidade.** Numa amostra de 30 dos 248 ausentes que não parecem português, cerca de um terço são falsos positivos:
- textos do vanilla quebrados em várias linhas no código;
- literais que nem são mensagens, mas nomes de argumento, como `kind` e `position`.

Há também invenções reais que o filtro de português não pegou, por exemplo `quote() exige body como argumento posicional`. Os números acima são indicação, não evidência para fechar nada.

**O que isso já sugere:** cerca de 40% das saídas de erro do L1 não existem na linguagem. A causa é a que a ADR-0006 descreve, um conjunto de saídas deixado aberto, e ela está espalhada por 159 donos, não concentrada em poucos.

## Plano proposto

| Fase | Trabalho | Muda código? |
|---|---|---|
| **1. Catálogo de saídas de todo o L1** | Transformar o protótipo numa ferramenta em `lab/tools/`. Ela lê os literais por chamada (não por linha), junta textos quebrados, descarta nomes de argumento e compara ao catálogo do vanilla. A confiabilidade é medida numa amostra rotulada à mão, com meta de menos de 5% de falsos positivos. O resultado é um relatório por dono: saídas de referência, saídas inventadas e saídas sem equivalente. | Não |
| **2. Contratos completos numa amostra estratificada** | Um ou dois donos por tipo, com as mesmas métricas do piloto (lacunas, saídas inventadas, contexto lido, custo). Os tipos estão listados abaixo. | Só onde houver divergência, em pacotes com aprovação própria (ADR-0127) |
| **3. Consolidação** | Ajustar a ADR-0006 com o que as fases 1 e 2 mostrarem: vocabulário, regra de medição, onde vale a forma completa e onde basta a prosa marcada. Depois disso, a decisão de levá-la ao Tekt. | Não |

**Tipos de dono para a fase 2:**

| Tipo | Exemplo candidato | O que testa |
|---|---|---|
| Nativa de referência com muitas mensagens | `stdlib/foundations/str.rs` ou `stdlib/calc` | se o resultado do piloto se repete fora das conversões |
| Entidade com invariante | um tipo de `entities` com construtor validador, como `rel` ou `layout_types` | `invariant` e a garantia por construção (“parse, don't validate”) |
| Avaliação | um dono de `compiler/eval` | contratos sobre `Value` dinâmico e efeitos (`modifies`) sobre estilos e escopos |
| Sintaxe | o léxico de literais numéricos (`compiler/lexer`) | fonte `reference` em erros de sintaxe; é a causa do que restou em `foundations/int.typ` |
| Layout | um dono de quebra de linha ou de bloco em `compiler/layout` | cláusulas `domain` tipográficas, como "nenhuma linha passa da largura salvo um item inquebrável", com testes de propriedade sobre frames |
| Realização ou introspecção | um dono de `compiler/introspect` | efeitos e ordem, onde o protótipo deu só 20% de textos do vanilla |

**Estimativa:** a fase 1 é de uma sessão. A fase 2 leva cerca de uma sessão por tipo, conforme o tamanho do dono escolhido. A fase 3 é documental.

## Decisão pedida

Aprovar as fases 1–3, com a fase 2 abrindo um pacote por tipo e cada mudança de código passando pela sua própria aprovação. A alternativa é aprovar só a fase 1 e decidir a amostra da fase 2 depois de ver o catálogo completo.
