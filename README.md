# RUNG Visualyzer

Conversor de diagramas Ladder (.rungs) para visualização gráfica.
Transforma arquivos de automação industrial em diagramas navegáveis via navegador.

## Pipeline

```
.rungs  ──→ [parser] ──→ AST ──→ [ascii] ──→ Grid ──→ [render] ──→ HTML
                                                       ↑
                                                  [cli] rungviz
```

| Camada | Status | Descrição |
|--------|--------|-----------|
| **parser** | ✅ Funcional | Lê `.rungs` (YAML + ladder text), produz AST com 16 tipos de instrução, parallels aninhadas, `defaultValue` |
| **ascii** | 🔄 Em andamento | Layout em grade de caracteres: calc(medição+posição) → render(desenho). Boxes com Pre/Acc, nested parallels, largura dinâmica |
| **render** | ⬜ Não iniciado | Converterá `AsciiGrid` em SVG vetorial com zoom/pan, cores Allen Bradley, shapes geométricos |
| **cli** | ✅ Funcional | Interface de linha de comando: `rungviz arquivo.rungs -o saida/` |

O render atual é provisório: converte cada caractere da grade ASCII em `<text>` SVG. O SVG vetorial (com `<rect>`, `<line>`, `<circle>`) ainda não foi implementado.

## Quick Start

```bash
# Gerar HTML de uma amostra
cargo run -p cli -- samples/SemaforoComCruzamento.rungs -o /tmp

# Abrir no navegador
open /tmp/SemaforoComCruzamento.html   # macOS
xdg-open /tmp/SemaforoComCruzamento.html  # Linux
```

## Comandos

| Comando | Descrição |
|---------|-----------|
| `cargo test --workspace` | Todos os testes (75+) |
| `cargo test -p ascii` | Testes do layout ASCII |
| `cargo clippy -- --deny warnings` | Lint |
| `cargo depgraph-check check` | Regras de dependência entre crates |
| `cargo run -p cli -- samples/*.rungs -o /tmp` | Gerar HTML para todas as amostras |

## Arquitetura

4 crates no workspace (`Cargo.toml`):

```
crates/
├── parser/    # parser::ast (tipos) + parser::parser (parse_file, parse_str)
├── ascii/     # Layout em grade: Grid, calc_plan, render_plan, render_box
├── render/    # render_html(): AsciiGrid → HTML + SVG (provisório com <text>)
└── cli/       # binário rungviz: argumentos com clap, orquestração
```

### Fluxo de uma rung

1. **Parser** lê o YAML (metadados) e o ladder text (instruções)
2. **Flatten** normaliza parallels: `flat_branches` condicional (preserva aninhamento se houver boxes)
3. **inner_width** mede a série completa → largura interna (iw)
4. **layout_rung** divide elementos em left/right (pelo primeiro terminador: box ou output)
5. **calc_plan** percorre os elementos calculando posições X e Y
6. **calc_parallel** processa branches: posiciona b0 e extras com `box_part` (Y compartilhado) + `extra_part` (Y empilhado)
7. **render_plan** desenha na grade: símbolos, tags, boxes, trilhos, junctions
8. **render** converte a grade em HTML com SVG inline

### Decisões técnicas

- **Box com largura dinâmica**: proporcional ao nome da tag (`calc_box_width` escaneia todas as instruções box). Mínimo 17 chars
- **Parallels aninhadas**: `flat_branches` só achata parallels sem boxes; parallels com boxes preservam a estrutura aninhada
- **Row tracking 2D**: `box_part` (max — boxes no mesmo fio compartilham Y) + `extra_part` (sum — extras de parallels empilham verticalmente)
- **render_box(wy)**: usa offsets relativos (`wy-2`, `wy`, `wy+3`) em vez de constantes fixas (`HDR`, `TAG`, `WIRE`)
- **render_parallel(wy) / render_node(wy)**: mesma lógica de offset para parallels aninhadas renderizarem na linha correta

## Amostras

