# MVP Requirements

## Minimum Viable Product

The MVP is a Windows desktop application that provides AI-assisted code generation and editing using a local LLM.

## Core Requirements

### R1: Chat with Local LLM
- **Status:** Done (Phase 10, 18)
- User can send messages to a local LLM via llama.cpp
- Responses are displayed in a chat interface
- Token metrics and inference details are shown

### R2: Agent Code Generation
- **Status:** Done (Phase 12, 17)
- User can describe a task in natural language
- Agent plans the implementation (LLM-powered)
- Agent generates code changes (patches)
- Agent applies changes to workspace files
- Agent verifies changes compile (build)

### R3: Workspace Management
- **Status:** Done (Phase 10)
- User can browse workspace files in a tree view
- User can search/filter files
- Workspace is configurable in settings

### R4: Configuration
- **Status:** Done (Phase 10)
- Configuration wizard for first run
- Backend path, model selection, server settings
- llama.cpp parameter editor (100+ params)
- Model profiles (save/load/switch)

### R5: Session Persistence
- **Status:** Done (Phase 19, 20)
- Chat history is auto-saved
- Agent history is auto-saved
- Application state is restored on open
- Window position/size is restored

### R6: Debug Visibility
- **Status:** Done (Phase 13)
- Agent pipeline shows step-by-step progress
- Debug timeline with timing for each step
- Error details when steps fail

### R7: Server Management
- **Status:** Done (Phase 10)
- Start/stop/restart llama-server
- Real-time log viewing
- Health status monitoring

### R8: Diagnostics
- **Status:** Done (Phase 10)
- Hardware profiling (CPU, RAM, GPU)
- llama.cpp validation (7 checks)
- Configuration advisor with recommendations

## Non-Functional Requirements

### NFR1: Performance
- Chat response < 5s (depends on model/server)
- UI remains responsive during agent execution
- Memory usage < 500MB for UI

### NFR2: Reliability
- No crashes during normal operation
- Graceful error handling for all failure modes
- Session data never lost (auto-save on every message)

### NFR3: Usability
- Setup in < 5 minutes (configuration wizard)
- Full localization (English + Brazilian Portuguese)
- Intuitive navigation (sidebar + menu)

### NFR4: Testability
- 369 automated Rust tests
- Agent integration tests (10 mandatory)
- Definition of Done enforced

## Deferred Requirements (Post-MVP)

- Multi-turn agent loop (error recovery)
- Tool system (read_file, write_file, run_command)
- Memory module (session + project memory)
- Git integration (commit, diff, branch)
- Search module (semantic + keyword)
- Indexer module (AST parsing)
- Plugin system
