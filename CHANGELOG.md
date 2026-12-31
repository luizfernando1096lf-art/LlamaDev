# Changelog

All notable changes to LlamaDev are documented here.

## [Unreleased] - 2026-12-31 - Follow-up Audit Suggestions

### Added

- `ui/LlamaDev.UI.Core.Tests/` xUnit project (49 tests) covering `PathSafety.IsWithinDirectory`, `ProfileService` (validation, TOML round-trip, sanitization, `ProfileStore` CRUD), `ConfigService`, `CommandBuilder` (argument building, sanitization, filtering, preview quoting) and `ServerProcessService.ResolveModelPath`.
- `ui/LlamaDev.sln` with `LlamaDev.UI.Core`, `LlamaDev.UI`, `LlamaDev.UI.Core.Tests` and `StressTestTool`; CI now restores/builds the solution and runs the .NET tests.
- `AgentView` localization: 65 new `Agent_*` keys in `Strings.Designer.cs`, `Strings.en.cs` and `StringsPtBr.cs` (489 keys, all three files in sync); XAML labels, status/step messages, result summaries and error dialogs now come from `Strings`.
- `docs/archive/` with 9 historical reports and an index; README, PHASES and CONTRIBUTING point to the current docs and archive.

### Changed

- `ModelsView.LoadModels` now scans `*.gguf` files on a background thread (`Task.Run`) with a load-version guard so stale scans do not overwrite newer results.
- `ConfigService` accepts an internal config directory/file path for isolated tests; `ServerProcessService.ResolveModelPath` is internal with `InternalsVisibleTo` for the test project.
- `StressTestTool` takes the `LlamaDev.UI.exe` path from its first argument or `LLAMADEV_UI_EXE` instead of a hardcoded local path.
- Dependabot NuGet config watches all .NET project directories under `ui/`.

### Removed

- Unused Rust crate dependencies removed across 19 crates (51 dependency entries, e.g. `anyhow` from `llamadev-permission` and `llamadev-build`); `Cargo.lock` updated, `cargo clippy --workspace --all-targets -- -D warnings` is clean and all 382 workspace tests pass.
- Unused XAML brushes `InputBorderBrush`, `SeparatorBrush` and `ToolbarBackground` removed from `App.xaml`, `Themes/Dark.xaml` and `Themes/Light.xaml` (`ErrorLight` and `NavButtonActive` are in use and kept).

## [Unreleased] - 2026-12-30 - Full Audit & GitHub Readiness

### Fixed — Rust

- **CLI mock**: `create` now emits a well-formed multi-line patch and `modify` emits a consistent `@@ -1,1 +1,1 @@` hunk header; `modify` is recognized by the mock router; argument parser handles missing values; non-zero exit code on errors.
- **Patch applicator/validator**: relative paths are resolved against `workspace_root` (including `Validate`), non-file targets and non-UTF-8 files fail validation cleanly instead of panicking; revert temp files are cleaned on error and backup writes fall back to direct write with a combined error.
- **Patch parser**: `MAX_TEXT` truncation respects UTF-8 char boundaries; `strip_prefix(' ')` cleanup.
- **Context gatherer**: removed `panic!` on unreadable metadata (now logged with `tracing::warn!`) and deduplicated metadata entries.
- **Connector client**: HTTP error body truncation is char-safe; `save_to_file` is atomic with `.tmp` cleanup on failure and skips empty parent directories.
- **Debug redaction**: `common/src/debug.rs` redaction cleanup.
- **Orchestrator/build tests**: use `cargo check --release` instead of `cargo build --release` when only build success is asserted.
- **Clippy**: workspace is clean under `cargo clippy --workspace --all-targets`; code formatted with `cargo fmt --all`.

### Fixed — WPF UI