6 arquivos `.rungs` em `samples/`:

| Arquivo | Rungs | Descrição |
|---------|-------|-----------|
| `SemaforoComCruzamento.rungs` | 8 | Semáforo com botão de pedestre, 4 temporizadores |
| `EstrelaTrianguloComReversao.rungs` | 5 | Partida estrela-triângulo com reversão |
| `estrela_triangulo_reversao_sem_trava.rungs` | 4 | Partida estrela-triângulo sem trava |
| `semaforo_cruzamento-ruas.rungs` | 10 | Semáforo de cruzamento, 4 temporizadores + comparadores |
| `nested_parallels.rungs` | 9 | Testes de parallels aninhadas: 2-3 branches, boxes, sub-parallels |
| `sample_teste.rungs` | 2 | Teste extremo: 7 TONs em 3 níveis de aninhamento (`temporizador_teste`, 19 chars) |

## Exemplos

### Semáforo com Pedestre (`SemaforoComCruzamento.rungs`)

Arquivo `.rungs` completo (YAML com tags + ladder text):

```yaml
version: 4
origin: studio
aoi:
  name: SemaforoComCruzamento
  description: |-
    Um semáforo padrão (Verde, Amarelo, Vermelho) para carros,
    mas com um botão para pedestres.

    Requisitos:
      - Ciclo normal: Verde (10s) ➔ Amarelo (3s) ➔ Vermelho (10s)
      - Se um pedestre pressionar o botão (I0.0) enquanto o sinal dos
        carros estiver Verde, o tempo de Verde deve ser cortado para
        3 segundos, passando para Amarelo e depois Vermelho.
      - O sinal do pedestre (Q0.3 - Verde Pedestre) só acende quando
        o dos carros for Vermelho.
  tags:
    input:
      - name: BotaoPedestreI00
        dataType: BOOL
      - name: BootstrapI10
        dataType: BOOL
      - name: FinishI11
        dataType: BOOL
    output:
      - name: CarroVerdeQ00
        dataType: BOOL
      - name: CarroAmareloQ01
        dataType: BOOL
      - name: CarroVermelhoQ02
        dataType: BOOL
      - name: PedestreVerdeQ10
        dataType: BOOL
      - name: PedestreVermelhoQ11
        dataType: BOOL
    local:
      - name: Temporizador1
        dataType: TIMER
        defaultValue:
          PRE: 10000
      - name: Temporizador2
        dataType: TIMER
        defaultValue:
          PRE: 3000
      - name: Temporizador3
        dataType: TIMER
        defaultValue:
          PRE: 10000
      - name: Temporizador4
        dataType: TIMER
        defaultValue:
          PRE: 3000
  routines:
    Logic:
      type: ld
      content: >-
        XIO(FinishI11)[XIC(BootstrapI10),XIC(MemoriaM00)]OTE(MemoriaM00);

        XIC(MemoriaM00)XIO(MemoriaM01)XIO(Temporizador1.DN)
        XIO(Temporizador2.EN)XIO(Temporizador3.EN)
        XIO(Temporizador4.DN)TON(Temporizador1);

        [XIC(Temporizador1.DN),XIC(Temporizador2.EN),
         XIC(Temporizador4.DN)]XIO(Temporizador2.DN)TON(Temporizador2);

        [XIC(Temporizador2.DN),XIC(Temporizador3.EN)]
        XIO(Temporizador3.DN)TON(Temporizador3);

        [XIC(BotaoPedestreI00),XIC(Temporizador4.TT)]
        XIO(Temporizador2.EN)XIO(Temporizador3.EN)
        TON(Temporizador4)OTE(MemoriaM01);

        [XIC(Temporizador1.EN),XIC(Temporizador4.TT)]
        OTE(CarroVerdeQ00)OTE(PedestreVermelhoQ11);

        XIC(Temporizador2.EN)OTE(CarroAmareloQ01);

        XIC(Temporizador3.EN)OTE(PedestreVerdeQ10)OTE(CarroVermelhoQ02);
```

