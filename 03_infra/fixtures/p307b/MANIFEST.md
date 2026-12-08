# P307b — corpus canónico de snapshot binário

**Data**: 2026-05-19 (gerado em P307a.2; expandido para 9 fixtures após feedback humano sobre cobertura)
**L0 ancora**: `00_nucleo/prompts/infra/pdf_snapshot_tests.md`
**Propósito**: invariante observable bit-exact para validar P307b.1
(extracção de submódulos) — ver ADR-0100 §"Critérios de validação"
e ADR-0098 §"Evolução pós-P307".

Este ficheiro é **operacional** (tabela de bytes/md5 actualizada
quando fixtures são regenerados). A documentação de propósito,
critério de escolha e protocolo de regeneração vive no L0
`00_nucleo/prompts/infra/pdf_snapshot_tests.md`.

---

## Inventário operacional

| Source | Output (bytes) | md5 (8 prefix) | Cluster exercitado |
|---|---:|---|---|
| `01-markup-plain.typ` | 2283 | `5ed3522e` | API + Helvetica + escape_pdf_string |
| `02-markup-heading.typ` | 2762 | `2bfaac81` | Helvetica + emit_text |
| `03-text-styling.typ` | 2475 | `c4e7092e` | Bold/italic via Styled → /F2/F3 |
| `04-shapes.typ` | 2326 | `62f7c824` | Shape kinds (rect, circle) + paint solid |
| `05-gradient-linear.typ` | 14129 | `28eb4d9c` | Linear fill Pattern (P1483) |
| `06-gradient-conic.typ` | 13477 | `cb26a495` | Conic fill Pattern + Coons (geometria 2026-10-14) |
| `07-multi-feature.typ` | 15126 | `4dd86255` | Integração (heading + gradient + multi-página) |
| `08-image-jpeg.typ` | 3541 | `b605897f` | JPEG XObject + dedup + zlib |
| `09-cidfont.typ` | 6788 | `17b6f14a` | CIDFont + Type0 + Identity-H + ToUnicode CMap (subset da fonte versionada) |

**Total**: 62.907 bytes de referência distribuídos por 9 fixtures.

## Cobertura por cluster

| Cluster (per diagnóstico §2) | LOC produção | Fixture | Cobertura |
|---|---:|---|---|
| PageContext + emit (P281) | 668 | 01, 02, 03 | ✓ directa |
| Builder | 630 | todos | ✓ directa |
| Conic Coons (P272) | 445 | 06 | ✓ directa |
| Gradient Linear (P263) | 390 | 05, 07 | ✓ directa |
| Imagens | 311 | **08** | ✓ directa |
| CIDFont helpers | 118 | **09** | ✓ directa |
| Gradient CMYK (P270.2) | 83 | (indirecto via Builder) | ⚠ parcial |
| Gradient relative (P273) | 53 | (indirecto via Builder) | ⚠ parcial |
| Adaptive N (P274) | 64 | (indirecto via Builder) | ⚠ parcial |

**Cobertura directa**: 6/9 clusters (2.562/2.826 LOC = 90,7%).
**Cobertura indirecta**: 3/9 clusters restantes (264 LOC) via testes
inline pré-existentes em `export.rs::tests` que migram para
`export/tests.rs` em P307b.1.

## Determinismo

Cada fixture validado 2× em invocações consecutivas; bytes
idênticos confirmados via `md5sum`. Comando original:

```bash
for f in 01-markup-plain 02-markup-heading 03-text-styling \
         04-shapes 05-gradient-linear 06-gradient-conic \
         07-multi-feature 08-image-jpeg; do
  ./lab/target/product/debug/typst sources/${f}.typ /tmp/r1.pdf
  ./lab/target/product/debug/typst sources/${f}.typ /tmp/r2.pdf
  diff -q /tmp/r1.pdf /tmp/r2.pdf
done
# Fixture 09 requer --font-path
./lab/target/product/debug/typst --font-path 03_infra/fixtures/fonts \
  sources/09-cidfont.typ /tmp/r.pdf
```

