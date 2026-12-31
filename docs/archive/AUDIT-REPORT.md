# Audit Report — 2026-08-26 (Open-Source Hardening) — Supersedes 2026-07-27

> **Novo relatório completo:** `docs/archive/AUDIT-REPORT-2026-08-26.md` — 26/08/2026, 0 crítico/alto, 67 achados fechados (58 + 9 residuais + 10 docs re-read), 369 testes, 0 build erros, release 26/08 pronta para GitHub.
>
> O conteúdo abaixo (2026-07-27) é mantido como histórico.

# Foundation Stabilization — Full Audit Report (2026-07-27 — Histórico)

---

## 1. Rust Workspace Summary

| Metric | Value |
|--------|-------|
| Total crates | 20 (19 libraries + 1 binary) |
| Total source lines | ~13,884 |
| Total `.rs` files | 84 |
| External dependencies | 14 workspace-level |
| TODO/FIXME/HACK/XXX | 0 |
| `todo!()` / `unimplemented!()` | 0 |
| `#[allow(dead_code)]` | 1 (test-only) |
| `unsafe` code | 0 |
| Exposed secrets | 0 |

### 1.1 Crate Inventory

| # | Crate | Lines | Files | Status |
|---|-------|-------|-------|--------|
| 1 | `llamadev-common` | 4,674 | 14 | **Core** — types, traits, config, events, debug |
| 2 | `llamadev-patch` | 1,677 | 4 | **Functional** — parser, validator, applicator, reverter |
| 3 | `llamadev-orchestrator` | 1,525 | 1+tests | **Functional** — 8-step pipeline, full integration |
| 4 | `llamadev-context` | 1,062 | 8 | **Partial** — selector, budget, sort, gatherer functional; scorer, truncator, diff_collector are stubs |
| 5 | `llamadev-planner` | 908 | 1 | **Functional** — LLM-powered planning |
| 6 | `llamadev-executor` | 587 | 1 | **Functional** — plan validation, task sequencing |
| 7 | `llamadev-permission` | 607 | 2 | **Functional** — risk levels, allow/deny |
| 8 | `llamadev-prompt` | 633 | 5 | **Functional** — system prompts, assembler, compressor, token estimator |
| 9 | `llamadev-connector` | 524 | 4 | **Functional** — OpenAI HTTP + SSE streaming |
| 10 | `llamadev-workspace` | 380 | 1 | **Functional** — filesystem abstraction |
| 11 | `llamadev-agent` | 355 | 3 | **Functional** — pipeline orchestration |
| 12 | `llamadev-chat` | 337 | 2 | **Functional** — session management |
| 13 | `llamadev-cli` | 245 | 1 | **Functional** — binary entry point |
| 14 | `llamadev-infrastructure` | 166 | 3 | **Partial** — EventBus + ConfigManager functional; Logger is stub |
| 15 | `llamadev-build` | 142 | 5 | **Partial** — runner functional; executor, detector, error_parser, fixer are stubs |
| 16 | `llamadev-indexer` | 68 | 5 | **Stub** — all methods return `Ok(default)` |
| 17 | `llamadev-memory` | 58 | 4 | **Stub** — all methods return `Ok(default)` |
| 18 | `llamadev-search` | 52 | 4 | **Stub** — all methods return `Ok(default)` |
| 19 | `llamadev-terminal` | 46 | 3 | **Stub** — all methods return `Ok(default)` |
| 20 | `llamadev-git` | 39 | 4 | **Stub** — all methods return `Ok(default)` |

### 1.2 Dependency Graph

```
llamadev-common (foundation — no internal deps)
    ├── llamadev-permission
    ├── llamadev-workspace → permission
    ├── llamadev-infrastructure → common
    ├── llamadev-connector (standalone)
    ├── llamadev-prompt → common
    ├── llamadev-context → common, workspace
    ├── llamadev-build (standalone)
    ├── llamadev-patch → permission
    ├── llamadev-planner → common
    ├── llamadev-executor → planner
    ├── llamadev-orchestrator → common, connector, patch, permission, planner, executor, prompt, workspace, build (8 deps)
    ├── llamadev-chat → common, connector, context, prompt, workspace
    └── llamadev-cli → common, connector, orchestrator
```

**Most depended upon:** `llamadev-common` (12 crates), `llamadev-connector` (4), `llamadev-workspace` (3)

### 1.3 Unused Dependencies (25 total)