ASCII gerado:

```
|                                                                                                                                   |
| RUNG 0001                                                                                                                         |
|   FinishI11       BootstrapI10                                                                                        MemoriaM00  |
|------[/]-----+--------[ ]---------+--------------------------------------------------------------------------------------( )------|
|              |     MemoriaM00     |                                                                                               |
|              +--------[ ]---------+                                                                                               |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0002                                                                                                        +---------------+|
|   MemoriaM00    MemoriaM01    Temporizador1.DN    Temporizador2.EN    Temporizador3.EN    Temporizador4.DN       |      TON      ||
|------[ ]-----------[/]--------------[/]-----------------[/]-----------------[/]-----------------[/]--------------| Temporizador1 ||
|                                                                                                                  | Pre           ||
|                                                                                                                  | Acc           ||
|                                                                                                                  +---------------+|
|                                                                                                                                   |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0003                                                                                                        +---------------+|
|      Temporizador1.DN        Temporizador2.DN                                                                    |      TON      ||
|-+----------[ ]-----------+---------[/]---------------------------------------------------------------------------| Temporizador2 ||
| |    Temporizador2.EN    |                                                                                       | Pre           ||
| +----------[ ]-----------+                                                                                       | Acc           ||
| |    Temporizador4.DN    |                                                                                       +---------------+|
| +----------[ ]-----------+                                                                                                        |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0004                                                                                                        +---------------+|
|      Temporizador2.DN        Temporizador3.DN                                                                    |      TON      ||
|-+----------[ ]-----------+---------[/]---------------------------------------------------------------------------| Temporizador3 ||
| |    Temporizador3.EN    |                                                                                       | Pre           ||
| +----------[ ]-----------+                                                                                       | Acc           ||
|                                                                                                                  +---------------+|
|                                                                                                                                   |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0005                                                                                          +---------------+              |
|      BotaoPedestreI00        Temporizador2.EN    Temporizador3.EN                                  |      TON      |  MemoriaM01  |
|-+----------[ ]-----------+---------[/]-----------------[/]-----------------------------------------| Temporizador4 |-----( )------|
| |    Temporizador4.TT    |                                                                         | Pre           |              |
| +----------[ ]-----------+                                                                         | Acc           |              |
|                                                                                                    +---------------+              |
|                                                                                                                                   |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0006                                                                                                                         |
|      Temporizador1.EN                                                                       CarroVerdeQ00    PedestreVermelhoQ11  |
|-+----------[ ]-----------+-----------------------------------------------------------------------( )-----------------( )----------|
| |    Temporizador4.TT    |                                                                                                        |
| +----------[ ]-----------+                                                                                                        |
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0007                                                                                                                         |
|   Temporizador2.EN                                                                                               CarroAmareloQ01  |
|---------[ ]------------------------------------------------------------------------------------------------------------( )--------|
|                                                                                                                                   |
|                                                                                                                                   |
| RUNG 0008                                                                                                                         |
|   Temporizador3.EN                                                                          PedestreVerdeQ10    CarroVermelhoQ02  |
|---------[ ]---------------------------------------------------------------------------------------( )-----------------( )---------|
|                                                                                                                                   |
```

### Como gerar

```bash
cargo run -p cli -- samples/SemaforoComCruzamento.rungs -o /tmp
xdg-open /tmp/SemaforoComCruzamento.html
```

## Guardrails

Antes de qualquer mudança, execute:

```bash
cargo deny check              # licenças, CVEs, crates banidos
cargo depgraph-check check     # regras em depgraph-rules.toml
cargo clippy -- --deny warnings
```

## Conhecimento do Código

O projeto mantém um grafo de conhecimento em `graphify-out/` (1176 nós, 1444 arestas, 83 comunidades).
Para navegar:

```bash
graphify query "como funciona o calc_parallel"
graphify path "parser" "render"
graphify explain "flat_branches"
graphify update .   # após modificar código
```