**Conclusão P307a.2**: snapshot binário é fiável como invariante
observable em condições controladas. P307b.1 pode usar `assert_eq!`
directo via `include_bytes!`.

## Notas operacionais

### P1483 (gradientes de preenchimento)

Referências 05/06/07 regeneradas pelo teste consumidor com
`UPDATE_P307B_SNAPSHOTS=1`, `StreamMode::Compact`,
`PdfTags::Disabled` e epoch fixo. Antes, fill de gradiente
caía em cor sólida; agora os PDFs contêm Pattern/Shading.
Duas gerações consecutivas produziram SHA-256 idênticos;
`qpdf --check` passou nas três. As seis referências restantes
não mudaram. Os bytes/md5 dessas seis linhas no MANIFEST
já estavam desatualizados antes de P1483; foram corrigidos
por leitura dos arquivos intactos (diferença agregada de 491
bytes em relação ao total anterior), sem regeneração.
Isto é baseline cristalino, não equivalência
binária com o vanilla.

### Fixture 08 (JPEG)

Inclui `sources/tiny.jpg` (634 bytes) — JPEG 1×1 regenerado em **P833**
(o original de P307a.2, 558 bytes, tinha DQT em falta para Cb: o vanilla
rejeita-o com `failed to decode image (...)`, e a validação de P833/#18
passou a fazer o mesmo — o fixture nunca foi compilável pelo vanilla).
Referência regenerada pelo protocolo do L0 (`CRYSTALLINE_PDF_FIXED_EPOCH=0`,
2 invocações byte-idênticas verificadas).

### Fixture 09 (CIDFont)

Requer a fonte externa versionada descoberta via `--font-path
03_infra/fixtures/fonts`. O fixture `.typ` declara
`#set text(font: "Noto Sans")`. A entrada é `NotoSans-Regular.ttf`
(556.216 bytes, SHA-256
`2ec33f84606cbaa0a1a944488e14f97faf2f6a25ecdd8354f5358f06da13c7d9`),
copiada do checkout Cargo de `krilla` `7772dbe`; a redistribuição é OFL-1.1,
preservada em `../fonts/LICENSE-NotoSans.md`. O PDF resultante contém o
subset necessário, em vez da fonte integral.

Se o font path mudar ou a fonte ser actualizada, regenerar fixture.

## Como regenerar

Ver protocolo completo em
`00_nucleo/prompts/infra/pdf_snapshot_tests.md` §"Protocolo de
regeneração".

## Como consumir (P307b.1)

Ver template em `00_nucleo/prompts/infra/pdf_snapshot_tests.md`
§"Uso em P307b.1".

### Correção de falhas — 2026-09-28

Referências 01/02/03/07/09 regeneradas pelo harness controlado após a
materialização autorizada dos separadores textuais: espaços reais passaram a
ser emitidos no PDF, incluindo o glifo e mapeamento U+0020 no subset CIDFont.
04/05/06/08 conservaram exatamente os bytes. O texto extraído e a imagem da
primeira página a 144 dpi permaneceram iguais nos cinco casos alterados;
`qpdf --check` aprovou todos. Nova execução sem UPDATE aprovou os nove
snapshots. A prova, os PDFs anteriores, hashes e comparações estão em
`00_nucleo/diagnosticos/correcao-falhas-2026-09-28/snapshot-comparison.json`.
São referências cristalinas controladas, não prova de paridade binária vanilla.

### Tracking shaped — estado PDF em 2026-09-29