- **Path containment**: new `PathSafety.IsWithinDirectory` helper (relative-path based) replaces `StartsWith` prefix checks in `ServerProcessService`, `LlamaCppValidator`, `HardwareProfiler`, `SessionService` and `CommandBuilder` (prevents sibling-prefix bypass such as `C:\ModelsEvil`).
- **Server process**: CUDA VRAM probe runs once off the UI thread (`Lazy<Task<int?>>`) without blocking `Start()`; `nvidia-smi`, `wmic` and command runners read stdout asynchronously before waiting, preventing pipe deadlocks.
- **HTTP**: `HttpResponseMessage` instances are disposed (`LlamaCppValidator.CheckApiAsync`, `DashboardView`, `ChatView`, `SettingsView`); Dashboard validates host/port before probing; Test Connection validates host/port.
- **Theme**: default theme is consistently **Dark** across `AppConfig`, `ThemeManager`, `ThemeData` and the configuration wizard.
- **Profiles**: TOML parser validates profile names, clamps port to `1..65535`, strips inline comments safely, unescapes strings in a single pass, escapes new control chars (`\r`, `\n`, `\t`), escapes `Active`, and drops dangling `Active` references on load/save; `ProfileStore.Create/Edit/Duplicate` enforce valid names.
- **Atomic writes**: temp files are cleaned up in `finally` in `ConfigService`, `ProfileService`, `ThemeManager`, `HardwareProfiler`, `AppPersistenceService` and `LocalizationService` (which now writes atomically too).
- **App/MainWindow**: About dialog and diagnostics use the real assembly version instead of hardcoded `0.1.0-dev`; `IncrementMessageCount` uses `Interlocked.Increment`; `OnClosing` checks the currently displayed `AgentView` instead of instantiating one; `RefreshLocalization` no longer re-navigates (and recreates) the current page; unhandled-exception dialog omits empty inner exception text.
- **Views**: `ServerView` re-subscribes on `OnLoaded` (was unsubscribing permanently on `OnUnloaded`); `LogsView` no longer double-subscribes `EntriesChanged`; `AgentView` keeps its `Loaded`/`Unloaded` handlers (fixes dead timers after navigating away and back), re-subscribes cleanly, and no longer hangs on cancellation waiting for stderr; `ChatView` fixes a `NullReferenceException` on cancel during navigation and disposes its generation CTS; `DashboardView` and `ConfigurationAdvisorView` run hardware collection off the UI thread; `ModelsView` stops the file watcher when unloaded and restarts it on reload; `WorkspaceView` awaits nothing unobserved (CS4014).

### Added — Repository / GitHub readiness

- `LICENSE` (MIT), `.gitignore`, `.gitattributes`, `.editorconfig`.
- `.github/workflows/ci.yml` (Rust fmt/clippy/test and .NET Release build on `windows-latest`), `.github/dependabot.yml`.
- Issue templates (`bug_report.yml`, `feature_request.yml`, `config.yml`) and `PULL_REQUEST_TEMPLATE.md`.
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `SUPPORT.md`.
- `docs/AUDIT-REPORT-2026-12-30.md` with the audit scope, fixes, and out-of-scope suggestions.

### Changed

- Versions aligned to **1.3.0** across the Cargo workspace, WPF projects and changelog; workspace declares `rust-version = "1.91"` (inherited by all crates), and unused entries were removed from `[workspace.dependencies]` so `cargo clippy -- -D warnings` stays clean on newer toolchains.
- README badges (CI, license, Rust, .NET, version) and grouped Dependabot updates (minor/patch grouped per ecosystem; majors stay individual PRs).
- Repository published publicly with MIT license, secret scanning/push protection, Dependabot alerts and security updates enabled.
- README updated: 20 crates, 382 tests, Rust CLI build step, contribution/security links.
- TODO updated with the 30/12 audit; mojibake fixed in `llamadev-permission/Cargo.toml`.

## [1.3.0] - 2026-08-26 - Open-Source Hardening

### Security — 58 findings closed + 9 residuais

