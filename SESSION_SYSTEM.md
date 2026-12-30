# Session System

## Overview

LlamaDev persists all application state across sessions. When the program closes, everything is saved. When it opens, everything is restored automatically.

## Storage Location

All data is stored in `%APPDATA%/llamadev/`:

```
%APPDATA%/llamadev/
├── config.json          # App settings (model, workspace, server, etc.)
├── appstate.json        # Window state, current page, session IDs
├── theme.json           # Theme preference (Light/Dark/System)
├── language.json        # Language preference (en/pt-BR)
├── profiles.toml        # Model profiles
└── sessions/
    ├── index.json       # Session index (all sessions)
    ├── {id1}.json       # Chat session data
    ├── {id2}.json       # Agent session data
    └── ...
```

## Components

### ConfigService (`ConfigService.cs`)
- **Persists:** `AppConfig` to `config.json`
- **Fields:** IsConfigured, BackendPath, ModelsFolder, DefaultModel, ServerHost, ServerPort, Timeout, Theme, WorkspacePath, LlamaCppParams
- **Methods:** `Load()`, `Save()`, `Exists()`

### AppPersistenceService (`AppPersistenceService.cs`)
- **Persists:** `AppState` to `appstate.json`
- **Fields:** CurrentPage, WindowLeft/Top/Width/Height, WindowMaximized, LastChatSessionId, LastAgentSessionId, WorkspacePath, RecentFiles, LastBuild, AgentState
- **Methods:** `Load()`, `Save()`

### SessionService (`SessionService.cs`)
- **Persists:** Chat and Agent sessions to `sessions/` directory
- **Index:** `index.json` — lightweight list of all sessions
- **Session files:** `{sessionId}.json` — full session data
- **Methods:** `ListSessions()`, `GetLatestSession()`, `LoadChatSession()`, `LoadAgentSession()`, `SaveChatSession()`, `SaveAgentSession()`, `DeleteSession()`, `CreateNewSession()`

## Session Data Models

### ChatSessionData
```json
{
  "sessionId": "guid",
  "sessionType": "chat",
  "title": "",
  "createdAt": "2026-07-24T10:00:00",
  "updatedAt": "2026-07-24T10:05:00",
  "modelName": "model.gguf",
  "workspacePath": "/path/to/workspace",
  "serverHost": "127.0.0.1",
  "serverPort": 8080,
  "history": [
    { "role": "user", "content": "...", "timestamp": "10:00" },
    { "role": "assistant", "content": "...", "timestamp": "10:01" }
  ],
  "totalPromptTokens": 150,
  "totalCompletionTokens": 200,
  "totalTokens": 350,
  "requestCount": 5,
  "lastInspector": { ... },
  "messageCount": 10
}
```

### AgentSessionData
```json
{
  "sessionId": "guid",
  "sessionType": "agent",
  "title": "",
  "createdAt": "2026-07-24T10:00:00",
  "updatedAt": "2026-07-24T10:05:00",
  "modelName": "model.gguf",
  "workspacePath": "/path/to/workspace",
  "history": [
    { "role": "user", "content": "...", "timestamp": "10:00" },
    { "role": "agent", "content": "...", "timestamp": "10:01" }
  ],
  "messageCount": 10,
  "lastBuild": { "success": true, "output": "...", "targetProject": "...", "timestamp": "...", "durationMs": 1500 },
  "planText": "...",
  "currentStep": "patch",
  "stepNumber": 7,
  "completedSteps": ["workspace", "plan", "execute", "context", "prompt", "llm"],
  "lastTask": "Add Subtract method to Calculator.cs",
  "lastError": ""
}
```

## Lifecycle

### On Close (MainWindow.Closing)
1. `MainWindow.SaveState()` is called
2. Creates `AppState` with current page, window geometry, session IDs
3. `AppPersistenceService.Save()` writes to `appstate.json`
4. Chat/Agent views auto-save on each message (no action needed on close)

### On Open (MainWindow.Loaded)
1. `AppPersistenceService.Load()` reads `appstate.json`
2. Restores window position/size/maximized state
3. Navigates to saved page
4. Sets pending session ID for the target view
5. View checks `MainWindow.GetPendingChatSessionId()` / `GetPendingAgentSessionId()`
6. View calls `RestoreSession()` to load and display history

### Auto-Save (Chat/Agent Views)
- After each message: `SaveSession()` is called
- Saves full history, metrics, inspector data, build state
- Session ID is reported to MainWindow via `SetChatSessionId()` / `SetAgentSessionId()`

## Session Index

`index.json` maintains a lightweight list for quick lookup:

```json
[
  {
    "sessionId": "guid",
    "sessionType": "chat",
    "title": "New session",
    "createdAt": "...",
    "updatedAt": "...",
    "modelName": "model.gguf",
    "messageCount": 10
  }
]
```

## Clearing Sessions

When the user clicks "Clear" in Chat or Agent:
1. Confirmation dialog is shown
2. History is cleared
3. A new session ID is created via `CreateNewSession()`
4. Old session file remains on disk (not deleted)
