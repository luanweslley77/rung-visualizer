# RUNG Visualyzer — Specification

## 1. Objective

CLI tool que parseia arquivos `.rungs` e gera uma página HTML com:
- Metadados (nome, descrição, tags) em seções toggleáveis
- Diagrama ladder interativo em SVG (sempre visível), estilo Allen Bradley, com zoom, pan e scroll

```
.rungs ──Parser──> AST ──Layout──> Coordenadas ──Render──> .html
```

## 2. Stack

| Camada | Tecnologia |
|--------|-----------|
| Parser | Rust (`crates/parser`) |
| Layout | Rust (`crates/layout`) |
| Render | Rust (`crates/render`, gera HTML + SVG inline) |
| CLI | Rust (`crates/cli`, `clap`) |
| Web (futuro) | WASM via `wasm-bindgen` |

## 3. Estrutura do Projeto

```
rung-visualyzer/
├── Cargo.toml
├── crates/
│   ├── parser/          # .rungs → AST
│   │   ├── src/ (lib.rs, ast.rs, parser.rs)
│   │   ├── tests/
│   │   └── Cargo.toml
│   ├── layout/          # AST → grade de coordenadas
│   │   ├── src/ (lib.rs, grid.rs, elements.rs)
│   │   ├── tests/
│   │   └── Cargo.toml
│   ├── render/          # grade → HTML + SVG
│   │   ├── src/ (lib.rs, html.rs, svg.rs, style.rs)
│   │   ├── tests/
│   │   └── Cargo.toml
│   └── cli/             # binário principal
│       ├── src/ (main.rs)
│       └── Cargo.toml
├── samples/             # .rungs de exemplo
└── AGENTS.md
```

## 4. Output HTML — Layout da Página

```
┌──────────────────────────────────────┐
│  SemaforoComCruzamento               │ ← breadcrumb/título fixo no topo
├──────────────────────────────────────┤
│  [📄 Nome] [📝 Descrição] [🏷️ Tags] │ ← botões toggle (ativo/inativo)
├──────────────────────────────────────┤
│                                      │
│  ┌─ Nome ─────────────────────────┐  │ ← toggleável, default: visível
│  │  SemaforoComCruzamento          │  │
│  └────────────────────────────────┘  │
│                                      │
│  ┌─ Descrição ────────────────────┐  │ ← toggleável, default: visível
│  │  Um semáforo padrão (Verde,    │  │
│  │  Amarelo, Vermelho) para       │  │
│  │  carros, mas com um botão      │  │
│  │  para pedestres...             │  │
│  └────────────────────────────────┘  │
│                                      │
│  ┌─ Tags ─────────────────────────┐  │ ← toggleável, default: visível
│  │  INPUT                OUTPUT   │  │
│  │  BotaoPedestreI00    Carro...  │  │
│  │  BootstrapI10        Pedes...  │  │
│  │  LOCAL                         │  │
│  │  Temporizador1:TIMER PRE=10000 │  │
│  │  ...                           │  │
│  └────────────────────────────────┘  │
│                                      │
│  ┌─ Diagrama Ladder ────────────┐  │ ← SEMPRE visível (sem toggle)
│  │  [SVG com zoom/pan/scroll]   │  │
│  │  Estilo Allen Bradley        │  │
│  └────────────────────────────────┘  │
└──────────────────────────────────────┘
```

### Comportamento dos toggles

- Estado inicial dos 3 toggles: **visível** (default: on)
- Clique no botão: alterna `display: none` da seção correspondente via JS
- Botão ativo: fundo preenchido / inativo: contorno apenas
- Toggle **não** afeta o diagrama ladder (sempre visível)

## 5. Formato .rungs (Parser)

### AST Output

```rust
struct RungsFile {
    version: u32,
    origin: String,
    aoi: AoiInfo,
    routines: Vec<Routine>,
}

struct AoiInfo {
    name: String,
    description: String,
    tags: Tags,
}

struct Tags {
    inputs: Vec<Tag>,
    outputs: Vec<Tag>,
    locals: Vec<Tag>,
}

struct Tag {
    name: String,
    data_type: DataType,  // BOOL | TIMER | COUNTER
    default_value: Option<Value>,
}

struct Routine {
    name: String,
    rung_type: RungType,  // ld
    networks: Vec<Network>,
}
```

### Redes Ladder

Branchs paralelas definidas por indentação e colchetes `[...]`:

```
XIO(A)[XIC(B),XIC(C)]OTE(D)
```
vira:
```
  A          D
--|/[--+--+--( )--
        |  |
        B  C
        |  |
        --] [--
           ] [--
```

```rust
struct Network {
    branches: Vec<Branch>,
}

enum Branch {
    Series(Vec<Instruction>),
    Parallel(Vec<Branch>),
}
```

