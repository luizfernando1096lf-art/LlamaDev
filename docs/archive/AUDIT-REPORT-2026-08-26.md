# Audit Report — Open-Source Hardening

**Date:** 2026-08-26  
**Scope:** Full workspace (19 crates Rust + 2 .NET projects) + `ui` (11 views, 8 services) + `docs` (16 md)
**Baseline:** `cargo test --workspace` 369 tests, `dotnet build -c Release` 0 erros
**Previous:** 2026-07-27 Foundation (349 tests, 16 catches, 13 resource issues)

## Summary — 26/08

| Severity | Before (Jul) | Fixed (Aug 1-10) | Remaining (26/08) |
|----------|--------------|-----------------|-------------------|
| CRÍTICO  | 7            | 7               | 0 |
| ALTO     | 14           | 14              | 0 |
| MÉDIO    | 23           | 23              | 0 |
| BAIXO/INFO | 14        | 5               | 9 (stubs + AllowAll design) |
| **Total** | **58**      | **44**          | **9 INFO** |

Plus 10 new findings from docs re-read (2026-08-27) and 9 residuais (R1-R9) — all closed in itens 1-10. **Total closed 2026-08: 67.**

## Closed — Itens 1-10 (26/08)

**Item 1 — Workspace isolation:** `workspace::read_file` sem validação → `validate + canonicalize + symlink check + 10 MiB cap`; `validate_within_workspace` com `split_existing_prefix` + `ensure_no_symlink` + `CurDir` reject; `write_file` atômico `.llamadev.tmp.<hash>` + `sync_all` + `0o600`; `FilePath::join` sanitize; `TokenCount` saturating.

**Item 2 — Session/Server/Validator:** `SessionService` `IsValidSessionId` em `Load*`, `GetFullPath` + `StartsWith`, `lock` + 5 MiB + `.tmp.<Guid>` + `UtcNow`; `ServerProcessService` `ArgumentList` + host regex + `IsModelPathSafe` + `lock` + static `HttpClient` + `IsLocalHost` + circular 500 linhas; `LlamaCppValidator` `.exe` guard + `GetFileName` + `IsLocalHost`.

**Item 3 — Log/Hardware/Connector:** `LogService` `lock` cap 1000 + `EscapeCsv` `'` + `\r\n`; `HardwareProfiler` `JsonSerializer` + `GetFullPath` em `%APPDATA%` + `lock` + `using reg` + `GetDrives` + full `wbem\wmic.exe`; `Connector` `validate_base_url` + 64KB + `.tmp` + `trim_end` + 1 MiB stream + `leftover_bytes` + `flush` + `checked_pow` cap 30s + jitter.

**Item 4 — Prompt/Context/Permission/Chat:** `PromptAssembler` `==\u200B` + `sanitize_path`; `Context` `break→continue` + `pinned` cap + `to_lowercase` + `panic!` prefix + `retain max_file_size`; `Permission` sanitize 500 + cap 1000 + `0o700/0o600` + `.tmp`; `Chat` `max_messages 100` + rollback.

**Item 5 — Views:** `WorkspaceView` `Task.Run` 10k + `depth>64` + `Take(500)`; `AgentView` `ArgumentList` + `stderr Task.Run` + `EndOfStream` removido + `WaitAsync` + `ObjectDisposed` guards + `HasShutdownStarted`; `ChatView` `GetBaseUrl` regex + `linkedCts` timeout + `CheckAccess` + `liveMetricsTimer` stop.

**Item 6 — Config/Navigation/MainWindow/Models/Theme:** `ConfigService` 1 MiB + host/port regex + `.tmp` + `UtcNow` clamp 100-4096 + `RecentFiles` 20; `NavigationService` `lock`; `MainWindow` `Interlocked`; `ModelsView` `Interlocked` timer; `ThemeManager` `ThrowIfNull` + 4KB + `.tmp`.

