# Migração das mensagens para o catálogo do L2 (ADR-0133): balanço

**2 de dezembro de 2026.** A migração foi pedida no chat: "Aceito"; "Commite, e continue com as correções não quero ficar com legado de reescrita na reescrita". Este balanço fecha a [ADR-0133](../adr/adr-0133-diagnostic-messages-in-l2-catalog.md), que parte do [catálogo de 1º de dezembro](message-catalog-l1-2026-12-01.pt-BR.md).

## Estado final

HEAD `233039763`. A árvore só tem as alterações de outra autoria em `layout/decorations` e `language_and_export_contract`, que não entraram em nenhum commit desta migração.

| Medida | Antes (`a67e6b6d3`) | Depois |
|---|---|---|
| Mensagens de diagnóstico do L1 escritas como texto (literal ou modelo) | 1.901 julgáveis, 857 inventadas | 0 |
| Mensagens em português no L1 | cerca de 631 | 0 |
| Chaves no catálogo (`en.json` = `pt-BR.json`) | — | 889 |
| Chaves só do cristalino, documentadas como `Crystalline-only:` | — | 298 |
| Usos de `External` em produção | — | 48 (payload do usuário 3, plugin 5, biblioteca 32, E/S do sistema 8) |
| Canal de texto de `SourceDiagnostic` (`message: String`) | presente | removido |

**A forma final:**
- `SourceDiagnostic { message: Message, hints: Vec<Message> }`;
- `FileError`, os erros de pacote, de plugin e de SVG, e os erros da CLI também usam chaves;
- `Display` de `Message` só existe em testes, para que o nome de uma chave não vaze para a saída.

**A trava** `lab/tools/ci/check_message_keys.py` roda no CI e rejeita texto literal ou modelo passado como mensagem:
- em diagnósticos do L1, do L3 e do L4;
- em `FileError::Other`;
- em `exit_argument_error`;
- em linhas `error:`/`warning:` da CLI;
- em `#[error(...)]`.

## Lotes

Todos os commits são locais, com validação no estado commitado: o índice foi exportado para a RAM e passou por testes, lint, linhagem e trava.

| Commit | Lote |
|---|---|
| `ec2fe052b` | Infraestrutura: `MessageKey`, `Message`, catálogo e renderização no L2 |
| `e6de22696` | foundations, calc, construtores, counter |
| `6f1607fa7` | collections, loading, color, gradients |
| `e3eb16735` | stdlib/structural; §2a da ADR (melhorias como dicas extras) |
| `3ca27bd9f` | stdlib raiz e text |
| `b344961b4` | stdlib shapes, html, layout |
| `e46fbfc85` | eval bindings, call_dispatch, math |
| `986219403` | restante do eval (regras, operadores, imports, pdf, bibliografia) |
| `6eeeeb74b` | layout, realize, introspect, entities |
| `55315eea5` | correção: `bleed: auto` mostrava `relative length|dictionary` |
| `baa0bdc11` | lexer e parser; lista de chaves válidas traduzível; trava no CI |
| `fc6f3ff51` | remoção do canal antigo; erros de sintaxe dentro de `eval()` |
| `874275c01` | diagnósticos do L3 e do L4 |
| `f6eeb99ed` | arquivos, pacotes, plugins e CLI; `thiserror` sai do L1 |
| `233039763` | auditoria do `External`: o texto próprio do compilador vira chave |

**Último resultado dos testes:** 11.041 passaram e 0 falharam. O lint saiu com 0, com o aviso V17 que já existia, e a linhagem tem 1.034 consumidores e 0 erros.

## Suíte upstream (paridade observável)

A ferramenta é `up2.py`. Ela roda as 3.829 seções da suíte do vanilla, com o binário de produto compilado do estado commitado.

| Rodada | Classificação visual e de erro | Mesma mensagem de erro do vanilla |
|---|---|---|
| Antes da migração (`pdf-contracts.json`) | igual à base | 664 |
| Lote 1 (`pdf-b1.json`) | idêntica | 699 |
| Lote 8 (`pdf-b8.json`) | idêntica | 1.012 |
| Lote E (`pdf-fe.json`) | idêntica | 1.019 |

Em nenhuma rodada uma seção mudou de classe. As duas regressões de texto que a suíte pegou foram corrigidas antes do commit:
- a barra em `bleed: auto`;
- nomes de chave dentro de `eval()`.

## Diferenças que continuam (comportamento, não texto)

- **`#0x1z`:** o vanilla diz `integer contains digits that are not valid for a hexadecimal number` e acrescenta uma dica. O cristalino diz `invalid hexadecimal number`.
- **Várias chaves inválidas num stroke:** o vanilla junta as chaves no plural (`unexpected keys "foo" and "bar"`). O cristalino cita só a primeira.
- **Erros do lexer perdidos:** o parser descarta alguns erros do lexer, como sufixo inválido em número, `&&`, `||` e `!`, e mostra só `expected expression`.
- **`$limits(a, inline: 1)$`:** o vanilla diz `found content`, e o cristalino diz `found integer`.
- **Recursos ligados num SVG:** o vanilla usa o invólucro `failed to load linked image {href} in SVG (...)`. O cristalino usa `failed to decode image (...)`.
- **Caminhos que escapam da raiz:** faltam as dicas do vanilla, como a do sandbox e a do `--root`.
- **`#sym.join`:** dá aviso de obsolescência, e o vanilla dá erro (política P1496).
- **`eval("**")`:** dá erro, e o vanilla dá aviso.

## Decisões pendentes do dono

1. **Modo de idioma na CLI.** A ADR-0133 §3 o autoriza em princípio. A forma da opção e da variável de ambiente precisa passar pela ADR-0127.
2. **Candidatas a melhoria (ADR-0133 §2a).** As mensagens antigas traziam alguma informação que o vanilla não dá. Nenhuma foi acrescentada:
   - quantos argumentos foram recebidos (`recebeu N`) em `context()`, `plugin()`, `state()` e nas funções de math;
   - o valor inválido repetido em `font weight`/`style` e `image(fit:)`;
   - o nome da função ou do método chamado, em erros de stroke (`math.mat(augment.stroke)`), de selector e de métodos estáticos;
   - o valor recebido em erros de espessura de traço;
   - o motivo de `place(scope: "parent")` exigir `float`;
   - a causa da recursão de show rule (cíclica ou não convergente) e as regras do ciclo;
   - a chave da entrada nos erros de bibliografia;
   - o contexto nos erros de `counter.update`.
3. **`External` construído com texto próprio.** A trava não pega um `External` novo montado com uma variável que guarda texto próprio do compilador. Hoje só a revisão e a ADR protegem esse caso.