### Instruções (v1)

| Grupo | Instruções |
|-------|-----------|
| Contatos | `XIC`, `XIO` |
| Bobinas | `OTE`, `OTU`, `OTL`, `ONS` |
| Temporizadores | `TON`, `TOF`, `RTO` |
| Contadores | `CTU`, `CTD` |
| Controle | `RES` |
| Comparadores | `EQ`, `NE`, `GT`, `GE`, `LT`, `LE`, `LIMIT` |

## 6. Layout Engine (crates/layout)

### Funcionamento

1. Recebe `Vec<Network>` do parser
2. Calcula grid bidimensional para cada network:
   - **Eixo X**: power rail → contatos → blocos (timers/contadores/comparadores) → bobinas → power rail
   - **Eixo Y**: linhas de uma network, ramos paralelos lado a lado
3. Blocos (TON, CTU, etc.) ocupam mais largura (retângulo ~160x60) que contatos/bobinas (~40x20)
4. Ramos paralelos são renderizados verticalmente com conexão horizontal nos extremos (topo e base)
5. Power rail esquerda e direita: linhas verticais contínuas em cada network

### Output

```rust
struct Grid {
    networks: Vec<LadderSvg>,
    width: f64,
    height: f64,
}

struct LadderSvg {
    elements: Vec<PlacedElement>,
}

struct PlacedElement {
    x: f64,
    y: f64,
    kind: ElementKind,
    tag: String,
    width: f64,
    height: f64,
    params: HashMap<String, String>,  // PRE, ACC, etc.
}

enum ElementKind {
    PowerRailLeft,
    PowerRailRight,
    Xic,
    Xio,
    Ote,
    Otl,
    Otu,
    Ons,
    Ton,
    Tof,
    Rto,
    Ctu,
    Ctd,
    Res,
    Compare(CompareOp),
    Limit,
    WireHorizontal,
    WireVertical,
    WireJunction,
}
```

## 7. SVG Renderer (dentro de crates/render)

### Geração

O renderer gera o SVG completo e o embute no HTML. O SVG inclui:

- `<svg>` com `viewBox` dimensionado para o grid total
- `<g id="ladder-content">` com todos os elementos ladder
- `<style>` interno com classes CSS para cada elemento

### Interatividade (JS inline no HTML)

| Feature | Implementação |
|---------|---------------|
| **Zoom** | Wheel event no container: escala `transform: scale()` no `#ladder-content`, clamp 0.5–2.0 |
| **Pan** | Mousedown + mousemove no fundo: desloca `translate()` no `#ladder-content` |
| **Scroll** | CSS `overflow: auto` no container como fallback |
| **Toggles** | 3 botões: `document.getElementById('nome').toggle()`, etc. |

### Estilo Allen Bradley

- Power rail esquerda: linha vertical azul escura `#0047AB`, 3px
- Power rail direita: linha vertical preta, 2px
- Contatos NA (`XIC`): `-] [--` com bolinhas (círculos) nas pontas
- Contatos NF (`XIO`): `-/ [--` com barra diagonal `/` entre as bolinhas
- Bobinas OTE: parênteses `-( )--`
- Bobinas OTU/OTL: `-(U)--` / `-(L)--`
- Bobinas ONS: `-[ONS]-`
- Blocos TON/TOF/RTO: retângulo com borda preta, nome em cima, label interno com EN/DN/TT
- Blocos CTU/CTD: retângulo com borda preta, nome, labels CU/CD/DN + PRE/ACC
- Comparadores: retângulo menor com operador (>, <, =, etc.) centralizado
- Conectores T (junção): pequeno círculo ou ponto
- Linhas: pretas `#000`, 2px, sem curvas (só horizontal/vertical)
- Fonte: `monospace`, 12px para tags, 10px para labels internos

## 8. Comandos CLI (crates/cli)

```
rungviz ./samples/SemaforoComCruzamento.rungs           # gera HTML em stdout
rungviz ./samples/SemaforoComCruzamento.rungs -o out/   # salva .html em out/
rungviz ./samples/*.rungs -o out/                        # batch
```

## 9. Fora do Escopo (v1)

- Editor de .rungs (somente visualizador)
- Export PDF
- Web/WASM (v2)
- Multi-arquivo comparison
- Hot reload / watch mode
- Temas customizáveis (apenas Allen Bradley)

## 10. Critérios de Qualidade

- Todos os elementos ladder tem snapshot test (`insta`)
- Property-based tests para parser com `proptest`
- Benchmarks com `criterion` para parser de arquivos grandes
- `cargo-deny` + `cargo-depgraph-check` + `cargo clippy --deny warnings` passando
