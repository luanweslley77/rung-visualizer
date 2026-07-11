# Implementation Plan: RUNG Visualyzer V1

## Overview
CLI tool that parses `.rungs` files and generates an HTML page with toggleable metadata sections and an interactive Allen Bradley-style ladder diagram in SVG.

## Architecture Decisions
- **4 crates in workspace**: `parser` → `layout` → `render` → `cli` (linear pipeline)
- Each crate depends only on the previous one; `cli` depends on `render`
- `parser` reuses the existing crate; `layout`, `render`, `cli` are new
- SVG generation uses the `svg` crate; CLI uses `clap`
- Ladder instructions parsed via recursive descent (no external parser)

## Task List

### Phase 1: Foundation

- [ ] **Task 1: Parser — AST types + YAML header**
  - Define all AST types (RungsFile, AoiInfo, Tags, Tag, Routine, DataType, Value)
  - Parse .rungs YAML header (version, origin, aoi name/description, tags)
  - Tests: parse SemaforoComCruzamento.rungs header, verify all tags

- [ ] **Task 2: Parser — Ladder instruction parsing**
  - Parse ladder content strings into Network/Branch/Instruction
  - Support XIC, XIO, OTE, OTU, OTL, ONS, TON, TOF, RTO, CTU, CTD, RES
  - Support EQ, NE, GT, GE, LT, LE, LIMIT
  - Support parallel branches via [...] syntax
  - Tests: unit tests for each instruction type, snapshot tests for full routines

### Checkpoint: Parser
- [ ] `cargo nextest run -p parser` passes
- [ ] Full SemaforoComCruzamento.rungs parses correctly

### Phase 2: Core Engine

- [ ] **Task 3: Layout engine (crates/layout)**
  - New crate `layout` depending on `parser`
  - Convert Vec<Network> to coordinate Grid with placed elements
  - Handle power rails, series contacts, parallel branches, timer/counter blocks
  - Tests: verify grid dimensions and element positions for known inputs

- [ ] **Task 4: SVG renderer (crates/render)**
  - New crate `render` depending on `layout`
  - Generate SVG from Grid with Allen Bradley styling
  - Generate inline CSS/JS for zoom, pan, scroll
  - Tests: snapshot tests for SVG output

### Checkpoint: Engine
- [ ] Pipeline parser → layout → render produces valid SVG
- [ ] SVG renders SemaforoComCruzamento.rungs correctly

### Phase 3: Output

- [ ] **Task 5: HTML page generation**
  - Generate full HTML page with embedded SVG
  - Metadata sections (Nome, Descrição, Tags) with toggle buttons
  - JS for toggles, zoom, pan
  - Tests: snapshot full HTML output

- [ ] **Task 6: CLI binary (crates/cli)**
  - New crate `cli` depending on `render`
  - `rungviz <file>` outputs HTML to stdout
  - `rungviz <file> -o <dir>` saves .html to directory
  - `rungviz *.rungs -o <dir>` batch mode
  - Tests: integration test with sample file

### Checkpoint: V1 Complete
- [ ] `rungviz samples/SemaforoComCruzamento.rungs -o out/` produces valid HTML
- [ ] HTML renders correctly in browser with toggles, zoom, pan
- [ ] `cargo deny check` + `cargo depgraph-check check` + `cargo clippy --deny warnings` pass

## Risks and Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| Branch parsing (indent/parallel) complex | Med | Recursive descent parser with unit tests |
| SVG layout math (element sizing) | Med | Start with fixed sizes, make configurable later |
| Timer/counter block rendering detail | Low | Allen Bradley style from spec, iterate on feedback |

## Open Questions
- Should `rungviz` without args show help or read from stdin? → Defer to v2
- Watch mode? → Out of scope v1