Somente 09-cidfont foi regenerado pelo harness Compact/Disabled/fixed epoch
após a correção de soma dupla de tracking. A stream incorpora Tc=0 explícito
nos trechos shaped; a remoção desses operadores restitui exatamente a stream
anterior. Texto e raster a 144dpi são idênticos; qpdf aprovou os PDFs e duas
gerações produziram bytes idênticos. Referência anterior 6759B,
SHA-256 4754801d459118860b642267b636375ae983008d65ea51dba06489861ff2a865; atual 6768B,
SHA-256 29a600be50a6655b49cce33d3d01826dc8e6ccf0aea81928293159498fb59b91. Fonte e entrada não mudaram.
Provas em `00_nucleo/diagnosticos/tracking-pdf-2026-09-28/snapshot-receipt.json`.

### Clip efetivo de imagem — 2026-10-08

Somente 08-image-jpeg foi regenerado após a remoção de um clip redundante:
3557 para 3541 bytes, SHA-256 anterior
`dea16265f7c0892b00e6437d7996a66f915185aef9811722438dc172dd2fccdc`,
atual `2866e3708b0685f1f7b998881f7f118673643170a8584289a901b2b0ca42a0c3`.
As duas gerações pelo harness foram idênticas, `qpdf --check` passou e os
outros oito arquivos mantiveram os seus SHA-256. A tabela operacional também
foi reconciliada com o fixture 09 já regenerado em 2026-09-29; esse PDF
não foi alterado nesta manutenção.

### Destinos nomeados resolvíveis — 2026-10-14

Somente 02-markup-heading e 07-multi-feature foram regenerados pelo harness
Compact/Disabled/epoch fixo. Duas gerações produziram bytes idênticos.
qpdf aprovou os arquivos; texto, renderização e todos os objetos fora da
árvore de destinos ficaram idênticos. Os outros sete PDFs mantiveram seus
hashes. A árvore /Names agora associa strings a destinos, em lugar do
dicionário inválido de nomes.

- 02-markup-heading: 2754 bytes, SHA-256 41fc030a22a521d9844b4a9d7a1be614666e67311cc604feeca4bdf50ec2e8f6.
- 07-multi-feature: 15112 bytes, SHA-256 86adcb5d45bd9edc9bc362d1a524dd426202bf7e6b85526d73cb75fbfa41b27a.

HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b, working tree não commitado.
Receitas, UTC, estado, referências anteriores e comparações estão em
00_nucleo/diagnosticos/destinos-pdf-2026-10-14/evidence.json.gz, entradas
snapshots/before.json.gz, update-results.json e comparison.json.

### Posicionamento cônico — 2026-10-14

Somente 06-gradient-conic foi regenerado pelo harness Compact/Disabled/epoch
fixo. Duas gerações idênticas, qpdf sem erros e os outros oito PDFs intactos.
A comparação independente de objetos aponta somente /Matrix do Pattern 110:
identidade passa a escala 100×100 e posição (70.866,671.024). Payload Coons,
stream de pintura e demais objetos são idênticos. A referência anterior
rasterizava em branco; agora o círculo aparece. Centro autoral, cobertura de
retângulos e amostragem CMYK ainda são pendências distintas.

Antes: 5327 bytes, SHA-256 36eb907d155610097ebf31f34c0d37451a36bde9b1c909df3cd5419bb9b96e04.
Depois: 5350 bytes, SHA-256 0642c3080532dc128310fa327e56b58d9fda3673825923fc504c3b2c11de9af5.
HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b, working tree não commitado;
UTC, diffstat, fontes, PDFs e resultados em
00_nucleo/diagnosticos/conic-posicionamento-2026-10-14/evidence.json.gz,
entradas snapshot-before.json.gz e snapshot-comparison.json.

### Geometria cônica (2026-10-14)

Somente 06 foi regenerado, duas vezes com bytes idênticos. A comparação qpdf
mostrou alteração apenas do Shading 109 (malha, Decode e precisão de coordenadas);
Matrix e stream de pintura ficaram iguais. Outros oito PDFs e fontes intactos.
Diagnóstico conic-geometria-amostragem-2026-10-14 conserva hashes, UTC, HEAD e
working tree, raster e teste funcional. Não é equivalência binária com vanilla.


