# Graph Report - rung-visualyzer  (2026-07-11)

## Corpus Check
- 91 files · ~84,998 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1172 nodes · 1424 edges · 83 communities (73 shown, 10 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 61 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5c0fc77b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- parse_ladder
- lib.rs
- Worked example: Agent Teams for competing-hypothesis debugging
- ParseError
- Code Review and Quality
- Security and Hardening
- Test-Driven Development
- Git Workflow and Versioning
- ast.rs
- Browser Testing with DevTools
- What You Must Do When Invoked
- Shipping and Launch
- lib.rs
- API and Interface Design
- CI/CD and Automation
- Deprecation and Migration
- Frontend UI Engineering
- main.rs
- Context Engineering
- Incremental Implementation
- Code Simplification
- Debugging and Error Recovery
- biome.json
- RUNG Visualyzer — Specification
- Documentation and ADRs
- Performance Optimization
- RUNG Visualyzer — Specification
- compilerOptions
- Performance Checklist
- ReOrder: Keep Your Regulars Ordering Direct
- Interview Me
- Planning and Task Breakdown
- Accessibility Checklist
- Web Performance Auditor
- Security Checklist
- Doubt-Driven Development
- Idea Refine
- Process
- Using Agent Skills
- Testing Patterns Reference
- Review Scope
- Spec-Driven Development
- Task List
- Review Framework
- Refinement & Evaluation Criteria
- Source-Driven Development
- Approach
- The Standing Checklist
- Observability Checklist
- package.json
- graphify reference: extra exports and benchmark
- Ideation Frameworks Reference
- sdd-cache.js
- simplify-ignore.js
- graphify reference: query, path, explain
- ship.md
- sdd-cache-post.sh
- AGENTS.md
- dependencies
- build.md
- webperf.md
- sdd-cache-pre.sh
- graphify reference: add a URL and watch a folder
- graphify reference: commit hook and native CLAUDE.md integration
- graphify reference: incremental update and cluster-only
- graphify.js
- session-start.js
- graphify reference: GitHub clone and cross-repo merge
- graphify reference: transcribe video and audio
- opencode.json
- extraction-spec.md
- idea-refine.sh
- todo.md

## God Nodes (most connected - your core abstractions)
1. `parse_ladder()` - 61 edges
2. `NetworkElement` - 20 edges
3. `Code Review and Quality` - 19 edges
4. `ParseError` - 18 edges
5. `layout_rung()` - 17 edges
6. `compilerOptions` - 17 edges
7. `Security and Hardening` - 16 edges
8. `Grid` - 15 edges
9. `Security Checklist` - 15 edges
10. `Git Workflow and Versioning` - 15 edges

## Surprising Connections (you probably didn't know these)
- `test_html_with_real_file()` --calls--> `parse_file()`  [INFERRED]
  crates/render/tests/html_test.rs → crates/parser/src/parser.rs
- `show_all_networks()` --calls--> `ascii_layout()`  [INFERRED]
  crates/ascii/tests/full_show.rs → crates/ascii/src/lib.rs
- `gives_parallel_branches_separate_lanes()` --calls--> `ascii_layout()`  [INFERRED]
  crates/ascii/tests/layout_test.rs → crates/ascii/src/lib.rs
- `keeps_tags_clear_of_function_block_borders()` --calls--> `ascii_layout()`  [INFERRED]
  crates/ascii/tests/layout_test.rs → crates/ascii/src/lib.rs
- `show_all_networks()` --calls--> `parse_ladder()`  [INFERRED]
  crates/ascii/tests/full_show.rs → crates/parser/src/parser.rs

## Import Cycles
- None detected.

## Communities (83 total, 10 thin omitted)

### Community 0 - "parse_ladder"
Cohesion: 0.06
Nodes (55): test_compare_width(), test_contact_width(), test_ctu_width(), test_elements_are_in_order(), test_layout_real_rung(), test_multiple_networks(), test_parallel_branches_increase_height(), test_series_element_count() (+47 more)

### Community 1 - "lib.rs"
Cohesion: 0.15
Nodes (41): ascii_layout(), AsciiGrid, AsciiNetwork, box_parts(), calc_node(), calc_parallel(), calc_plan(), flat_branches() (+33 more)

### Community 2 - "Worked example: Agent Teams for competing-hypothesis debugging"
Cohesion: 0.06
Nodes (31): 1. Direct invocation (no orchestration), 2. Single-persona slash command, 3. Parallel fan-out with merge, 4. Sequential pipeline as user-driven slash commands, 5. Research isolation (context preservation), A. Router persona ("meta-orchestrator"), Anti-pattern in this scenario, Anti-patterns (+23 more)

### Community 3 - "ParseError"
Cohesion: 0.15
Nodes (17): Chars, show_all_networks(), gives_parallel_branches_separate_lanes(), keeps_tags_clear_of_function_block_borders(), LadderParser, parse_file(), parse_str(), ParseError (+9 more)

### Community 4 - "Code Review and Quality"
Cohesion: 0.07
Nodes (29): 1. Correctness, 2. Readability & Simplicity, 3. Architecture, 4. Security, 5. Performance, Change Descriptions, Change Sizing, Code Review and Quality (+21 more)

### Community 5 - "Security and Hardening"
Cohesion: 0.07
Nodes (29): Always Do (No Exceptions), Ask First (Requires Human Approval), Broken Access Control, Broken Authentication, Common Rationalizations, Cross-Site Scripting (XSS), File Upload Safety, Injection (SQL, NoSQL, OS Command) (+21 more)

### Community 6 - "Test-Driven Development"
Cohesion: 0.07
Nodes (28): Browser Testing with DevTools, Common Rationalizations, DAMP Over DRY in Tests, Decision Guide, Name Tests Descriptively, One Assertion Per Concept, Overview, Prefer Real Implementations Over Mocks (+20 more)

### Community 7 - "Git Workflow and Versioning"
Cohesion: 0.07
Nodes (26): 1. Commit Early, Commit Often, 2. Atomic Commits, 3. Descriptive Messages, 4. Keep Concerns Separate, 5. Size Your Changes, Branch Naming, Branching Strategy, Change Summaries (+18 more)

### Community 8 - "ast.rs"
Cohesion: 0.11
Nodes (10): AoiInfo, DataType, Routine, Option, String, RungsFile, Tag, Tags (+2 more)

### Community 9 - "Browser Testing with DevTools"
Cohesion: 0.08
Nodes (24): Accessibility Verification with DevTools, Available Tools, Browser Testing with DevTools, Clean Console Standard, Common Rationalizations, Console Analysis Patterns, Content Boundary Markers, For Network Issues (+16 more)

### Community 10 - "What You Must Do When Invoked"
Cohesion: 0.08
Nodes (24): For /graphify add and --watch, For /graphify query, For the commit hook and native CLAUDE.md integration, For --update and --cluster-only, /graphify, Honesty Rules, Interpreter guard for subcommands, Part A - Structural extraction for code files (+16 more)

### Community 11 - "Shipping and Launch"
Cohesion: 0.08
Nodes (24): Accessibility, Code Quality, Common Rationalizations, Documentation, Error Reporting, Feature Flag Strategy, Infrastructure, Monitoring and Observability (+16 more)

### Community 12 - "lib.rs"
Cohesion: 0.22
Nodes (22): branch_y_offsets(), element_size(), ElementKind, instruction_tag(), instruction_to_kind(), layout(), layout_elements(), layout_network() (+14 more)

### Community 13 - "API and Interface Design"
Cohesion: 0.08
Nodes (23): 1. Contract First, 2. Consistent Error Semantics, 3. Validate at Boundaries, 4. Prefer Addition Over Modification, 5. Predictable Naming, API and Interface Design, Common Rationalizations, Core Principles (+15 more)

### Community 14 - "CI/CD and Automation"
Cohesion: 0.08
Nodes (23): Automation Beyond CI, Basic CI Pipeline, Build Cop Role, CI/CD and Automation, CI Optimization, Common Rationalizations, Dependabot / Renovate, Deployment Strategies (+15 more)

### Community 15 - "Deprecation and Migration"
Cohesion: 0.08
Nodes (23): Adapter Pattern, Code Is a Liability, Common Rationalizations, Compulsory vs Advisory Deprecation, Core Principles, Database Schema Migrations (Expand/Contract), Deprecation and Migration, Deprecation Planning Starts at Design Time (+15 more)

### Community 16 - "Frontend UI Engineering"
Cohesion: 0.08
Nodes (23): Accessibility (WCAG 2.1 AA), ARIA Labels, Avoid the AI Aesthetic, Color, Common Rationalizations, Component Architecture, Component Patterns, Design System Adherence (+15 more)

### Community 17 - "main.rs"
Cohesion: 0.15
Nodes (20): build_defaults(), Cli, CliError, convert_tags(), main(), process_file(), Display, Error (+12 more)

### Community 18 - "Context Engineering"
Cohesion: 0.09
Nodes (22): Anti-Patterns, Common Rationalizations, Confusion Management, Context Engineering, Context Packing Strategies, Level 1: Rules Files, Level 2: Specs and Architecture, Level 3: Relevant Source Files (+14 more)

### Community 19 - "Incremental Implementation"
Cohesion: 0.09
Nodes (22): Common Rationalizations, Contract-First Slicing, Implementation Rules, Increment Checklist, Incremental Implementation, Overview, Red Flags, Risk-First Slicing (+14 more)

### Community 20 - "Code Simplification"
Cohesion: 0.09
Nodes (21): 1. Preserve Behavior Exactly, 2. Follow Project Conventions, 3. Prefer Clarity Over Cleverness, 4. Maintain Balance, 5. Scope to What Changed, Code Simplification, Common Rationalizations, Language-Specific Guidance (+13 more)

### Community 21 - "Debugging and Error Recovery"
Cohesion: 0.09
Nodes (21): Build Failure Triage, Common Rationalizations, Debugging and Error Recovery, Error-Specific Patterns, Instrumentation Guidelines, Overview, Red Flags, Runtime Error Triage (+13 more)

### Community 22 - "biome.json"
Cohesion: 0.10
Nodes (20): source, assist, actions, formatter, arrowParentheses, enabled, indentStyle, indentWidth (+12 more)

### Community 23 - "RUNG Visualyzer — Specification"
Cohesion: 0.10
Nodes (20): 10. Critérios de Qualidade, 1. Objective, 2. Stack, 3. Estrutura do Projeto, 4. Output HTML — Layout da Página, 5. Formato .rungs (Parser), 6. Layout Engine (crates/layout), 7. SVG Renderer (dentro de crates/render) (+12 more)

### Community 24 - "Documentation and ADRs"
Cohesion: 0.10
Nodes (20): ADR Lifecycle, ADR Template, API Documentation, Architecture Decision Records (ADRs), Changelog Maintenance, Common Rationalizations, Document Known Gotchas, Documentation and ADRs (+12 more)

### Community 25 - "Performance Optimization"
Cohesion: 0.10
Nodes (20): Common Rationalizations, Core Web Vitals Targets, Large Bundle Size, Missing Caching (Backend), Missing Image Optimization (Frontend), N+1 Queries (Backend), Overview, Performance Budget (+12 more)

### Community 26 - "RUNG Visualyzer — Specification"
Cohesion: 0.10
Nodes (20): 10. Critérios de Qualidade, 1. Objective, 2. Stack, 3. Estrutura do Projeto, 4. Output HTML — Layout da Página, 5. Formato .rungs (Parser), 6. Layout Engine (crates/layout), 7. SVG Renderer (dentro de crates/render) (+12 more)

### Community 27 - "compilerOptions"
Cohesion: 0.10
Nodes (19): src, compilerOptions, erasableSyntaxOnly, exactOptionalPropertyTypes, forceConsistentCasingInFileNames, isolatedModules, moduleDetection, noFallthroughCasesInSwitch (+11 more)

### Community 28 - "Performance Checklist"
Cohesion: 0.11
Nodes (18): API, Backend Checklist, Common Anti-Patterns, Core Web Vitals Targets, CSS, Database, Fonts, Frontend Checklist (+10 more)

### Community 29 - "ReOrder: Keep Your Regulars Ordering Direct"
Cohesion: 0.11
Nodes (17): Example 1: Vague Early-Stage Concept (Full 3-Phase Session), Example 2: Feature Idea Within an Existing Product (Codebase-Aware), Example 3: Process/Workflow Idea (Non-Product), Ideation Session Examples, Key Assumptions to Validate, MVP Scope, Not Doing (and Why), Open Questions (+9 more)

### Community 30 - "Interview Me"
Cohesion: 0.11
Nodes (17): Common Rationalizations, Example, Interaction with Other Skills, Interview Me, Loading Constraints, Output, Overview, Red Flags (+9 more)

### Community 31 - "Planning and Task Breakdown"
Cohesion: 0.11
Nodes (17): Common Rationalizations, Output Files, Overview, Parallelization Opportunities, Plan Document Template, Planning and Task Breakdown, Red Flags, See Also (+9 more)

### Community 32 - "Accessibility Checklist"
Cohesion: 0.12
Nodes (16): Accessibility Checklist, Accessible Lists, ARIA Roles, Buttons vs. Links, Common Anti-Patterns, Common HTML Patterns, Content, Essential Checks (+8 more)

### Community 33 - "Web Performance Auditor"
Cohesion: 0.12
Nodes (15): 1. Core Web Vitals, 2. Loading, 3. Rendering / JavaScript, 4. Network, Composition, Deep mode (activated when tool artifacts or live measurement are available), Metric-Honesty Rule, Operating Modes (+7 more)

### Community 34 - "Security Checklist"
Cohesion: 0.12
Nodes (15): AI / LLM Security, Authentication, Authorization, CORS Configuration, Data Protection, Dependency Security, Error Handling, Input Validation (+7 more)

### Community 35 - "Doubt-Driven Development"
Cohesion: 0.12
Nodes (15): Common Rationalizations, Cross-model escalation, Doubt-Driven Development, Interaction with Other Skills, Loading Constraints, Overview, Red Flags, Step 1: CLAIM — Surface what stands (+7 more)

### Community 36 - "Idea Refine"
Cohesion: 0.13
Nodes (14): Anti-patterns to Avoid, Detailed Instructions, How It Works, Idea Refine, Output, Phase 1: Understand & Expand (Divergent), Phase 2: Evaluate & Converge, Phase 3: Sharpen & Ship (+6 more)

### Community 37 - "Process"
Cohesion: 0.13
Nodes (14): 1. Define "working" before instrumenting, 2. Pick the right signal for each question, 3. Structured logging, 4. Metrics, 5. Distributed tracing, 6. Alerting, 7. Verify the telemetry itself, Common Rationalizations (+6 more)

### Community 38 - "Using Agent Skills"
Cohesion: 0.13
Nodes (14): 1. Surface Assumptions, 2. Manage Confusion Actively, 3. Push Back When Warranted, 4. Enforce Simplicity, 5. Maintain Scope Discipline, 6. Verify, Don't Assume, Core Operating Behaviors, Failure Modes to Avoid (+6 more)

### Community 39 - "Testing Patterns Reference"
Cohesion: 0.14
Nodes (13): API / Integration Testing, Common Assertions, E2E Testing (Playwright), Mock at Boundaries Only, Mock Functions, Mock Modules, Mocking Patterns, React/Component Testing (+5 more)

### Community 40 - "Review Scope"
Cohesion: 0.15
Nodes (12): 1. Input Handling, 2. Authentication & Authorization, 3. Data Protection, 4. Infrastructure, 5. Third-Party Integrations, 6. AI / LLM Features (if present), Composition, Output Format (+4 more)

### Community 41 - "Spec-Driven Development"
Cohesion: 0.15
Nodes (12): Common Rationalizations, Keeping the Spec Alive, Overview, Phase 1: Specify, Phase 2: Plan, Phase 3: Tasks, Phase 4: Implement, Red Flags (+4 more)

### Community 42 - "Task List"
Cohesion: 0.15
Nodes (12): Architecture Decisions, Checkpoint: Engine, Checkpoint: Parser, Checkpoint: V1 Complete, Implementation Plan: RUNG Visualyzer V1, Open Questions, Overview, Phase 1: Foundation (+4 more)

### Community 43 - "Review Framework"
Cohesion: 0.17
Nodes (11): 1. Correctness, 2. Readability, 3. Architecture, 4. Security, 5. Performance, Composition, Output Format, Review Framework (+3 more)

### Community 44 - "Refinement & Evaluation Criteria"
Cohesion: 0.17
Nodes (11): 1. User Value, 2. Feasibility, 3. Differentiation, Assumption Audit, Core Evaluation Dimensions, Decision Framework, Might Be True (Nice to Have), Must Be True (Dealbreakers) (+3 more)

### Community 45 - "Source-Driven Development"
Cohesion: 0.17
Nodes (11): Common Rationalizations, Overview, Red Flags, Source-Driven Development, Step 1: Detect Stack and Versions, Step 2: Fetch Official Documentation, Step 3: Implement Following Documented Patterns, Step 4: Cite Your Sources (+3 more)

### Community 46 - "Approach"
Cohesion: 0.18
Nodes (10): 1. Analyze Before Writing, 2. Test at the Right Level, 3. Follow the Prove-It Pattern for Bugs, 4. Write Descriptive Tests, 5. Cover These Scenarios, Approach, Composition, Output Format (+2 more)

### Community 47 - "The Standing Checklist"
Cohesion: 0.18
Nodes (10): Correctness, Definition of Done, Definition of Done vs. Acceptance Criteria, Documentation, How to Apply, Integration, Quality, Red Flags (+2 more)

### Community 48 - "Observability Checklist"
Cohesion: 0.18
Nodes (10): Alerting, Dashboards, Distributed Tracing, Metrics, Observability Checklist, On-Call Questions (Start Here), Pre-Launch Gate, Structured Logging (+2 more)

### Community 49 - "package.json"
Cohesion: 0.20
Nodes (9): devDependencies, dependency-cruiser, vitest, dependency-cruiser, private, scripts, test, test:watch (+1 more)

### Community 50 - "graphify reference: extra exports and benchmark"
Cohesion: 0.22
Nodes (8): graphify reference: extra exports and benchmark, Step 6b - Wiki (only if --wiki flag), Step 7 - Neo4j export (only if --neo4j or --neo4j-push flag), Step 7a - FalkorDB export (only if --falkordb or --falkordb-push flag), Step 7b - SVG export (only if --svg flag), Step 7c - GraphML export (only if --graphml flag), Step 7d - MCP server (only if --mcp flag), Step 8 - Token reduction benchmark (only if total_words > 5000)

### Community 51 - "Ideation Frameworks Reference"
Cohesion: 0.22
Nodes (8): Analogous Inspiration, Constraint-Based Ideation, First Principles Thinking, How Might We (HMW), Ideation Frameworks Reference, Jobs to Be Done (JTBD), Pre-mortem, SCAMPER

### Community 52 - "sdd-cache.js"
Cohesion: 0.29
Nodes (7): CACHE_DIR, CLIENTS_DIR, __dirname, hasDeps(), POST_SCRIPT, PRE_SCRIPT, SddCache()

### Community 53 - "simplify-ignore.js"
Cohesion: 0.48
Nodes (6): blockHash(), CACHE_DIR, expandFile(), fid(), filterFile(), SimplifyIgnore()

### Community 54 - "graphify reference: query, path, explain"
Cohesion: 0.33
Nodes (5): For /graphify explain, For /graphify path, graphify reference: query, path, explain, Step 0 — Constrained query expansion (REQUIRED before traversal), Step 1 — Traversal

### Community 55 - "ship.md"
Cohesion: 0.40
Nodes (4): Phase A — Parallel fan-out, Phase B — Merge in main context, Phase C — Decision and rollback, Rules

### Community 57 - "AGENTS.md"
Cohesion: 0.50
Nodes (3): graphify, guardrails, testing

### Community 58 - "dependencies"
Cohesion: 0.50
Nodes (3): @opencode-ai/plugin, dependencies, @opencode-ai/plugin

### Community 59 - "build.md"
Cohesion: 0.50
Nodes (3): Autonomous: the whole plan (`/build auto`), Default: one task, Modes

### Community 60 - "webperf.md"
Cohesion: 0.50
Nodes (3): Determine the mode, Output, Run the audit

### Community 62 - "graphify reference: add a URL and watch a folder"
Cohesion: 0.50
Nodes (3): For /graphify add, For --watch, graphify reference: add a URL and watch a folder

### Community 63 - "graphify reference: commit hook and native CLAUDE.md integration"
Cohesion: 0.50
Nodes (3): For git commit hook, For native CLAUDE.md integration, graphify reference: commit hook and native CLAUDE.md integration

### Community 64 - "graphify reference: incremental update and cluster-only"
Cohesion: 0.50
Nodes (3): For --cluster-only, For --update (incremental re-extraction), graphify reference: incremental update and cluster-only

## Knowledge Gaps
- **710 isolated node(s):** `$schema`, `@opencode-ai/plugin`, `__dirname`, `CLIENTS_DIR`, `CACHE_DIR` (+705 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `parse_ladder()` connect `parse_ladder` to `lib.rs`, `ParseError`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Why does `Network` connect `lib.rs` to `ast.rs`, `parse_ladder`, `ParseError`, `lib.rs`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Why does `NetworkElement` connect `lib.rs` to `ast.rs`, `ParseError`, `lib.rs`?**
  _High betweenness centrality (0.006) - this node is a cross-community bridge._
- **Are the 54 inferred relationships involving `parse_ladder()` (e.g. with `show_all_networks()` and `gives_parallel_branches_separate_lanes()`) actually correct?**
  _`parse_ladder()` has 54 INFERRED edges - model-reasoned connections that need verification._
- **What connects `$schema`, `@opencode-ai/plugin`, `IMPORTANT: keep the reminder string free of backticks and $(...) constructs.` to the rest of the system?**
  _711 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `parse_ladder` be split into smaller, more focused modules?**
  _Cohesion score 0.06253652834599649 - nodes in this community are weakly interconnected._
- **Should `lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.14795918367346939 - nodes in this community are weakly interconnected._