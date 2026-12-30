# Roadmap

## Current Priorities (Phase 20+)

1. **Recover Chat functionality** — Ensure Chat works end-to-end with local llama.cpp server
2. **Recover Agent functionality** — Ensure Agent pipeline works end-to-end with CLI
3. **Separate Chat and Agent** — Complete separation (done in Phase 18)
4. **Session persistence** — Auto-save/restore all state (done in Phase 19-20)
5. **Workspace Runtime** — Real-time file watching and workspace integration
6. **MVP Stabilization** — Bug fixes, edge cases, reliability

## Secondary Priorities

7. **Multi-turn Agent Loop** — Iterative error recovery, tool calling, self-correction
8. **Tool System** — read_file, write_file, run_command, search
9. **Memory Module** — Session + project memory (crate exists as stub)
10. **Git Integration** — Commit, diff, branch management (crate exists as stub)
11. **Search Module** — Semantic + keyword code search (crate exists as stub)
12. **Indexer Module** — AST parsing, symbol table (crate exists as stub)
13. **Plugin System** — Extensibility API

## Completed Phases

| Phase | Name | Status |
|-------|------|--------|
| 1 | Workspace Setup | Done |
| 2 | Core Contracts | Done |
| 3 | Context Engine | Done |
| 4 | Prompt Engine | Done |
| 5 | Patch Engine | Done |
| 6 | Agent Engine | Done |
| 7 | Build Engine | Done |
| 8 | Orchestrator | Done |
| 9 | Chat Module | Done |
| 10 | UI & Infrastructure | Done |
| 11 | Agent Core Stabilization | Done |
| 12 | MVP Freeze | Done |
| 13 | Agent Debug Mode | Done |
| 14 | Agent Test Suite | Done |
| 16 | Agent Integration Fix | Done |
| 17 | Agent Architecture Review | Done |
| 18 | Chat/Agent Separation | Done |
| 19 | Session Manager | Done |
| 20 | Complete Persistence | Done |
| 21 | Foundation Stabilization | Done |
| 22 | Open-Source Hardening (26/08) | Done — 67 findings, dark default, thinking, history, icon, workspace isolation, 369 tests |

## Open-Source Readiness (26/08)

- **Security:** 58 findings fechados + 9 residuais INFO — 0 crítico/alto remanescente
- **UI:** Dark default, Chat thinking recolhível, Agent history 50, ícone 1024/ICO, Workspace async, Agent disposed guards
- **Docs:** CHANGELOG 1.3.0, TODO/ROADMAP/PHASES atualizados, README com logo, AUDIT-REPORT 26/08
| 17 | Agent Sprint | Done |
| 18 | Chat/Agent Separation | Done |
| 19 | Session Manager | Done |
| 20 | Complete Persistence | Done |
| 21 | Agent Architecture Review | Done |
| 23 | Foundation Stabilization | Done |
| 24 | Resource Analysis & Leak Fixes | Done |

## Stub Crates (Not Yet Implemented)

| Crate | Purpose | Status |
|-------|---------|--------|
| llamadev-memory | Session/project memory | Stub |
| llamadev-git | Git operations | Stub |
| llamadev-search | Semantic search | Stub |
| llamadev-indexer | AST indexing | Stub |
