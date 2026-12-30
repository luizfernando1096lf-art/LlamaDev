# Agent Architecture

## Overview

The Agent is an autonomous code generation and modification system. It takes a user task, plans the implementation, generates code changes, applies them to the workspace, and verifies the result compiles.

## Two Modes

### Chat Mode (ChatView)
- **Path:** `ui/LlamaDev.UI/Views/ChatView.xaml.cs`
- **Communication:** Direct HTTP to llama.cpp server (`/v1/chat/completions`)
- **Purpose:** Interactive conversation with a local LLM
- **No patches, no builds, no workspace modification**

### Agent Mode (AgentView)
- **Path:** `ui/LlamaDev.UI/Views/AgentView.xaml.cs`
- **Communication:** CLI subprocess (`llamadev.exe --task "..." --workspace "..." --debug --mock`)
- **Purpose:** Autonomous code generation and modification
- **UI:** Task-oriented (not chat-like)
- **Full pipeline:** plan → execute → context → prompt → LLM → patches → build

## Agent Pipeline (8 Steps)

```
User Task (objective description)
  ↓
1. Workspace    — Scan workspace files, build index
  ↓
2. Plan         — LLM generates JSON plan with tasks
  ↓
3. Execute      — Walk task list, apply patches per task
  ↓
4. Context      — Gather relevant files for context
  ↓
5. Prompt       — Assemble system + context + user prompt
  ↓
6. LLM          — Send to llama.cpp via Connector
  ↓
7. Patch        — Parse LLM response, extract patches
  ↓
8. Build        — Run build to verify changes compile
```

## Components

### Orchestrator (`llamadev-orchestrator`)
- **Role:** Central coordinator, implements `Agent` trait
- **Dependencies:** All subsystems (Planner, Executor, Context, Prompt, Connector, Patch, Build, Permission, Workspace)
- **Key method:** `execute()` — main pipeline execution

### Planner (`llamadev-planner`)
- **Role:** LLM-powered task decomposition
- **Input:** User task description
- **Output:** `Plan` with list of `Task` objects

### Executor (`llamadev-executor`)
- **Role:** Step-by-step plan execution
- **Input:** Plan with tasks
- **Output:** `ExecutionResult` with per-task status

### Context Engine (`llamadev-context`)
- **Role:** Gather relevant files from workspace
- **Pipeline:** Select → Score → Sort → Budget → Load

### Prompt Builder (`llamadev-prompt`)
- **Role:** Assemble final prompt for LLM
- **Components:** SystemPrompt, PromptAssembler, PromptCompressor, TokenEstimator

### Connector (`llamadev-connector`)
- **Role:** HTTP client for OpenAI-compatible APIs
- **Features:** SSE streaming, retry with backoff

### Patch Engine (`llamadev-patch`)
- **Role:** Parse, validate, apply, and revert code changes
- **Components:** PatchParser, PatchValidator, PatchApplicator, PatchReverter

### Build Engine (`llamadev-build`)
- **Role:** Execute build commands and parse errors
- **Components:** BuildRunner, BuildErrorParser, BuildDetector, BuildFixer

### Permission Manager (`llamadev-permission`)
- **Role:** Guard sensitive operations (file writes, network, shell)

### Workspace (`llamadev-workspace`)
- **Role:** Filesystem abstraction

## Debug Pipeline

When `--debug` flag is used:
1. `DebugEmitter` fires `DebugEvent` at each pipeline step
2. `StdoutDebugSink` writes `__DEBUG__{json}` lines to stdout
3. `AgentView` parses these lines from CLI stdout
4. Displays step progress in real-time UI

## Data Flow

```
User types task in AgentView
  → AgentView launches llamadev.exe subprocess
    → CLI parses args, builds Orchestrator
      → Orchestrator.execute() executes 8-step pipeline
        → Each step emits DebugEvent via DebugEmitter
  → AgentView reads stdout line by line
    → __DEBUG__ lines → ProcessDebugEvent → UpdateStep
    → Regular lines → stdoutBuilder → formatted output
  → AgentView displays result (files modified, build status, time)
```

## UI Architecture (AgentView)

The AgentView uses a task-oriented UI pattern:

```
┌─────────────────────────────────────────┐
│ Agent                                    │
│ Model: xxx | Workspace: xxx             │
├─────────────────────────────────────────┤
│ Task Description                        │
│ [Describe your task...]                 │
│ [Run Task]                              │
├─────────────────────────────────────────┤
│ Execution Status                        │
│ ● Step 1/8: Open Workspace    0ms      │
│ ● Step 2/8: Create Plan       0ms      │
│ ● Step 3/8: Execute Plan      0ms      │
│ ● Step 4/8: Build Context     0ms      │
│ ● Step 5/8: Build Prompt      0ms      │
│ ● Step 6/8: Call LLM          0ms      │
│ ● Step 7/8: Apply Patches     1ms      │
│ ● Step 8/8: Build             0ms      │
├─────────────────────────────────────────┤
│ Result                                  │
│ Files Modified: 1 files modified        │
│ Build: Skipped (no command)             │
│ Total time: 1.2s                        │
└─────────────────────────────────────────┘
```

## Session Persistence

Agent sessions are saved to `%APPDATA%/llamadev/sessions/`:
- `index.json` — list of all sessions
- `{sessionId}.json` — full session data (history, build, plan, steps)

## Test Results

### Mandatory Scenarios (5/5 PASS)

| # | Scenario | Result |
|---|----------|--------|
| 1 | Create file (HelloWorld.txt) | PASS |
| 2 | Create file in folder (src/models/User.cs) | PASS |
| 3 | Edit existing file (Calculator.cs) | PASS |
| 4 | Create file (App.cs) | PASS |
| 5 | Execute build | PASS |

### Test Statistics
- 349 Rust tests passing
- 0 warnings
- .NET builds clean

> **Stabilization note:** The agent architecture was fully audited and stabilized in Phase 23 (2026-07-27). Dead code removed (`SystemInfoService`, orphaned models), `BuildResult` name collision in `llamadev-build` fixed, and all 16 empty catch blocks replaced with proper error logging.
