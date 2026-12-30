# Architecture Report — Foundation Stabilization

**Date:** 2026-07-27  
**Version:** 1.2.0

---

## System Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    LlamaDev.UI (WPF)                     │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │Dashboard │ │  Chat    │ │  Agent   │ │Workspace │  │
│  │  View    │ │  View    │ │  View    │ │  View    │  │
│  └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘  │
│       │             │             │             │        │
│  ┌────┴─────────────┴─────────────┴─────────────┴────┐  │
│  │              Core Services Layer                   │  │
│  │  ConfigService | SessionService | LogService       │  │
│  │  AppPersistenceService | AppHelpers                │  │
│  └────────────────────────┬───────────────────────────┘  │
└───────────────────────────┼─────────────────────────────┘
                            │ IPC (CLI subprocess)
┌───────────────────────────┼─────────────────────────────┐
│              llamadev-cli (Binary)                       │
│  ┌────────────────────────┴───────────────────────────┐  │
│  │              Orchestrator (8-step pipeline)         │  │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐           │  │
│  │  │ Planner  │ │ Executor │ │ Connector│           │  │
│  │  │ (LLM)   │ │ (Tasks)  │ │ (HTTP)   │           │  │
│  │  └──────────┘ └──────────┘ └──────────┘           │  │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐           │  │
│  │  │ Context  │ │  Patch   │ │  Build   │           │  │
│  │  │ (Files)  │ │ (Apply)  │ │ (Compile)│           │  │
│  │  └──────────┘ └──────────┘ └──────────┘           │  │
│  └────────────────────────────────────────────────────┘  │
│                                                          │
│  ┌─────────────── Foundation ─────────────────────────┐  │
│  │ llamadev-common (types, traits, config, events)     │  │
│  └────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                            │
                    ┌───────┴───────┐
                    │  llama-server  │
                    │  (llama.cpp)   │
                    └───────────────┘
```

---

## 1. Crate Architecture

### Layer 1: Foundation
- **llamadev-common** (4,674 lines) — Types, traits, config, events, debug, server args
  - No internal dependencies
  - Used by 12 other crates
  - Single source of truth for shared types

### Layer 2: Core Services
| Crate | Lines | Purpose | Dependencies |
|-------|-------|---------|--------------|
| `llamadev-permission` | 607 | Risk assessment, allow/deny | common |
| `llamadev-workspace` | 380 | Filesystem abstraction | permission |
| `llamadev-connector` | 524 | OpenAI HTTP + SSE | (standalone) |
| `llamadev-prompt` | 633 | System prompts, compression | common |
| `llamadev-build` | 142 | Build runner | (standalone) |
| `llamadev-patch` | 1,677 | Diff parsing, apply, revert | permission |
| `llamadev-context` | 1,062 | File selection, budget, gather | common, workspace |
| `llamadev-infrastructure` | 166 | EventBus, ConfigManager | common |

### Layer 3: Pipeline
| Crate | Lines | Purpose | Dependencies |
|-------|-------|---------|--------------|
| `llamadev-planner` | 908 | LLM-powered task planning | common |
| `llamadev-executor` | 587 | Task sequencing, validation | planner |
| `llamadev-orchestrator` | 1,525 | 8-step pipeline orchestration | 8 crates |
| `llamadev-agent` | 355 | Agent pipeline wrapper | common, connector, orchestrator, patch, build |
| `llamadev-chat` | 337 | Chat session management | common, connector, context, prompt, workspace |

### Layer 4: Entry Points
| Crate | Lines | Purpose |
|-------|-------|---------|
| `llamadev-cli` | 245 | CLI binary, wires orchestrator |

### Stub Crates (not yet implemented)
| Crate | Lines | Status |
|-------|-------|--------|
| `llamadev-git` | 39 | All methods return `Ok(default)` |
| `llamadev-memory` | 58 | All methods return `Ok(default)` |
| `llamadev-search` | 52 | All methods return `Ok(default)` |
| `llamadev-indexer` | 68 | All methods return `Ok(default)` |
| `llamadev-terminal` | 46 | All methods return `Ok(default)` |

---

## 2. .NET Architecture

### Project Structure
```
LlamaDev.UI (WPF Application)
├── Views/           (11 views — code-behind pattern)
├── Converters/      (2 value converters)
└── Resources/       (styles, themes)

LlamaDev.UI.Core (Class Library)
├── Services/        (10 services)
├── Models/          (4 model classes)
├── Helpers/         (1 utility class — AppHelpers)
└── Localization/    (EN + PT-BR)
```

### Service Dependencies
```
App (static singletons)
├── ConfigService → config.json
├── LogService → in-memory log buffer
├── AppPersistenceService → appstate.json
├── SessionService → sessions/*.json
├── ThemeManager → theme.json
├── LocalizationService → language.json
└── ProfileService → profiles.toml
```

### View-Service Mapping
| View | Services Used |
|------|--------------|
| DashboardView | HardwareProfiler, ConfigService |
| ChatView | ConfigService, SessionService |
| AgentView | ConfigService, SessionService |
| WorkspaceView | ConfigService |
| ModelsView | ConfigService, HardwareProfiler |
| ServerView | ConfigService, ServerProcessService |
| SettingsView | ConfigService, LlamaParamCatalog |
| LogsView | LogService |
| DiagnosticsView | HardwareProfiler |
| ConfigurationAdvisorView | HardwareProfiler, ConfigService |

---

## 3. Data Flow

### Chat Flow
```
User Input → ChatView → HTTP POST → llama-server → Response → ChatView → Display
                                  ↓
                           SessionService (auto-save)
```

### Agent Flow
```
User Task → AgentView → CLI subprocess → llamadev.exe → Orchestrator
                                                      ↓
                                              8-step pipeline
                                                      ↓
                                              Debug events → AgentView (real-time)
                                                      ↓
                                              Result → AgentView → Display
                                  ↓
                           SessionService (auto-save)
```

### Persistence Flow
```
ConfigService ↔ config.json (appdata)
SessionService ↔ sessions/*.json (appdata)
AppPersistenceService ↔ appstate.json (appdata)
ThemeManager ↔ theme.json (appdata)
LocalizationService ↔ language.json (appdata)
```

---

## 4. Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| CLI subprocess for Agent | Isolates agent execution; crash-safe; mockable |
| Debug events via stdout JSON | Real-time pipeline visibility without IPC complexity |
| Session IDs as GUIDs | Unique, collision-free, no sequencing issues |
| Pending session IDs for tab switching | Handles WPF's view recreation on navigation |
| `LogService.Default` singleton | Allows Core services to log without referencing App |

---

## 5. Architecture Quality

| Aspect | Rating | Notes |
|--------|--------|-------|
| Separation of concerns | ⭐⭐⭐⭐ | Clear layer boundaries |
| Dependency direction | ⭐⭐⭐⭐⭐ | No circular dependencies |
| Extensibility | ⭐⭐⭐ | Stub crates provide extension points |
| Testability | ⭐⭐⭐ | Rust excellent; .NET limited by code-behind |
| Maintainability | ⭐⭐⭐⭐ | Clean code; some large classes |
| **Overall** | **⭐⭐⭐⭐** | **Solid foundation for growth** |