| Crate | Unused Dependencies |
|-------|-------------------|
| `llamadev-connector` | `async-trait`, `tracing` |
| `llamadev-git` | `async-trait`, `tokio`, `tracing` |
| `llamadev-terminal` | `async-trait`, `tokio`, `tracing` |
| `llamadev-prompt` | `tokio`, `tracing` |
| `llamadev-build` | `async-trait`, `tracing` |
| `llamadev-memory` | `async-trait`, `tokio`, `tracing` |
| `llamadev-search` | `async-trait`, `tokio`, `tracing` |
| `llamadev-indexer` | `async-trait`, `tokio`, `tracing` |
| `llamadev-chat` | `tracing` |
| `llamadev-patch` | `async-trait`, `tokio`, `tracing` |

**Impact:** Unnecessary compile-time cost. Declared for future use but currently unused.

### 1.4 Duplications

| Duplication | Location | Issue |
|-------------|----------|-------|
| `BuildResult` (two shapes) | `build/src/runner.rs` vs `build/src/executor.rs` | Same name, different fields. `executor.rs` version is a stub. |
| `IGNORED_DIRS` lists | `workspace/src/lib.rs` (6 entries) vs `context/src/selector.rs` (11 entries) | Should be unified in `llamadev-common` |

### 1.5 Stub Crates (5 complete, 2 partial)

**Complete stubs (252 lines of dead scaffolding):**
- `llamadev-git` — 4 modules, all `Ok(default)`
- `llamadev-memory` — 4 modules, all `Ok(default)`
- `llamadev-search` — 4 modules, all `Ok(default)`
- `llamadev-indexer` — 5 modules, all `Ok(default)`
- `llamadev-terminal` — 3 modules, all `Ok(default)`

**Partial stubs:**
- `llamadev-build` — 4 of 5 modules are stubs (executor, detector, error_parser, fixer)
- `llamadev-context` — 3 of 8 modules are stubs (scorer, truncator, diff_collector)
- `llamadev-infrastructure` — Logger is stub

### 1.6 Hardcoded Values

| Location | Value | Issue |
|----------|-------|-------|
| `connector/src/client.rs:112` | `temperature: 0.7` | Hardcoded in every API call, not configurable |
| `connector/src/client.rs:87` | `.expect("Failed to create HTTP client")` | Panics instead of returning error |
| `cli/src/main.rs:149` | `.unwrap()` on `current_dir()` | Panics if cwd unavailable |
| `build/src/runner.rs` | Multiple `.unwrap()` calls | Production code should use `?` |
| Token limits | 4096, 8000, 8192 | Inconsistent across modules |

### 1.7 Security

| Issue | Severity | Location |
|-------|----------|----------|
| `.expect()` in production | LOW | `connector/src/client.rs:87`, `cli/src/main.rs:149` |
| `.unwrap()` in production | LOW | `build/src/runner.rs:53,79,95,106,109` |
| No `unsafe` code | ✅ | None found |
| No exposed secrets | ✅ | None found |

---

## 2. .NET UI Summary

| Metric | Value |
|--------|-------|
| Total `.cs` files | 47 |
| Total source lines | ~8,900 |
| NuGet packages | 1 (Tomlyn — unused) |
| TODO/FIXME/HACK/XXX | 0 |
| `NotImplementedException` | 0 |
| Empty `catch { }` blocks | 24 |

### 2.1 File Inventory

| Category | Files | Largest |
|----------|-------|---------|
| Views | 11 | `ModelsView` (787 lines), `SettingsView` (746 lines) |
| Services | 10 | `LlamaParamCatalog` (595 lines), `SessionService` (182 lines) |
| Models | 4 | `SessionData.cs` (65 lines), `AppState.cs` |
| Converters | 2 | Small |
| Other | 20+ | Localization, etc. |

### 2.2 Dead Code

| Item | Location | Issue |
|------|----------|-------|
| `SystemInfoService` | `SystemInfoService.cs` (133 lines) | Never referenced. All views use `HardwareProfiler`. |
| `ResetMessageCount()` | `MainWindow.xaml.cs:250` | Public method, never called. |
| `BuildStateData` / `AgentStateData` | `AppState.cs:27,36` | Defined but never instantiated. |

### 2.3 Duplications

| Duplication | Location | Issue |
|-------------|----------|-------|
| `RunWmic()` | `SystemInfoService.cs:107` vs `HardwareProfiler.cs:247` | Identical private method in two files. |
| `FormatSize()` | `DashboardView.xaml.cs:420` vs `ModelsView.xaml.cs:218` | Same logic in two files. |

### 2.4 Large Classes (> 200 lines)

