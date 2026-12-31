# TODO

## Completed

### Infrastructure
- [x] 20-crate Rust workspace setup
- [x] WPF UI with 10 navigation pages
- [x] Full i18n (EN + PT-BR)
- [x] Config persistence (`%APPDATA%/llamadev/config.json`)
- [x] Theme persistence (`%APPDATA%/llamadev/theme.json`)
- [x] Language persistence (`%APPDATA%/llamadev/language.json`)
- [x] Profile persistence (`%APPDATA%/llamadev/profiles.toml`)

### Core Engine
- [x] Orchestrator 8-step pipeline
- [x] LLM-powered Planner
- [x] Executor (plan validation, task sequencing)
- [x] Context Engine (selector, budget, scorer, gatherer, index)
- [x] Prompt Builder (system, assembler, compressor, token estimator)
- [x] Patch Engine (parser, validator, applicator, reverter)
- [x] Build Runner (async process, error parser, fixer, detector)
- [x] Connector (OpenAI-compatible HTTP + SSE streaming)
- [x] Permission Manager (risk levels, allow/deny providers)
- [x] Workspace (filesystem abstraction, gitignore filtering)

### UI
- [x] Dashboard (health score, setup checklist, quick actions)
- [x] Chat (pure HTTP to llama.cpp, inference inspector, metrics)
- [x] Agent (CLI subprocess, debug timeline, pipeline visibility)
- [x] Workspace browser (file tree, search, file type icons)
- [x] Models manager (GGUF scanner, compatibility checker, SHA-256)
- [x] Server manager (start/stop/restart llama-server, live logs)
- [x] Server settings (100+ llama.cpp args, command builder, explain panel)
- [x] Settings (backend, model, workspace, llama.cpp params)
- [x] Logs (filterable, searchable, export CSV/TXT)
- [x] Diagnostics (hardware profile, llama.cpp validation)
- [x] Configuration Advisor (hardware analysis, recommendations)
- [x] Configuration Wizard (3-step first-run setup)
- [x] Profiles (CRUD for model profiles, TOML persistence)

### Agent
- [x] Agent Core Stabilization (integration, tests, docs)
- [x] MVP Freeze — Chat connected to Orchestrator
- [x] All 10 agent steps verified connected
- [x] 6 automated agent tests pass end-to-end
- [x] Alpha release published
- [x] Agent Debug Mode (DebugEvent, DebugSink, DebugTimeline)
- [x] Agent Test Suite (10 mandatory test cases)
- [x] Agent Integration Fix (workspace path, CLI mock)
- [x] Agent Sprint (workspace-aware mock, 5 mandatory tests)
- [x] Chat/Agent Separation (pure Chat, separate Agent view)
- [x] Agent Architecture Review (task-oriented UI, pipeline tracking, 5/5 tests)

### Persistence
- [x] Session Manager (auto-save/restore chat and agent sessions)
- [x] Complete Persistence (app state, window, page, sessions on close/open)
- [x] Session Persistence Hardening (tab switching, save on clear, workspace restore, startup fix)

### Foundation
- [x] Foundation Stabilization Sprint (audit, quality fixes, tests, docs)
- [x] Resource Analysis & Leak Fixes (deadlocks, timers, events, WPF objects)
- [x] Open-Source Hardening (26/08) — 67 findings (58 + 9 residuais) fechados: workspace isolation, SessionService traversal, ServerProcessService injection/SSRF, LogService/HardwareProfiler/Connector, Prompt/Context/Permission/Chat, Views, Config/AppPersistence/Navigation, ProfileStore/CommandBuilder/CLI, Infrastructure/Common, orchestrator debug, pipeline permission log, XAML hardcoded, debug redaction, executor/planner

### UI/UX — 26/08
- [x] Dark theme default (#0F3460/#4FC3F7, 18 brushes, Themes/Dark+Light, ThemeManager)
- [x] Chat thinking (reasoning_content + <think>, collapsible WarningLight, toggle)
- [x] Agent history (sidebar 280 + 50 sessões, Nova Tarefa, restore, _currentTask)
- [x] App icon/logo (1024/512/256 + ICO 16-256, sidebar 36 + Dashboard 48, README, exe 188KB)
- [x] WorkspaceView async (10k cap, depth 64, Take 500), Agent pipe deadlock + disposed guards, Chat timeout linked CTS

### Auditoria 08/09 — 2ª rodada completa (todos aplicados e verificados)
- [x] Rust CRÍTICO: backup UTF-8 `chars().take(100)`, `LlamaClient::new` → `Result`, permissão com `auto_approve` + `warn!`
- [x] Rust ALTO: SSRF `@`/metadata/hex-IP, parser `MAX_BLOCKS` + `ParseOptions`, reverter/tmp `create_new` + symlink guard, build `working_directory` jail, validator 10 MiB, stream/capabilities trunc + caps, command allowlist
- [x] C# ALTO: Log `SynchronizationContext`, tema sem `Clear()`, logs sem segredo, probe localhost-only
- [x] C# MÉDIO: HttpClient estático/único, `BeginInvoke`, timers/handlers, `TryFindResource`, VRAM cache, `CheckVersionAsync`, `LoadIndexNoLock`, virtualização Logs, hash com timeout

### Auditoria 30/12 — Revisão completa + preparação GitHub
- [x] Rust: correções em CLI mock, patch (applicator/validator/parser/reverter), context gatherer, connector client, debug e testes de build; `cargo fmt` + clippy limpo; 382 testes verdes
- [x] C#: `PathSafety` (path containment), probe de VRAM assíncrono, leitura de stdout sem deadlock, dispose de `HttpResponseMessage`, tema padrão Dark, TOML de profiles seguro, escrita atômica com limpeza de `.tmp`, versão real do app, eventos/timers das views, cancelamento do Agent/Chat, hardware fora da UI thread
- [x] GitHub: LICENSE MIT, `.gitignore`, `.gitattributes`, `.editorconfig`, CI (Rust + .NET), Dependabot, templates de issue/PR, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, SUPPORT
- [x] Versões alinhadas em 1.3.0; README/TODO/CHANGELOG e `docs/AUDIT-REPORT-2026-12-30.md` atualizados

### Auditoria 30/12 - Sugestões de acompanhamento (31/12)
- [x] Testes C# xUnit para `LlamaDev.UI.Core` (49 testes) e execução no CI
- [x] i18n do `AgentView` (65 chaves novas nos 3 arquivos `Strings`, 489 chaves sincronizadas)
- [x] `ModelsView.LoadModels`: varredura de `*.gguf` em `Task.Run` com guarda de versão
- [x] Chaves XAML não usadas removidas (`InputBorderBrush`, `SeparatorBrush`, `ToolbarBackground`); `ErrorLight` e `NavButtonActive` mantidas por estarem em uso
- [x] Relatórios históricos movidos para `docs/archive/` (9 arquivos + índice)
- [x] `ui/LlamaDev.sln` criada com UI, Core, testes e `StressTestTool`; CI compila a solução
- [x] Dependências Rust não usadas removidas em 19 crates (51 linhas)
- [ ] Workflow de release (`.github/workflows/release.yml`): adiar até definir empacotamento/assinatura

## Next

- [ ] Multi-turn agent loop (error recovery, self-correction)
- [ ] Tool system (read_file, write_file, run_command, search)
- [ ] Memory module (session + project memory)
- [ ] Git module (commit, diff, branch)
- [ ] Search module (semantic + keyword)
- [ ] Indexer module (AST parsing, symbol table)
- [ ] Plugin system