- **Workspace isolation** (`workspace`, `patch` applicator/validator/reverter): `validate_within_workspace` com `canonicalize` + `split_existing_prefix` + `ensure_no_symlink`, rejeita `..`/`.`, `file_name` vazio, `read_file` com symlink/size 10 MiB, `write_file` atômico `.llamadev.tmp.<hash>` + `sync_all` + `0o600`, `create_new` TOCTOU, hash backup `_<hash>.bak`, `apply_hunk` `old_start>=1` + `checked_add`
- **SessionService**: `IsValidSessionId` em `Load*`, `GetSessionPath` `GetFullPath` + `StartsWith(SessionsDir)`, `ListSessions` `lock` + 5 MiB cap, `WriteAtomic` `.tmp.<Guid>` + `Move`, `UtcNow`, `Save*` `UtcNow`
- **ServerProcessService**: `ArgumentList.Add` (injeção), `host` regex `^[a-z0-9.-]+$` + `ValidatePort` 1-65535, `IsLocalHost` SSRF, `IsModelPathSafe` `GetFullPath` + `StartsWith(ModelsFolder)`, `lock(_processLock)`, `_probeClient` estático, `AppendLog` circular 500 linhas
- **LlamaCppValidator**: `CheckExecutable` `.exe` + `GetFileName`, `CheckVersion` `.exe` guard, `CheckModel` `GetFullPath` dentro `ModelsFolder`, `CheckApiAsync` `IsLocalHost` + regex + port 1-65535
- **LogService**: `lock` + cap 1000, `EscapeCsv` `'` prefix `@=+-` + `\r\n`→espaço
- **HardwareProfiler**: `ToJson` `JsonSerializer.Serialize`, `SaveToFile` `GetFullPath` dentro `%APPDATA%` + `.tmp.<Guid>` + `Move`, `lock(_cacheLock)`, `using reg`, `DriveInfo.GetDrives`, full paths `wbem\wmic.exe`/`nvidia-smi.exe`
- **Connector**: `ConnectorConfig::validate_base_url` (`http(s)://`, no `?#`, 2048), `load` 64KB cap, `save` atômico `.tmp` + `0o600`, `ping`/`complete` `trim_end_matches('/')` + 1024 trunc, `SseParser` `data:` sem espaço + concat `\n`, `accumulated` 1 MiB cap + `leftover_bytes` incremental UTF-8 + `flush`, `RetryPolicy` `checked_pow` + cap 30s + jitter
- **Prompt/Context/Permission/Chat**: `PromptAssembler` sanitize `===`→`==\u200B=` + `###` + `sanitize_path` 256, `Context` `break→continue` + `pinned` cap + `to_lowercase` + `strip_prefix panic!` + `retain max_file_size` + `tracing::warn`, `PermissionManager` sanitize `command` 500 + cap 1000 + `0o700`/`0o600` + `.tmp` + 5 MiB, `Chat` `max_messages 100` + 50k trunc + rollback otimista + `send_message_with_context` preservado
- **Infrastructure/Common**: `config_manager` 1 MiB + `starts_with` + `.tmp` + `0o600`, `event_bus` `unwrap_or_else(into_inner)` + `first_err` continue, `user_config` `endpoint` port handling + 5 MiB + `.tmp` + `0o600` + `validate` `http(s)://` + `?#`, `common/config` canonicalize `project_path` + 1 MiB + `.tmp` + `0o600` + `validate` `max_files 1..1000`/`max_tokens ≤100k`/`timeout ≤600s`/`plugin regex`, `types` `FilePath::join` sanitize + `try_join` + `TokenCount` `saturating_add`, `orchestrator` `lock poison` + `StdoutDebugSink`, `agent/pipeline` `permission_log_path` per workspace, `ConfigService` 1 MiB + regex, `AppPersistence` clamp + atomic + `UtcNow`, `NavigationService` `lock`, `MainWindow` `Interlocked`, `ModelsView` `Interlocked` timer, `ThemeManager` `ThrowIfNull` + 4KB + `.tmp`, `debug` redact `workspace_path`/`file_names`/`command`
- **Executor/Planner**: `validate_step` `found_target` + traversal `..` + `canonical.starts_with`, `FilePath::join` sanitize
- **ProfileStore/CommandBuilder/CLI**: `ProfileStore.Edit` `Active=profile.Name`, `CommandBuilder` regex `^--[a-z0-9\-]+$` + `!StartsWith("-")` + `GetFullPath` modelo, `CLI` `filename` `file_name()` + `..`/`/\\:` reject + `task` `replace("```","'''")` + `host` regex + `port` `u16` + `timeout` `exit(1)` + `current_dir().unwrap_or(".")` + `unknown` `exit(1)`

### Features — Dark + Thinking + History + Icon

- **Dark theme default** (`App.xaml` `WindowBackground #1A1A2E` `ContentBackground #16213E` `CardBackground #1E2A47`, 18 brushes, `Themes/Dark.xaml` completo + `Light.xaml` completo, `App.xaml.cs` `ThemeManager` `LoadSaved` + `Apply` + `DetectSystemTheme` registry)
- **Chat thinking** (`ChatView`): `ChatMessage` `ThinkingExpanded`/`IsThinkingStreaming`/`ThinkingContentVisibility`/`ThinkingChevron`/`ThinkingHeader`, `ThinkingBox` recolhível `WarningLight` + `Button Click=OnToggleThinking`, `GenerateResponseAsync` extrai `reasoning_content`/`reasoning`/`thought`/`thinking` + `<think>` tags, `IsThinkingStreaming` durante stream
- **Agent history** (`AgentView`): sidebar 280px `Histórico` + `Nova Tarefa` + `HistoryList` 50 sessões `OrderByDescending(UpdatedAt)`, `Title` fallback `LastTask`, `_currentTask` + `_isLoadingHistory`, `RefreshHistory`/`OnNewTask`/`OnHistorySelectionChanged`, `SaveSession` `Title` trunc 60, `UpdateUiState` desabilita `HistoryList`/`BtnNewTask` quando `_isRunning`
- **Ícone/Logo**: `ui/LlamaDev.UI/Assets/LlamaDev.png` 1024 + 512/256 + `LlamaDev.ico` 16-256, `LlamaDev.UI.csproj` `ApplicationIcon`/`Win32Icon`, `MainWindow` `Icon` + sidebar `ImageBrush` 36, `Dashboard` header 48, `README` `<img width=160>`, exe 188KB
- **WorkspaceView**: `LoadWorkspace` `async` `Task.Run` `EnumerateFiles(10k)` + `BuildTreeNode` `depth>64` + `Take(500)` + case-insensitive `IGNORED_DIRS`
- **AgentView**: `ArgumentList` + host regex + `stderr` `Task.Run` + `EndOfStream` removido + `WaitAsync(2s)` + `KillProcessTree`/`CancelExecution`/`ProcessDebugEvent` `ObjectDisposed` guards + `Dispatcher.HasShutdownStarted`
- **ChatView**: `GetBaseUrl` regex + port clamp, `GenerateResponseAsync` `linkedCts` timeout + `HttpClient Timeout.Infinite` + `Dispatcher.CheckAccess` + `liveMetricsTimer` stop em `OnUnloaded`
- **Verificação**: `cargo test --workspace` 369 passed, `dotnet build -c Release` 0 erros, `_release\LlamaDev-Test` 26/08

## [1.2.0] - 2026-07-27

### Foundation Stabilization

- **Audit:** Full codebase audit (20 crates, 47 .NET files)
- **Dead code removed:** SystemInfoService, ResetMessageCount, orphaned models, unused Tomlyn package
- **Error handling:** 16 empty catch blocks now log errors via LogService
- **Deduplication:** FormatSize consolidated, BuildResult name collision fixed
- **Tests:** 349 Rust tests pass, .NET builds clean
- **Persistence:** All session/config/state files validated
- **Resource analysis:** Fixed 13 issues (2 deadlocks, 1 timer leak, 1 event leak, 8 WPF object leaks, 1 UI freeze)
- **Deadlock fix:** LlamaCppValidator now uses async HTTP (was `.GetAwaiter().GetResult()`)
- **UI freeze fix:** MainWindow server check now runs HTTP on thread pool (was `.Result`)
- **Timer leak fix:** ServerView uptime timer stopped on unload
- **Event leak fix:** ServerView unsubscribes StatusChanged singleton event on unload
- **WPF object fix:** 25 static frozen brushes replace ~30 per-instance allocations across 7 views

## [1.1.0] - 2026-07-24

### Session Persistence Hardening

- **Problem:** Tab switching destroyed in-memory state; sessions not saved; WorkspaceView lost path; startup double-navigated
- **Fixes:**
  - Tab switching now passes active session IDs via pending restore mechanism
  - AgentView saves/restores pipeline state, task description, completed steps, errors
  - ChatView OnClear properly saves new session and reports ID
  - Both views write initial data file on CreateNewSession
  - WorkspaceView restores workspace path from config on load
  - Startup uses single NavigateTo with pre-set pending IDs (no double navigation)

### Agent Architecture Review

- **Problem:** Agent tab behaved like Chat (chat bubbles, no task-oriented UI)
- **Root cause:** AgentView used chat pattern instead of task pattern
- **Fix:** Complete restructure of AgentView to task-oriented architecture
- **Changes:**
  - Removed chat-like UI (messages list, bubbles, avatars)
  - Added task-oriented UI (task input, status panel, result display)
  - Added real-time pipeline step tracking with icons and colors
  - Added result summary (files modified, build status, total time)
  - Fixed mock response patterns to handle more task variations
  - Fixed mock file editing to read actual file content for valid patches
- **Test Results:** 5/5 mandatory scenarios PASS
  - TC01: Create file (HelloWorld.txt) — PASS
  - TC02: Create file in folder (src/models/User.cs) — PASS
  - TC03: Edit existing file (Calculator.cs) — PASS
  - TC04: Create file (App.cs) — PASS
  - TC05: Execute build — PASS
- 369 Rust tests passing, 0 warnings, .NET builds clean

### Files Modified
- `ui/LlamaDev.UI/Views/AgentView.xaml` — Complete restructure to task-oriented UI
- `ui/LlamaDev.UI/Views/AgentView.xaml.cs` — Task-oriented code-behind with pipeline tracking
- `crates/llamadev-cli/src/main.rs` — Improved mock patterns, file-aware editing

## [1.0.0] - 2026-07-24

### Complete Persistence

- **AppState model:** Page, window position/size, chat/agent session IDs, build state, agent state
- **AppPersistenceService:** Save/load AppState to `%APPDATA%/llamadev/appstate.json`
- **AgentSessionData enhanced:** Build, plan, current step, completed steps, last task, last error
- **MainWindow.Closing:** Saves full state (page, window, sessions) on close
- **MainWindow.Loaded:** Restores full state (page, window, sessions) on open — automatic, no dialog
- **ChatView/AgentView:** Report session IDs to MainWindow, check for pending restore on load
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.9.0] - 2026-07-24

### Session Manager

- **Models:** SessionData.cs — ChatSessionData, AgentSessionData, SessionIndexEntry, SessionMessage
- **Service:** SessionService.cs — save/load/list/delete sessions in `%APPDATA%/llamadev/sessions/`
- **ChatView integration:** Auto-save after each message, restore on load, new session on clear
- **AgentView integration:** Auto-save after each message, restore on load, new session on clear
- **MainWindow:** Accepts session ID/type, navigates to correct page and restores session
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.8.0] - 2026-07-24

### Chat/Agent Separation

- **Regression fixed:** Chat was using Orchestrator for every message
- **Chat (ChatView.xaml.cs):** Pure HTTP to llama.cpp, no Agent, no patches, no builds
  - Removed RunAgentAsync(), ProcessDebugEvent(), FormatAgentOutput()
  - Direct LLM conversation only
- **Agent (AgentView.xaml + .cs):** Separate view with full pipeline
  - Own session, history, state, UI
  - Calls CLI subprocess → Orchestrator 8-step pipeline
  - Debug timeline for pipeline visibility
- **Navigation:** Agent added to sidebar and menu (separate from Chat)
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.7.0] - 2026-07-24

### Agent Sprint — Full Pipeline Validation

- **Problem:** Mock CLI returned hardcoded patches regardless of workspace files
- **Fix:** Rewrote `mock_response()` to read workspace files and generate context-aware modifications
- **Features:** Workspace file scanning, content-aware patching, direct file write mode
- **5 mandatory tests ALL PASS via Orchestrator**
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.6.0] - 2026-07-24

### Agent Integration Fix

- **Root cause:** ChatView required non-empty WorkspacePath, config had none
- **Fix:** Changed condition to check CLI binary + message; falls back to app base dir
- **Validator fix:** Removed parent-dir check for Create
- **Applicator fix:** Create parent dirs before workspace validation
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.5.0] - 2026-07-24

### Agent Test Suite

- 10 mandatory integration test cases (mock LLM, no real server)
- TC01-TC10: create file, directory, modify, add function, fix error, build, validate
- Fresh temp workspace per test, no side effects
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.4.0] - 2026-07-24

### Agent Debug Mode

- DebugEvent types (StepStarted, StepCompleted, PlanParsed, BuildOutput, etc.)
- DebugSink trait with StdoutDebugSink and NoopDebugSink
- DebugEmitter for emitting events throughout orchestrator pipeline
- `--debug` CLI flag wired to StdoutDebugSink
- DebugTimelineView WPF panel with step tracking
- AgentView parses `__DEBUG__` lines from CLI stdout
- 369 Rust tests passing, 0 warnings, .NET builds clean

## [0.3.0] - 2026-07-23

### MVP Freeze — Chat becomes Agent

- Connected ChatView to Orchestrator via CLI process invocation
- All 10 agent steps verified connected
- 355 tests passing, 0 warnings
- 6 automated agent tests pass end-to-end
- Alpha release published

### Files Modified
- `ui/LlamaDev.UI.Core/Services/ConfigService.cs` — added WorkspacePath to AppConfig
- `ui/LlamaDev.UI/Views/ChatView.xaml.cs` — agent mode via CLI process invocation
- `ui/LlamaDev.UI/Views/SettingsView.xaml` — workspace path selector
- `ui/LlamaDev.UI/Views/SettingsView.xaml.cs` — workspace path load/save/browse

## [0.2.0] - 2026-07-23

### Agent Core Stabilization

- Integrated all modules into working pipeline
- Refactored orchestrator step 4 to delegate to ContextGatherer
- Refactored Pipeline to delegate to Orchestrator
- Connected CLI directly to Orchestrator
- 327 tests passing, 0 warnings
- 6 automated scenarios pass end-to-end

### Files Modified
- `crates/llamadev-orchestrator/src/lib.rs` — step 4 uses ContextGatherer
- `crates/llamadev-agent/src/pipeline.rs` — delegates to Orchestrator
- `crates/llamadev-cli/src/main.rs` — uses Orchestrator directly
- `crates/llamadev-patch/src/applicator.rs` — fixed apply_hunk for pure additions

## [0.1.0] - 2026-07-22

### Initial Implementation

- 19-crate Rust workspace
- WPF UI with 10 navigation pages
- Full i18n (English + Brazilian Portuguese)
- Orchestrator with 8-step pipeline
- Planner (LLM-powered)
- Executor (plan validation, task sequencing)
- Context Engine (file selection, budget, indexing)
- Prompt Builder (system prompts, compression, token estimation)
- Patch Engine (parser, validator, applicator, reverter)
- Build Runner (async process execution)
- Chat module (session management, context gathering)
- Hardware profiler + Configuration advisor
- llama.cpp validation (7 checks)