| Class | Lines | Issue |
|-------|-------|-------|
| `ModelsView` | 787 | Multiple responsibilities |
| `SettingsView` | 746 | Multiple responsibilities |
| `LlamaParamCatalog` | 595 | Hardcoded inline data |
| `ChatView` | 546 | Complex UI logic |
| `AgentView` | 474 | Complex pipeline logic |
| `ServerView` | 425 | Process management + UI |
| `MainWindow` | 328 | Navigation + state |
| `SessionService` | 182 | Session CRUD |

### 2.5 Large Methods (> 50 lines)

| Method | Lines | Location |
|--------|-------|----------|
| `LlamaParamCatalog.GetAll()` | 543 | Inline data |
| `SettingsView.BuildConfig()` | ~80 | Config building |
| `AgentView.RunAgentAsync()` | ~100 | Pipeline execution |
| `ChatView.SendMessageAsync()` | ~100 | API communication |

### 2.6 Empty Catch Blocks (24 total)

| File | Count | Severity |
|------|-------|----------|
| `SessionService.cs` | 7 | HIGH — silent session data loss |
| `HardwareProfiler.cs` | 6 | MEDIUM — silent hardware detection failure |
| `ConfigService.cs` | 3 | HIGH — silent config corruption |
| `AppPersistenceService.cs` | 2 | HIGH — silent state loss |
| `ThemeManager.cs` | 2 | LOW — theme fallback |
| `SystemInfoService.cs` | 1 | MEDIUM (dead code anyway) |
| `LocalizationService.cs` | 2 | LOW — locale fallback |
| `AgentView.xaml.cs` | 1 | LOW — debug line parse |

### 2.7 Unused NuGet Package

| Package | Project | Issue |
|---------|---------|-------|
| `Tomlyn 0.19.0` | `LlamaDev.UI.Core` | Never imported. `ProfileService.cs` hand-rolls TOML parsing. |

### 2.8 Architectural Observations

| Pattern | Status |
|---------|--------|
| DI container | ❌ None — static singletons via `App` class |
| MVVM | ❌ None — all views use code-behind |
| Language subscription boilerplate | Repeated in 9+ views |
| Config loading boilerplate | Repeated in 5+ views |
| Navigation boilerplate | Repeated in 4+ views |

---

## 3. Test Infrastructure

### 3.1 Rust Tests

| Crate | Test Count | Status |
|-------|-----------|--------|
| `llamadev-orchestrator` | 105 | ✅ All pass |
| `llamadev-common` | 44 | ✅ All pass |
| `llamadev-context` | 37 | ✅ All pass |
| `llamadev-connector` | 30 | ✅ All pass |
| `llamadev-permission` | 23 | ✅ All pass |
| `llamadev-executor` | 19 | ✅ All pass |
| `llamadev-planner` | 18 | ✅ All pass |
| `llamadev-patch` | 16 | ✅ All pass |
| `llamadev-prompt` | 16 | ✅ All pass |
| `llamadev-workspace` | 15 | ✅ All pass |
| `llamadev-build` | 10 | ✅ All pass |
| `llamadev-agent` | 9 | ✅ All pass |
| `llamadev-chat` | 6 | ✅ All pass |
| Other crates | 1 | ✅ All pass |
| **Total** | **349** | **✅ 0 failures** |

### 3.2 .NET Tests

- No automated test suite exists for the WPF UI.
- All validation has been manual testing.

---

## 4. Key Findings Summary

### Critical (must fix)
1. **24 silent `catch { }` blocks** — data loss risk across sessions, config, persistence
2. **`SystemInfoService`** — 133 lines of dead code never referenced
3. **`Tomlyn` NuGet package** — unused dependency

### High (should fix)
4. **25 unused Cargo dependencies** — compile time waste
5. **`BuildResult` name collision** in `llamadev-build`
6. **`IGNORED_DIRS` duplication** between workspace and context crates
7. **Hardcoded `temperature: 0.7`** in connector
8. **`.expect()` / `.unwrap()` in production code** — panic risk

### Medium (nice to fix)
9. **5 complete stub crates** — 252 lines of dead scaffolding
10. **Partial stubs** in build, context, infrastructure
11. **Large classes** — ModelsView (787), SettingsView (746)
12. **Duplicated utility methods** — `RunWmic()`, `FormatSize()`

### Low (future improvement)
13. **No MVVM pattern** — code-behind throughout
14. **No DI container** — static singletons
15. **Boilerplate repetition** — language, config, navigation
16. **No .NET automated tests**
17. **Inconsistent token limits** — 4096, 8000, 8192