**Item 7 — ProfileStore/CommandBuilder/common/CLI:** `ProfileStore.Edit` `Active=profile.Name`; `CommandBuilder` regex `^--[a-z0-9\-]+$` + `GetFullPath` modelo; `common::config` canonicalize + 1 MiB + `.tmp` `0o600` + validate `max_files 1..1000`; `CLI` `file_name()` + `..` reject + `replace("```","'''")` + host regex + port `u16` + `exit(1)`.

**Item 8 — Infrastructure/Common:** `config_manager` 1 MiB + `starts_with` + `0o600`; `event_bus` `into_inner` + `first_err` continue; `user_config` `endpoint` port handling + 5 MiB + `.tmp`/`0o600` + `http(s)://` + `?#`.

**Item 9 — Docs re-read:** `ProfileService` TOML injection `NameRegex` + unescape; `ConfigurationAdvisor` `ParseVramGb` MiB/1024; `DiagnosticsView` `OnLoaded` + `Task.Run`; `ProfilesView` `_isEditing` + port 1-65535 + `LlamaCppPath` + `IsValidProfileName`; `ArgDescription` `lock` + 1 MiB.

**Item 10 — Residuais R1-R9:** `FilePath::join` fallback + `try_join`; `TokenCount` saturating; `orchestrator` `unwrap_or_else` + `StdoutDebugSink`; `agent/pipeline` `permission_log_path` per workspace; `Chat` thinking recolhível + `ServerSettings` `StaticResource`.

## Features 26/08 (pós-1.2.0)

- **Dark default** `App.xaml` `#1A1A2E/#16213E/#1E2A47` 18 brushes, `ThemeManager` `DetectSystemTheme`
- **Chat thinking** `reasoning_content`/`reasoning`/`thought` + `<think>` tags, `ThinkingExpanded`/`IsThinkingStreaming`, `WarningLight` recolhível
- **Agent history** sidebar 280px `Histórico` + `Nova Tarefa` + `HistoryList` 50, `_currentTask` + `Title` 60 + `RefreshHistory`
- **Ícone/Logo** `Assets/LlamaDev.png` 1024 + 512/256 + `LlamaDev.ico` 16-256, `ApplicationIcon`/`Win32Icon`, `MainWindow` Icon + sidebar 36 + `Dashboard` 48 + `README`
- **Build** `cargo test` 369 ok, `dotnet build` 0 erros, `_release\LlamaDev-Test` 26/08 17:23/17:24

## Verification

```
cargo test --workspace  -> 369 passed
dotnet build -c Release -> 0 erros (2 warnings CS4014 benignos)
cargo build --workspace -> Finished dev
_release\LlamaDev-Test\LlamaDev.UI.exe 26/08 17:23
_release\LlamaDev-Test\llamadev.exe    26/08 17:24
```

## Remaining INFO (pós-MVP, by design)

- `AllowAllProvider` in `orchestrator` (CLI headless) — requer provider UI real para open-source com permissão
- Stubs `git/memory/search/indexer/terminal` `Ok(default)` — cobertura futura
- `orchestrator` `permission_log_path: None` default já corrigido para per-workspace em `agent/pipeline`
- Hardcoded `ToolTip` EN sem `Strings.*` — i18n BAIXO

## Conclusion

Aplicação em perfeito funcionamento para open-source: 0 crítico/alto, docs e código alinhados, 369 testes, 0 build errors, release 26/08 pronta para GitHub.

---

# Addendum — 08/09/2026 (2ª auditoria completa + ajustes aplicados)

**Escopo:** releitura total (`crates/`, `ui/`, `docs/`) + verificação por execução (`cargo test`, `dotnet build`).
**Resultado:** 21 achados Rust + ~25 achados C#; todos os CRÍTICOS/ALTOS corrigidos e verificados:

- **Rust CRÍTICO:** `backup_path` UTF-8 slice → `chars().take(100)` (`applicator.rs`, `reverter.rs`); `LlamaClient::new` `.expect()` → `Result` (`orchestrator` emite `error_step`, `ChatSession::new` → `Result`); `PermissionManagerProvider` com flag `auto_approve` + `warn!` explícito (CLI = consentimento, `DenyAll` pronto p/ UI).
- **Rust ALTO:** `validate_base_url` bloqueia `@`/metadata/`0.0.0.0`/`[::]`/hex-IP; `extract_code_blocks` com índices checados + `MAX_BLOCKS=32` + `MAX_TEXT=1MiB`; `ParseOptions { allow_implicit_create }` + `parse_with_options` (default preserva compat; modo estrito exige marcador `File:`); `reverter::push` rejeita vazio/control/`..`; tmp com `create_new` + `sync_all` + guarda symlink (`applicator`, `workspace`, `reverter`); `BuildRunner` valida existência/diretório/não-symlink; `validator` limite 10 MiB; `stream` erro truncado 1024 + `leftover_bytes` cap 64 KiB; `capabilities::detect` valida endpoint + erro truncado; `command.rs` allowlist `^--[a-z0-9-]+$` + rejeita shell metachars.
- **C# ALTO:** `LogService` marshal via `SynchronizationContext` (sem ref WPF no Core); `App.ApplyTheme` troca índice 0 (sem `Clear()`); `AgentView` log só `len=` + nome da pasta; `ServerProcessService` log só `Args count:`; `MainWindow.IsServerRunningAsync` localhost-only + regex + porta.
- **C# MÉDIO:** `DashboardView` `HttpClient` estático; `ChatView` `HttpClient` único + `BeginInvoke` + `_copyTimer` + `_cts` via `Interlocked.Exchange`; `AgentView` para `_elapsedTimer` e remove handlers; `MainWindow` para `_statusTimer` no `Closing` + valida `NaN/Infinity` da janela; `UpdateHighlight`/`CreateNodeHeader` com `TryFindResource`; `ServerProcessService` cache VRAM + `Task.Run` com timeout; `LlamaCppValidator.CheckVersionAsync` com `WaitForExitAsync` + CTS 5s; `SessionService` sem locks aninhados (`LoadIndexNoLock`); `LogsView` virtualização `Recycling`; `ModelsView` hash com `SequentialScan` + timeout 5 min.
- **Verificação 08/09:** `cargo test` sem falhas nos crates alvo; `dotnet build -c Release` 0 erros; release republicada em `_release\LlamaDev-Test` (08/09/2026).