### Fronteira física de formas — 2026-10-14

Somente 04/07 foram regenerados pelo harness Compact/Disabled/epoch fixo.
Duas gerações idênticas, qpdf sem erros e nove testes sem UPDATE aprovados.
Os outros sete PDFs, fontes, harness e L0 ficaram intactos. A comparação de
objetos decodificados mostra mudança somente na stream 4 de cada PDF:
04 desloca o círculo 7.7pt para baixo, removendo cap-height do gap; 07
desloca o título e texto posteriores 43.2pt, incorporando o fim da forma
(30pt) e sua margem de bloco (13.2pt). Palavras, fontes, recursos, gradiente
e destinos não mudaram. O raster foi inspecionado; a referência antiga de
07 sobrepunha o conteúdo seguinte ao bloco da forma. Não é igualdade
binária com vanilla nem certificado de todas as formas/contêineres.

HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b, working tree não commitado.
Provas e bytes anteriores em
`00_nucleo/diagnosticos/transformacoes-2026-10-14/shape-flow/snapshots/`,
com UTC/status/diffstat/hashes na captura anterior e gerações registradas.

- 04-shapes: 2326 bytes, SHA-256 `5f61fb7580ff1c2af97c099083470b5b8ed9cb274e6c2310e02c2c72ef1cda80`.

- 07-multi-feature: 15115 bytes, SHA-256 `4c3634884134e213f4048c9a904b966989c478c81c93b1c867b93d1f07b6d56d`.


### Precisão de coordenadas PDF — lote F, 2026-10-23

Referências 01/02/03/07/09 regeneradas pelo harness existente após a correção
intencional de precisão de `/W`, `TJ` e origens compactas `Td`. As referências
anteriores e o estado exato foram preservados em
`lab/results/pdf-bbox-precision-2026-10-23/snapshots/before/` e `before.json`.
Somente os cinco casos afetados foram selecionados; duas gerações determinísticas
com `UPDATE_P307B_SNAPSHOTS=1`, Compact/Disabled/epoch0, produziram hashes iguais.
Os quatro PDFs restantes ficaram byte-idênticos. Os nove testes sem UPDATE
passaram; o mecanismo de comparação binária permanece intacto.

A sonda controlada usa os mesmos inputs/fontes/epoch nos modos Compact e Verbose;
seus compactos coincidem com as novas referências. Texto, caixas, pintura em600dpi
e validade PDF são medidos em `snapshots/comparison.json`; diferenças contra os
bytes antigos são correções de precisão, não novos alvos de paridade binária.
Receitas, fonte da sonda, comandos, hashes e validação completa estão em
`lab/results/pdf-bbox-precision-2026-10-23/`. HEAD
`cf21f47a3b63f0e9fc5308925e1d0b67925e7227`, working tree não commitado;
UTC/diffstat/inputs exatos em `validated-state.json` e `snapshots/before.json`.


### Âncora de título por topo do bloco — 2026-12-08

Somente 07-multi-feature foi regenerado pelo harness existente
(`UPDATE_P307B_SNAPSHOTS=1`, Compact/Disabled/epoch0), duas gerações com hash
igual. A única diferença é o destino nomeado e o outline do subtítulo:
`/XYZ 70.87 687.89` passa a `/XYZ 70.87 695.59`, porque a posição de um label
capturada entre parágrafos usa agora o topo do elemento seguinte em vez da
baseline da próxima linha (vanilla fixado: 696.5626). Tamanho inalterado,
15126 bytes. Os outros oito PDFs ficaram byte-idênticos; os nove testes sem
UPDATE passaram e `qpdf --check` não acusa erros.

- 07-multi-feature: 15126 bytes, SHA-256 `da9ac23e2b03b80c48aaf659d6c3ec2219f34e0fa912ec35307a292c81bc8851`
  (antes `4e6cfac9d5cc27672a75f1c5fe53c7141bc5239b3ecee06310236de2dfacc22a`).
