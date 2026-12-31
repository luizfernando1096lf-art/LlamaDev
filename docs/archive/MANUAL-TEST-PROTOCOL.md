# Manual Test Protocol — Foundation Stabilization

**Date:** 2026-07-27  
**Sprint:** Foundation Stabilization  
**Phase:** 4 — Manual Validation

---

## Prerequisites

- LlamaDev.UI.exe built and runnable
- Config valid: `ServerHost=127.0.0.1`, `ServerPort=8555`, model configured
- Workspace path set: `C:\Users\RIG5\Documents\opencode\LlamaDev\projetos`

---

## Test Cases

### TC01: Open Application
1. Launch `LlamaDev.UI.exe`
2. **Expected:** Dashboard opens, status bar shows server offline (no llama-server running)
3. **Expected:** Window position/size restored from previous session
4. **Expected:** Correct page restored (currently "Agent" per appstate.json)

### TC02: Navigate All Tabs
1. Click each nav button: Dashboard, Chat, Agent, Workspace, Models, Server, Settings, Logs, Diagnostics, Advisor
2. **Expected:** Each page loads without error
3. **Expected:** No crash, no blank pages
4. **Expected:** Status bar updates on each page

### TC03: Chat — Send Message (Mock)
1. Navigate to Chat
2. **Expected:** Session restored from previous session (messages visible if any)
3. Type "Hello" and press Enter
4. **Expected:** If server offline → error message shown (not crash)
5. **Expected:** If server online → response received and displayed

### TC04: Chat — Clear History
1. In Chat, click "Clear"
2. Confirm the dialog
3. **Expected:** Messages cleared, empty state shown
4. **Expected:** New session ID created and persisted
5. Navigate away and back
6. **Expected:** Chat still empty (new session persisted)

### TC05: Tab Switching — Chat State
1. In Chat, type a message (don't send)
2. Navigate to Agent
3. Navigate back to Chat
4. **Expected:** The typed message is preserved (or input is fresh — acceptable)
5. **Expected:** Session ID preserved (no duplicate sessions created)

### TC06: Agent — Run Task (Mock)
1. Navigate to Agent
2. **Expected:** Task input visible, pipeline area empty
3. Type "Create a hello world file" and click "Run Task"
4. **Expected:** Pipeline steps appear with icons
5. **Expected:** If CLI available → mock pipeline runs, result shown
6. **Expected:** If CLI not available → error message shown

### TC07: Tab Switching — Agent State
1. After running an agent task, note the pipeline steps
2. Navigate to Chat
3. Navigate back to Agent
4. **Expected:** Pipeline steps preserved (restored from session)
5. **Expected:** Task text preserved

### TC08: Workspace — Open Project
1. Navigate to Workspace
2. **Expected:** Workspace path restored from config (if set)
3. Click "Open Project" and select a folder
4. **Expected:** File tree loads
5. Navigate away and back
6. **Expected:** Workspace path preserved

### TC09: Close and Reopen
1. Note the current page and session IDs
2. Close the application
3. Reopen `LlamaDev.UI.exe`
4. **Expected:** Opens on the same page
5. **Expected:** Same session IDs restored
6. Navigate to Chat — **Expected:** Previous session restored
7. Navigate to Agent — **Expected:** Previous session restored

### TC10: Settings — Config Persistence
1. Navigate to Settings
2. Note current model, server host/port
3. Change a setting (e.g., server port)
4. Click Save
5. Close and reopen app
6. Navigate to Settings
7. **Expected:** Changed setting persisted

---

## Automated Validation (no GUI required)

These have already been verified:

| Check | Status |
|-------|--------|
| `config.json` valid JSON | ✅ |
| `appstate.json` valid JSON | ✅ |
| `sessions/index.json` valid (31 sessions) | ✅ |
| Rust tests: 349/349 pass | ✅ |
| .NET build: 0 errors, 0 warnings | ✅ |
| No `unsafe` code | ✅ |
| No exposed secrets | ✅ |
| All `catch { }` blocks now log errors | ✅ |
| Dead code removed (SystemInfoService, etc.) | ✅ |
| Duplicates consolidated (FormatSize, BuildResult) | ✅ |

---

## Notes

- Manual tests TC01-TC10 require user execution with the running WPF application
- Mock mode (`--mock` flag) allows testing without a real llama-server
- Server must be running for Chat to work (TC03)
- CLI (`llamadev.exe`) must be built for Agent to work (TC06)
