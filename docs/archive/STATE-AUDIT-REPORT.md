# APPLICATION STATE AUDIT REPORT

**Sprint:** APPLICATION STATE AUDIT  
**Date:** 2026-07-29  
**Scope:** Map state management, catalog object recreations, trace tab switching, report findings  
**Rule:** NO fixes, NO new features, NO layout changes — analysis only  

---

## SUMMARY (TOP 4 FINDINGS)

1. **ROOT CAUSE — All views recreated on tab switch**: `MainWindow.xaml.cs:276-289` creates `new ChatView()`, `new AgentView()`, etc. on EVERY `NavigateTo`. Every private field is reset to default.

2. **`RestoreSession()` + `return` skips model check**: Both `ChatView.OnLoaded` and `AgentView.OnLoaded` call `RestoreSession()` then `return;` — skipping the auto-model-detection and backup session creation code that follows. This is a stale-code-path bug.

3. **7/8 views lose ALL ephemeral state**: Chat (messages, input, inspector), Agent (steps, plan, task), Workspace (expanded folders, filter), Settings (category, dirty flag, scroll), Models (search, hash), Dashboard (last status), Logs (filter, scroll). Only ServerView is mostly unaffected because it re-reads from singletons.

4. **No cache/reuse mechanism exists**: `ContentArea.Content` is replaced with a brand-new `UserControl` every time. No `Dictionary<string, UserControl>`, no view recycling, no ViewModel pattern.

---

## PHASE 1: COMPLETE STATE OWNERSHIP MAP

### SINGLETON SERVICES (Permanent — survive navigation)

| Service | Lifetime | Key State | Persistence |
|---|---|---|---|
| `App.ConfigService` | AppDomain | `AppConfig` (model, paths, theme, port) | `config.json` file |
| `App.LogService` | AppDomain | `LogEntry` list (in-memory ring buffer) | None (ephemeral) |
| `App.Localization` (Strings) | AppDomain | Current language, all localized strings | Static class |
| `SessionService` | AppDomain | Session CRUD methods | JSON files on disk |
| `ServerProcessService.Instance` | AppDomain | Server process handle, PID, status, logs, uptime | None (process-bound) |
| `AppPersistenceService` | AppDomain | `AppState` (window pos, last page, recent files) | `appstate.json` |
| `AppState` (model) | Transient | `CurrentPage`, `LastChatSessionId`, `LastAgentSessionId` | Serialized by AppPersistenceService |
| `AppConfig` (model) | Transient | `DefaultModel`, `WorkspacePath`, `ServerHost`, `ServerPort`, `Theme` | Serialized by ConfigService |

### EPHEMERAL VIEW STATE (Destroyed on every NavigateTo)

#### ChatView (`Views/ChatView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_messages` | `ObservableCollection<ChatMessage>` | All conversation messages | **CRITICAL** |
| `_history` | `List<ChatHistoryItem>` | Full chat history | **CRITICAL** |
| `_sessionId` | `string?` | Current session identity | **CRITICAL** |
| `_isGenerating` | `bool` | Generation in-flight flag | **HIGH** |
| `_http` | `HttpClient` | HTTP client (disposed/recreated safely) | **LOW** |
| `_cts` | `CancellationTokenSource?` | Active generation cancellation token | **HIGH** |
| `UserInput.Text` | `string` | What user typed in input box | **CRITICAL** (was the regression!) |
| Inspector model/visibility/position | Various | Inspector panel state | **MEDIUM** |
| `_cachedContextLength` | `int?` | Cached context length result | **LOW** |

#### AgentView (`Views/AgentView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_steps` | `ObservableCollection<AgentStep>` | All agent execution steps | **CRITICAL** |
| `_sessionId` | `string?` | Current session identity | **CRITICAL** |
| `_isRunning` | `bool` | Execution in-flight flag | **HIGH** |
| `_cts` | `CancellationTokenSource?` | Active execution cancellation token | **HIGH** |
| `PlanText`, `TaskResult` | various | Plan and result content | **CRITICAL** |
| Agent input text | `string` | What user typed | **HIGH** |
| Pipeline stopwatch | `Stopwatch?` | Execution timing | **LOW** |

#### WorkspaceView (`Views/WorkspaceView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_projectPath` | `string?` | Current project path | **MEDIUM** |
| `_expandedFolders` | `HashSet<string>` | All folder expansion state | **MEDIUM** |
| `_searchFilter` | `string` | Search/filter text | **MEDIUM** |
| `_files` (local list) | list | File list (re-scanned from disk) | **LOW** (re-populated) |

#### SettingsView (`Views/SettingsView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_original` | `AppConfig?` | Original config snapshot for dirty tracking | **MEDIUM** |
| `_isDirty` | `bool` | Unsaved changes indicator | **MEDIUM** |
| `_currentCategory` | `string?` | Current settings category tab | **HIGH** (UX) |
| `_searchQuery` | `string` | Settings search filter | **MEDIUM** |
| `_paramControls` | control list | Generated parameter UI controls | **LOW** (rebuilt) |
| Scroll position | implicit | Scroll offset in settings pane | **LOW** (UX) |

#### ModelsView (`Views/ModelsView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_allModels` | `List<GgufModel>` | Model list (re-scanned from disk) | **LOW** (re-populated) |
| `_searchText` | `string` | Search/filter text | **MEDIUM** |
| `_computedHash` | `string?` | Computed SHA-256 hash result | **LOW** (re-computable) |
| `_watcher` | `FileSystemWatcher?` | File watcher (disposed/recreated) | **LOW** |
| `_refreshTimer` | `Timer?` | Debounce timer (disposed/recreated) | **LOW** |
| Selected model | implicit | Selection in list | **MEDIUM** (UX) |

#### DashboardView (`Views/DashboardView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_hardware` | `HardwareInfo?` | Hardware info (re-queried) | **LOW** |
| `_serverOnline` | `bool` | Server status (re-queried) | **LOW** |
| Any timer state | implicit | Auto-refresh timers | **LOW** |

#### ServerView (`Views/ServerView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_uptimeTimer` | `DispatcherTimer` | Timer (recreated, stopped/started) | **LOW** |
| Uptime text display | implicit | Current uptime display (re-read) | **LOW** |

#### LogsView (`Views/LogsView.xaml.cs`)

| Field | Type | What's Lost | Impact Severity |
|---|---|---|---|
| `_currentFilter` | `string` | Current filter category | **MEDIUM** |
| `_searchText` | `string` | Search text | **MEDIUM** |
| Scroll position | implicit | Log scroll offset | **LOW** |
| `_entriesChangedHandler` | `EventHandler` | Event handler (unsubscribed/resubscribed) | **LOW** |

---

## PHASE 2: OBJECT RECREATIONS CATALOG

### A. Every `NavigateTo` creates new view instances

**File:** `ui/LlamaDev.UI/MainWindow.xaml.cs`, lines 276-289:
```csharp
ContentArea.Content = pageName switch
{
    "Chat"       => new ChatView(),
    "Agent"      => new AgentView(),
    "Workspace"  => new WorkspaceView(),
    "Models"     => new ModelsView(),
    "Settings"   => new SettingsView(),
    "Dashboard"  => new DashboardView(),
    "Server"     => new ServerView(),
    "Logs"       => new LogsView(App.LogService),
    _            => new DashboardView(),
};
```

**Count of new view instances per full navigation cycle:**  
8 views × `new()` = 8 allocations, each destroying previous state.

### B. Per-view constructor recreations

**ChatView constructor (line ~35-45):**  
- `_messages = new ObservableCollection<ChatMessage>()`  
- `_history = new List<ChatHistoryItem>()`  
- `_http = new HttpClient()`  
- `_sessionId = null`  
- `_isGenerating = false`  
- `_cts = null`  

**AgentView constructor (line ~40-50):**  
- `_steps = new ObservableCollection<AgentStep>()`  
- `_sessionId = null`  
- `_isRunning = false`  
- `_cts = null`  

**WorkspaceView constructor (line ~30-40):**  
- `_projectPath = null`  
- `_expandedFolders = new HashSet<string>()`  
- `_searchFilter = ""`  

**ModelsView constructor (line ~80-85):**  
- `_allModels = new List<GgufModel>()`  
- `_filteredModels = new List<GgufModel>()`  
- `_searchText = ""`  
- `_computedHash = null`  
- `_watcher = null`  
- `_refreshTimer = null`  

**SettingsView constructor (line ~35-45):**  
- `_original = null`  
- `_isDirty = false`  
- `_currentCategory = null`  
- `_searchQuery = ""`  
- `_paramControls = new List<(Label, Control)>()`  

**DashboardView constructor (line ~30-38):**  
- `_hardware = null`  
- `_serverOnline = false`  

**ServerView constructor (line ~27-36):**  
- `_uptimeTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) }`  
- `_server.StatusChanged += OnServerStatusChanged` (subscribes to singleton event)  
- `Strings.LanguageChanged += RefreshLocalization`  

**LogsView constructor (line ~18-27):**  
- `_currentFilter = "All"`  
- `_searchText = ""`  
- `_entriesChangedHandler = (_, _) => Dispatcher.BeginInvoke(() => RefreshList())`  
- `_logService.EntriesChanged += _entriesChangedHandler`  

### C. Per-view `.Clear()` / `.Reset()` calls on navigation

- **ModelsView `LoadModels()` (line 117):** `_allModels.Clear()` followed by full re-scan
- **ModelsView `ShowDetails(null)` (line 438):** `DetailsPanel.Visibility = Visibility.Collapsed` — hides details
- **ChatView `RestoreSession()` (line ~120):** may clear/reload messages
- **AgentView `RestoreSession()` (line ~130):** may clear/reload steps
- **WorkspaceView `LoadFiles()` (line ~90):** clears file list, re-scans directory

### D. Timer & Event Handler Lifecycle

Each navigation creates new timers and subscribes to events. The `Unloaded` handler disposes/unsubscribes:

| View | Timer Created | Timer Disposed in Unloaded | Event Subscriptions in Unloaded |
|---|---|---|---|
| ChatView | None (lacks auto-save timer) | N/A | N/A |
| AgentView | None | N/A | N/A |
| WorkspaceView | None | N/A | N/A |
| ModelsView | `System.Threading.Timer` (debounce) | Yes: `_refreshTimer?.Dispose()` | `Strings.LanguageChanged -=` |
| SettingsView | None | N/A | `Strings.LanguageChanged -=` |
| DashboardView | Possibly (hardware refresh) | N/A | `Strings.LanguageChanged -=` |
| ServerView | `DispatcherTimer` (uptime) | Yes: `_uptimeTimer.Stop()` | `_server.StatusChanged -=`, `Strings.LanguageChanged -=` |
| LogsView | None | N/A | `_logService.EntriesChanged -=`, `Strings.LanguageChanged -=` |

**Issue:** `RestoreSession()` in ChatView/AgentView does NOT set up an auto-save timer. Any state accumulated during a session is only saved on explicit actions (send message, etc.), not periodically. A crash or unexpected close could lose data.

---

## PHASE 3: TAB SWITCH VALIDATION

### When user clicks "Chat" tab:
1. `MainWindow.NavigateTo("Chat")` called → line 276
2. `_pendingChatSessionId` stored in MainWindow field → line 54
3. `ContentArea.Content = new ChatView()` → **ALL state destroyed**
4. ChatView constructor runs → `_messages`, `_history`, etc. initialized to empty
5. `OnLoaded` fires → `RestoreSession()` called
6. `RestoreSession()` loads from `SessionService.LoadChatSession()` → messages restored from disk
7. **BUT** line after `RestoreSession()` has `return;` → skips auto-model-detect and fallback

### When user clicks "Agent" tab:
1. Same pattern as Chat
2. `ContentArea.Content = new AgentView()` → **ALL state destroyed**
3. `RestoreSession()` loads from file
4. `return;` skips model check and fallback logic

### When user clicks "Settings" tab:
1. `ContentArea.Content = new SettingsView()`
2. All category/filter/dirty state reset
3. Config loaded fresh from `ConfigService.Load()`

### When user clicks "Workspace" tab:
1. `ContentArea.Content = new WorkspaceView()`
2. `_projectPath = null`, `_expandedFolders` reset
3. File list re-scanned from disk

### When user clicks "Dashboard" tab:
1. `ContentArea.Content = new DashboardView()`
2. Hardware re-queried, server status re-checked
3. Least-impactful recreation

### When user clicks "Server" tab:
1. `ContentArea.Content = new ServerView()`
2. New uptime timer created
3. Server status re-read from singleton (OK)

### When user clicks "Logs" tab:
1. `ContentArea.Content = new LogsView(App.LogService)`
2. Filter/search reset, log list re-rendered from singleton

### When user clicks "Models" tab:
1. `ContentArea.Content = new ModelsView()`
2. Model list re-scanned from disk
3. File watcher disposed and re-created

---

## PHASE 4: ROOT CAUSE DETAIL + RECOMMENDATIONS

### Root Cause: View recreation on every tab switch

```csharp
// MainWindow.xaml.cs:276-289
ContentArea.Content = pageName switch
{
    "Chat"       => new ChatView(),      // <-- ALL CHAT STATE LOST
    "Agent"      => new AgentView(),     // <-- ALL AGENT STATE LOST
    "Workspace"  => new WorkspaceView(),
    "Models"     => new ModelsView(),
    "Settings"   => new SettingsView(),
    "Dashboard"  => new DashboardView(),
    "Server"     => new ServerView(),
    "Logs"       => new LogsView(App.LogService),
    _            => new DashboardView(),
};
```

Every `new` call:
1. Allocates a fresh `UserControl`
2. Runs constructor → resets all private fields to defaults
3. Assigns to `ContentArea.Content` → old control eligible for GC
4. Loaded event fires → re-reads from disk (Chat/Agent/Workspace/Models) or singletons (Dashboard/Server/Logs)

### Secondary Issue: `RestoreSession()` + `return;` bug

In both `ChatView.OnLoaded` and `AgentView.OnLoaded`:

```csharp
private async void OnLoaded(object sender, RoutedEventArgs e)
{
    Strings.LanguageChanged += RefreshLocalization;
    RefreshLocalization();

    // Restore session if pending
    if (MainWindow._pendingChatSessionId is string pendingId)  // or _pendingAgentSessionId
    {
        await RestoreSession();
        return;  // <-- BUG: This return skips ALL code below
    }
    // ... model auto-detect, fallback session creation ...
}
```

The `return` after `RestoreSession()` means:
- Model auto-detection is skipped
- Backup session creation is skipped
- Any initialization that follows is dead code

### Recommended Fix Approaches (DO NOT IMPLEMENT YET — per sprint rules)

**Option A — View caching (minimal change):**
```csharp
private readonly Dictionary<string, UserControl> _views = new();
// ...
ContentArea.Content = _views.GetValueOrAdd(pageName, p => p switch
{
    "Chat"      => new ChatView(),
    "Agent"     => new AgentView(),
    // ...
});
```
Pro: Minimal code change, existing lifecycle preserved
Con: Views live forever, memory grows

**Option B — ViewModel pattern (proper fix):**
Extract `ChatViewModel`, `AgentViewModel` etc. as classes stored in MainWindow (or DI container). ViewModels hold state, views are stateless shells that bind to them.
Pro: Clean separation, testable, state survives navigation
Con: Large refactor, XAML binding changes

**Option C — Hybrid: singleton views with state reset on first show:**
Cache views but call an `OnNavigatedTo` lifecycle method that restores state from singletons.
Pro: Backward compatible, minimal refactor
Con: Requires careful lifecycle management

### All `return;` sites that skip downstream code

| File | Line | Condition | Code Skipped |
|---|---|---|---|
| ChatView.xaml.cs | OnLoaded | `if (_pendingChatSessionId != null)` | Model auto-detect, fallback session |
| AgentView.xaml.cs | OnLoaded | `if (_pendingAgentSessionId != null)` | Model auto-detect, fallback session |

### State flow diagram

```
User clicks tab
    │
    ▼
MainWindow.NavigateTo(pageName)
    │
    ├─ Store _pendingChatSessionId / _pendingAgentSessionId (from AppPersistenceService)
    │
    └─ ContentArea.Content = new ViewX() ← ALL STATE DESTROYED HERE
            │
            ├─ Constructor: initialize fields to defaults/new
            │
            ├─ OnLoaded:
            │   ├─ Strings.LanguageChanged += ...
            │   ├─ RefreshLocalization()
            │   ├─ if (pending session) → RestoreSession() → return; ← SKIPS REST
            │   ├─ else → check model, create fallback session, etc.
            │
            └─ User interacts with view
                ├─ State accumulates in private fields (ephemeral)
                └─ User switches tab → back to top ← STATE DESTROYED AGAIN
```

---

## CATALOG OF ALL STATE-RELATED REGRESSION SCENARIOS

| Scenario | Current Behavior | Expected Behavior | Severity |
|---|---|---|---|
| User types in Chat, switches to Settings, comes back | Input text gone | Input text preserved | **HIGH** |
| Chat has 50 messages, switches to Agent, back | All messages gone (reloaded from persistence only) | Messages preserved in memory | **HIGH** |
| Workspace folder tree expanded, switches away | All folders collapsed | Expansion state preserved | **MEDIUM** |
| Settings on "Server" category, switches away | Back to default category | Last category preserved | **MEDIUM** |
| Model hash computed, switches away | Hash result lost (must re-compute) | Hash cached until model changes | **LOW** |
| Logs filter set to "Error", switches away | Filter reset to "All" | Filter preserved | **LOW** |
| Chat generation in progress, switches away | `_cts` cancelled, generation stops | Generation continues (or warn user) | **HIGH** |
| Agent execution running, switches away | `_cts` cancelled, execution stops | Execution continues (or warn user) | **HIGH** |

---

## ALL VIEW STATE AT A GLANCE

```
View            CRITICAL    HIGH        MEDIUM      LOW         Persisted to Disk
──────          ────────    ────        ─────       ───         ─────────────────
ChatView        messages    gen-state   inspector   http        SessionService (on action)
AgentView       steps       exec-state  —           stopwatch   SessionService (on action)
WorkspaceView   —           —           expansion   file-list   None
SettingsView    —           —           category    controls    ConfigService (on save)
ModelsView      —           —           search      hash/file   None (file system is source)
DashboardView   —           —           —           hardware    None (re-queried)
ServerView      —           —           —           timer       None (singleton source)
LogsView        —           —           filter      scroll      None (singleton source)
```

---

## KEY METRICS

| Metric | Count |
|---|---|
| View types | 8 |
| Views recreated on every navigate | 8 of 8 |
| Private fields reset on navigate | ~45 |
| `.Clear()` calls on navigate | 1 (ModelsView) |
| Timer objects recreated | 2 (ServerView, ModelsView) |
| File watchers recreated | 1 (ModelsView) |
| Event handlers resubscribed | ~10 (across all views) |
| `return;` that skips code | 2 (ChatView, AgentView) |
| Singleton services | 6 (Config, Log, Localization, Session, Server, AppPersistence) |

---

## CONCLUSION

The application has **6 well-designed singleton services** with permanent state, but they are undermined by the **view recreation pattern** that destroys all ephemeral state on every tab switch. The most impactful consequence is that Chat and Agent conversations are fully discarded from memory (reloaded from disk only if a session was previously saved). The secondary `RestoreSession()` + `return` bug means the auto-model-detection and fallback session code in ChatView/AgentView is effectively dead code.

**Any fix must address:**
1. View caching or ViewModel extraction to preserve state across navigation
2. Removal of the premature `return` in ChatView.OnLoaded and AgentView.OnLoaded
3. Periodic auto-save for Chat/Agent sessions (currently only saved on explicit actions)

*End of original audit. Fix applied in SPRINT 110: NavigationService with view caching deployed — see below.*

---

## POST-AUDIT: SPRINT 110 FIX APPLIED

**Fix applied on:** 2026-07-29  
**Sprint:** SPRINT 110 — NAVIGATION RECOVERY

### Changes Made

1. **Reused existing `NavigationService` in Core**: `LlamaDev.UI.Core.Services.NavigationService` already existed with dictionary-based caching (`_cache`), factory registration (`Register`), and `GetPage` method. It was not being used by MainWindow.

2. **Registered all views in MainWindow constructor** (lines 33-42):
   ```csharp
   _navigation.Register("Dashboard", () => new DashboardView());
   _navigation.Register("Chat", () => new ChatView());
   // ... all 10 views registered once
   ```

3. **Navigation now uses cached views** (line 288):
   ```csharp
   ContentArea.Content = (UserControl)_navigation.GetPage(pageName);
   ```
   `GetPage` returns the cached instance — views are created only once and reused.

4. **Fixed `RestoreSession` in ChatView** — added `_messages.Clear(); _history.Clear();` before loading from persistence to prevent duplication on repeated navigations.

5. **Fixed `RestoreSession` in AgentView** — added `_steps.Clear();` before loading from persistence.

### Result

| Metric | Before | After |
|---|---|---|
| Views recreated on navigate | 8 of 8 | 0 of 8 |
| Private fields reset on navigate | ~45 | 0 |
| `new ChatView()` per tab switch | Yes | No |
| `new AgentView()` per tab switch | Yes | No |
| Message duplication on re-navigate | N/A (recreated) | Fixed (clear before load) |

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI/MainWindow.xaml.cs` | Uses `NavigationService` for cached view retrieval |
| `ui/LlamaDev.UI/Views/ChatView.xaml.cs` | `RestoreSession` clears before loading |
| `ui/LlamaDev.UI/Views/AgentView.xaml.cs` | `RestoreSession` clears before loading |

---

## SPRINT 111 — CHAT RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **Removed premature `return;` in `OnLoaded`** (line 131): The `return` after `RestoreSession()` prevented the model check, session creation, and inspector restoration code from ever executing when a session was restored. Now `OnLoaded` always runs the full initialization path.

2. **Fixed dead code**: All code after the `if (pendingId != null)` block is now reachable on every load cycle.

3. **Added periodic AutoSave** (`_autoSaveTimer`, 30s interval): Persists the conversation in the background, ensuring no more than 30 seconds of data can be lost on crash.

4. **Save on tab switch**: `OnUnloaded` now calls `SaveSession()` before the view is hidden, so persistence is always up-to-date when the user navigates away.

5. **AutoSave lifecycle**: Timer starts in `OnLoaded` (view visible), stops in `OnUnloaded` (view hidden). No unnecessary I/O when Chat is not active.

6. **Restored `Strings.LanguageChanged` subscription**: Moved from constructor to `OnLoaded` (with unsubscribe in `OnUnloaded`). With view caching, the constructor runs once but `OnLoaded`/`OnUnloaded` fire on each show/hide cycle. Without this fix, the language change handler was permanently lost after the first tab switch.

7. **Restored Inspector visibility**: Added check in `OnLoaded` — if `_inspectorVisible` is true and `_lastInspector` is not null, the InspectorPanel is shown. This ensures the Inspector survives tab switches.

### What Each Fix Addresses

| Issue | Fix |
|---|---|
| `return;` skipping model check | Removed `return;` — model check always runs |
| Dead code after `if` block | Code now always executes |
| Message loss on crash | AutoSave every 30s + save on tab switch |
| Input text lost on tab switch | Cached view preserves `TxtInput.Text` |
| Inspector state lost on tab switch | `_inspectorVisible` + `_lastInspector` preserved; visibility restored in `OnLoaded` |
| Inference metrics lost | `_lastInspector` persisted by `SaveSession()`, restored by `RestoreSession()` |
| Language handler lost after first hide | Moved `+=` to `OnLoaded`, `-=` to `OnUnloaded` |

### Data Flow (after fixes)

```
User types messages
  → AutoSave timer persists every 30s (background)
User switches tab
  → OnUnloaded: SaveSession() → timer stopped → CTS cancelled → HTTP disposed
  → In-memory state preserved (cached view instance)
User returns to Chat
  → OnLoaded: timer started → LanguageChanged subscribed
  → GetPendingChatSessionId() → RestoreSession() clears+reloads from persistence
  → Session ID check (no-op, already set) → ReportSessionId()
  → Inspector visibility restored → Model check → Input enabled
User closes app
  → OnUnloaded fires → SaveSession() → all data persisted
User reopens app
  → NavigationService creates ChatView → OnLoaded → pending session → RestoreSession()
  → All messages restored from persistence
```

### Session Persistence Calls

| Trigger | Method | Frequency |
|---|---|---|---|
| After each message sent | `SaveSession()` in `AddMessage` | Per message |
| On tab switch | `SaveSession()` in `OnUnloaded` | Per navigation |
| Periodic background | `SaveSession()` via `_autoSaveTimer` | Every 30 seconds |

---

## SPRINT 112 — AGENT RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **Removed premature `return;` in `OnLoaded`** (line ~135): Same pattern as ChatView Sprint 111 fix. The `return` after `RestoreSession()` prevented the model check and session creation code from executing when a session was restored. Now `OnLoaded` always runs the full initialization path.

2. **Removed `_cts` cancellation from `OnUnloaded`** — CRITICAL BUG FIX: Previously, every tab switch cancelled the agent's `CancellationTokenSource` (`_cts?.Cancel()`), which interrupted in-flight agent execution. Now:
   - `OnUnloaded` stops the AutoSave timer and saves state, but does NOT cancel/dispose `_cts`
   - The agent continues running in the background even when Agent tab is not visible
   - `OnCancel` button and `CancelExecution()` method still allow explicit user cancellation

3. **Added periodic AutoSave** (`_autoSaveTimer`, 30s interval): Persists the agent session in the background, ensuring no more than 30 seconds of data can be lost on crash. Timer lifecycle: starts in `OnLoaded`, stops in `OnUnloaded`.

4. **Added `Strings.LanguageChanged` lifecycle**: Subscribed in `OnLoaded`, unsubscribed in `OnUnloaded`. With view caching, the constructor runs once but `OnLoaded`/`OnUnloaded` fire on each show/hide cycle.

5. **Added `IsRunning` property and `CancelExecution()` method**: Public API for `MainWindow` to check if agent is active and to cancel execution externally.

6. **Made `SaveSession()` public**: Allows `MainWindow.OnClosing` to save agent state during close confirmation.

7. **Preserved `PlanText` in session**: `SaveSession()` now reads the "Create Plan" step's details into `AgentSessionData.PlanText`. `RestoreSession()` restores it as the "Create Plan" step details when rebuilding steps from `CompletedSteps`.

8. **Added close confirmation in `MainWindow.OnClosing`**: When the agent is running, a dialog with three options:
   - **Yes** = Save state and close (persists session, app closes)
   - **No** = Cancel execution and close (stops agent, app closes)
   - **Cancel** = Continue running (app stays open)

### What Each Fix Addresses

| Issue | Fix |
|---|---|
| Agent execution interrupted on tab switch | Removed `_cts?.Cancel()` from `OnUnloaded` |
| `return;` skipping model check in `OnLoaded` | Removed `return;` |
| Agent data loss on crash | AutoSave every 30s + save on tab switch |
| Language handler lost after first hide | Moved `+=` to `OnLoaded`, `-=` to `OnUnloaded` |
| No way to check if agent is running externally | Added `IsRunning` property |
| No close confirmation when agent running | Added dialog with 3 options in `OnClosing` |
| Plan text not persisted across sessions | `PlanText` saved in `SaveSession()`, restored in `RestoreSession()` |

### Data Flow (after fixes)

```
User runs agent task
  → RunAgentAsync() starts process, _cts created, _isRunning = true
  → ProcessDebugEvent updates steps via Dispatcher.BeginInvoke
  → AutoSave timer persists every 30s (background)
User switches tab
  → OnUnloaded: SaveSession() → timer stopped → _cts NOT cancelled
  → In-memory state preserved (cached view instance)
  → Process continues running, still updating _steps via dispatcher
User returns to Agent
  → OnLoaded: timer started → LanguageChanged subscribed
  → UI reflects latest state (steps, status, result)
User closes app while agent running
  → OnClosing checks AgentView.IsRunning
  → Dialog: Save & Close | Cancel & Close | Continue
User cancels execution (button or dialog)
  → _cts?.Cancel() → OperationCanceledException → finally sets _isRunning = false
```

### Session Persistence Calls

| Trigger | Method | Frequency |
|---|---|---|
| After each pipeline step completed | `SaveSession()` in `ShowResult` | Per pipeline completion |
| On tab switch | `SaveSession()` in `OnUnloaded` | Per navigation |
| On close (if running) | `SaveSession()` via `MainWindow.OnClosing` | Per close with agent running |
| Periodic background | `SaveSession()` via `_autoSaveTimer` | Every 30 seconds |

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI/Views/AgentView.xaml.cs` | Removed `return;` from `OnLoaded`; removed `_cts?.Cancel()` from `OnUnloaded`; added `_autoSaveTimer`; added `IsRunning`/`CancelExecution()`; public `SaveSession()`; PlanText persistence; LanguageChanged lifecycle |
| `ui/LlamaDev.UI/MainWindow.xaml.cs` | Added close confirmation dialog in `OnClosing` when agent is running |

### Build Verification

```
LlamaDev.UI.Core -> bin/Release/net8.0/LlamaDev.UI.Core.dll
LlamaDev.UI -> bin/Release/net8.0-windows/LlamaDev.UI.dll
0 Erro(s), 0 Aviso(s)
Executables: _release\LlamaDev-Test\LlamaDev.UI.exe (151 KB)
```

---

## SPRINT 113 — WORKSPACE RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **Added `FileTree.SelectedItemChanged` handler**: Tracks the selected file path in `_selectedFilePath` whenever the user selects a file in the tree. This ensures selection is preserved across tab switches.

2. **Added `SaveTreeState()` + `RestoreTreeState()` pattern**: Before the view is unloaded (tab switch), the expanded/collapsed state of every folder is saved to the `_expandedFolders` dictionary along with scroll offset. On reload, the state is restored:
   - `OnUnloaded` → `SaveTreeState()` (save expanded folders, scroll offset)
   - `OnLoaded` → `RestoreExpandedState()` + `RestoreSelectedFile()` + scroll restore via `Dispatcher.BeginInvoke`

3. **State preservation during `LoadWorkspace()` rebuild**: `LoadWorkspace()` is called when opening a new project, clicking Refresh, or typing in search. The rebuild now:
   - Calls `SaveTreeState()` before clearing the tree (for Refresh and Search)
   - After rebuilding, calls `RestoreExpandedState()` + `RestoreSelectedFile()` + scroll restore
   - This means search filtering no longer destroys folder expansion state

4. **`BuildTreeNode` uses saved expanded state**: When building nodes, `_expandedFolders` is checked first. If a folder was previously expanded, it stays expanded after rebuild. The legacy `node.IsExpanded = true` for all items with children only applies to folders not yet in `_expandedFolders`.

5. **`_selectedFilePath` reset on new project**: `OnOpenProject` resets `_selectedFilePath` and `_scrollOffset` when a new project is opened, preventing stale selection from a different project.

### What Each Fix Addresses

| Issue | Fix |
|---|---|
| All expanded folders collapse on tab switch | `_expandedFolders` saved in `OnUnloaded`, restored in `OnLoaded` |
| Selected file lost on tab switch | `_selectedFilePath` tracked via `SelectedItemChanged`, restored in `OnLoaded` |
| Scroll position reset on tab switch | `_scrollOffset` saved in `OnUnloaded`, restored via `ScrollToVerticalOffset` after layout |
| Search rebuild collapses all folders | `SaveTreeState()` before `FileTree.Items.Clear()`, `RestoreExpandedState()` after rebuild |
| Refresh rebuild collapses all folders | Same search fix applies |
| All folders default-expanded on first load | Now only root folder expands by default; others use `_expandedFolders` state |

### Data Flow (after fixes)

```
User expands/collapses folders, selects files, scrolls
  → State tracked in _expandedFolders, _selectedFilePath, _scrollOffset
User switches tab
  → OnUnloaded: SaveTreeState() → expanded folders + scroll saved to fields
  → Visual tree detached (cached view instance retains all fields)
User returns to Workspace
  → OnLoaded: RestoreExpandedState() + RestoreSelectedFile() + scroll restored
  → Tree looks exactly as user left it
User types in search
  → OnSearchChanged: SaveTreeState() → LoadWorkspace() rebuilds tree
  → RestoreExpandedState() + RestoreSelectedFile() + scroll restored
  → Only matching items shown, but expanded state preserved
User refreshes
  → OnRefresh: SaveTreeState() → LoadWorkspace() rebuilds from disk
  → Same state restoration applies
```

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI/Views/WorkspaceView.xaml.cs` | Full rewrite with state preservation: `SelectedItemChanged` handler, `SaveTreeState()`/`RestoreTreeState()`, `FindScrollViewer()`, scroll preservation, expanded state in `BuildTreeNode`, lifecycle management in `OnLoaded`/`OnUnloaded` |

### Build Verification

```
LlamaDev.UI -> bin/Release/net8.0-windows/LlamaDev.UI.dll
0 Erro(s), 0 Aviso(s)
Executables: _release\LlamaDev-Test\LlamaDev.UI.exe
```

---

## SPRINT 114 — MODELS RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **`OnLoaded` no longer calls `LoadModels()` unconditionally**: Previously, every tab switch triggered a full disk re-scan of the models folder. Now:
   - If `_allModels` is empty → first load, scan from disk
   - If `_modelsFolder != config.ModelsFolder` → models folder changed in Settings, re-scan
   - Otherwise → use cached `_allModels` in memory — no disk I/O

2. **Removed `StopWatcher()` from `OnUnloaded`**: The FileSystemWatcher now stays alive across tab switches, continuously watching for file changes. When a `.gguf` file is added/deleted/renamed/changed, the debounce timer triggers `LoadModels()` — keeping the catalog up-to-date without user action.

3. **Added `_modelsFolder` tracking**: Records the last scanned models folder path. On `OnLoaded`, if the config's `ModelsFolder` differs from `_modelsFolder` (user changed it in Settings), a re-scan is triggered automatically.

4. **Preserved `_computedHash` across selection changes**: `ShowDetails()` no longer unconditionally clears `_computedHash`. Now it checks `model.FullPath != _lastSelectedPath` — only clears the cached hash when a different model is selected. Selecting the same model preserves the previously computed hash.

5. **Added `_lastSelectedPath` field**: Tracks the last model file path for which details were shown. Used to determine whether to preserve or clear the cached hash.

6. **`_computedHash` and `_lastSelectedPath` cleared on re-scan**: When `LoadModels()` runs (refresh, folder change, or watcher-triggered), both fields are reset to ensure hash accuracy after potential file changes.

### What Each Fix Addresses

| Issue | Fix |
|---|---|
| Full disk re-scan on every tab switch | `LoadModels()` only called when `_allModels` empty or models folder changed |
| FileSystemWatcher restarted on every tab switch | Removed `StopWatcher()` from `OnUnloaded` — watcher stays alive |
| Hash recomputed every time model details shown | Preserved `_computedHash` when same model re-selected |
| Stale hash after file changes | `_computedHash` cleared in `LoadModels()` |
| Search text lost on tab switch | Already preserved via view caching (Sprint 110) |
| Selected model lost on tab switch | Already preserved via `ModelList.SelectedItem` (cached view) |
| Model list reloaded on config folder change | `_modelsFolder` comparison triggers re-scan only when needed |

### Data Flow (after fixes)

```
First load
  → _allModels empty → LoadModels() → scan disk → populate list → start watcher
User switches tab
  → OnUnloaded: unsubscribe language only (watcher stays alive)
User returns to Models
  → OnLoaded: _allModels has data, _modelsFolder matches config → NO re-scan
  → List, selection, search, hash all preserved from memory
File added/deleted while on another tab
  → Watcher detects change → debounce 500ms → LoadModels() → re-scan → ApplyFilter()
  → When user returns, list is already updated
User selects a model and computes hash
  → _computedHash stored with _lastSelectedPath
User switches tabs and returns
  → ShowDetails preserves _computedHash → hash shown immediately
User clicks Refresh
  → LoadModels() re-scans → _computedHash cleared → ready for new computation
```

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI/Views/ModelsView.xaml.cs` | Conditional `LoadModels()` in `OnLoaded`; removed `StopWatcher()` from `OnUnloaded`; added `_modelsFolder`/`_lastSelectedPath` fields; hash preservation in `ShowDetails()`; hash cleared in `LoadModels()` |

### Build Verification

```
LlamaDev.UI -> bin/Release/net8.0-windows/LlamaDev.UI.dll
0 Erro(s), 0 Aviso(s)
Executables: _release\LlamaDev-Test\LlamaDev.UI.exe
```

---

## SPRINT 115 — SETTINGS RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **`OnLoaded` no longer calls `LoadConfig()` unconditionally**: Previously, every tab switch reloaded the entire configuration from disk (`_original = _config.Load()`), resetting `_isDirty = false` and overwriting all user edits. Now:
   - First load → `LoadConfig()` (populate from disk)
   - Subsequent loads → skip `LoadConfig()`, preserve all in-memory edits
   - `_configLoaded` flag tracks whether initialization has occurred

2. **Language handler lifecycle fixed**: Moved `Strings.LanguageChanged += OnLanguageRefresh` from constructor to `OnLoaded`. With view caching, the constructor runs once but `OnLoaded`/`OnUnloaded` fire per show/hide cycle. Without this fix, the subscription was permanently lost after the first tab switch.

3. **Scroll position preserved across tab switches**: Added `FindScrollViewer()` helper to locate the outer `ScrollViewer`. On `OnUnloaded`, `_scrollOffset = sv.VerticalOffset` is saved. On `OnLoaded`, `sv.ScrollToVerticalOffset(_scrollOffset)` restores it via `Dispatcher.BeginInvoke` after layout.

4. **`OnParamValueChanged` now updates `param.CurrentValue`**: Previously, user edits to param controls (TextBox/CheckBox) only set `_isDirty = true` but did NOT update `param.CurrentValue`. When `RefreshParamList()` was called (category change, search, language change), controls were destroyed and recreated with the old `param.GetEffectiveValue()`, losing the user's edits. Now `param.CurrentValue` is updated immediately on every keystroke/check, so `RefreshParamList()` preserves edits.

5. **Added `SaveParamValues()` method**: Called before `RefreshParamList()` in `OnCategoryPillClick`, `OnCategoryClick`, and `OnSearchChanged`. Bulk-saves all param control values to `param.CurrentValue` before the controls are destroyed, ensuring the rebuild picks up the correct values.

6. **`RefreshLocalization()` preserves search text**: Previously set `TxtSearch.Text = placeholder` unconditionally, which overwrote the user's search query on every tab switch. Now uses `_searchQuery` if non-empty, placeholder only if empty.

7. **`OnLanguageRefresh` now refreshes category buttons**: Added `RefreshCategoryButtons()` call so the active category pill stays highlighted after a language change.

### What Each Fix Addresses

| Issue | Fix |
|---|---|
| `LoadConfig()` resets all edits on tab switch | Only call `LoadConfig()` on first load via `_configLoaded` |
| Dirty state (`_isDirty`) lost on tab switch | `LoadConfig()` no longer called — `_isDirty` preserved via field caching |
| Param edits lost on category/search change | `OnParamValueChanged` updates `param.CurrentValue`; `SaveParamValues()` before refresh |
| Search text overwritten on tab switch | `RefreshLocalization()` preserves `_searchQuery` in the TextBox |
| Scroll position reset on tab switch | `_scrollOffset` saved in `OnUnloaded`, restored in `OnLoaded` |
| Language handler stops working after tab switch | Moved subscription from constructor to `OnLoaded` |
| Active category pill unhighlighted on language change | Added `RefreshCategoryButtons()` in `OnLanguageRefresh` |

### Data Flow (after fixes)

```
First load
  → OnLoaded → BuildCategoryPills() → LoadConfig() → _configLoaded = true
  → _original populated, text fields set, param.CurrentValue set
User edits params, changes category, types search
  → OnParamValueChanged updates param.CurrentValue immediately
  → SaveParamValues() called before RefreshParamList() on category/search change
  → Controls rebuilt with correct values (from param.CurrentValue)
User switches tab
  → OnUnloaded: scroll offset saved, language handler unsubscribed
  → All state preserved (text fields, _isDirty, _currentCategory, _searchQuery, param values)
User returns to Settings
  → OnLoaded: _configLoaded = true → skip LoadConfig()
  → Language handler re-subscribed, scroll restored
  → All edits, dirty state, category, search preserved
User saves
  → BuildConfig() reads current values → saved to disk → _isDirty = false
User cancels
  → LoadConfig() re-reads from disk → discards all edits → _isDirty = false
```

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI/Views/SettingsView.xaml.cs` | Moved language handler to `OnLoaded`; conditional `LoadConfig()` via `_configLoaded`; scroll save/restore with `FindScrollViewer()`; `OnParamValueChanged` updates `param.CurrentValue`; `SaveParamValues()`; search text preservation; category button refresh on language change |

### Build Verification

```
LlamaDev.UI -> bin/Release/net8.0-windows/LlamaDev.UI.dll
0 Erro(s), 0 Aviso(s)
Executables: _release\LlamaDev-Test\LlamaDev.UI.exe
```

---

## SPRINT 116 — SESSION RECOVERY

**Fix applied on:** 2026-07-29

### Changes Made

1. **Added `WorkspaceSessionData` model** (`SessionData.cs`): New session model following the same pattern as `ChatSessionData` and `AgentSessionData`:
   - `SessionId`, `SessionType`, `Title`, timestamps (standard fields)
   - `ProjectPath` — the workspace folder path
   - `ExpandedFolders` — list of expanded folder paths
   - `SelectedFilePath` — currently selected file
   - `SearchText` — current search filter text
   - `ScrollOffset` — scroll position in the tree

2. **Added `SaveWorkspaceSession()` / `LoadWorkspaceSession()` in `SessionService.cs`**: Standard CRUD methods following the exact same persistence pattern as Chat and Agent sessions. Saves to `%APPDATA%/llamadev/sessions/{id}.json`, updates the shared `index.json`.

3. **Added `LastWorkspaceSessionId` to `AppState`** and `AppPersistenceService`: The last active workspace session ID is now persisted across app restarts. On app restart, if the user was previously on the Workspace tab, the session is automatically restored.

4. **MainWindow updated with workspace session tracking**: Added `_activeWorkspaceSessionId`, `_pendingWorkspaceSessionId`, `SetWorkspaceSessionId()`, and `GetPendingWorkspaceSessionId()` — identical pattern to Chat and Agent. `NavigateTo()` sets the pending ID for Workspace. `OnLoaded()` restores the last workspace session on startup. `SaveState()` includes the workspace session ID.

5. **WorkspaceView full session management**: Following the sprint-standard pattern:

   | Component | Implementation |
   |---|---|
   | `_sessionId` | Tracks current workspace session identity |
   | `_sessions` | `SessionService` instance for persistence |
   | `_autoSaveTimer` | 30-second interval, periodic background save |
   | `RestoreSession()` | Loads from `WorkspaceSessionData`, restores project path, expanded folders, selection, search, scroll |
   | `SaveSession()` | Writes current state to disk |
   | `OnLoaded` | Subscribes language, restores pending session, creates new session if needed, starts timer, restores tree state |
   | `OnUnloaded` | Stops timer, saves tree state, saves session, unsubscribes language |
   | `OnOpenProject` | Saves tree state, rebuilds, saves session (so crash recovery gets the latest project) |

### Recovery Guarantees

| Scenario | Data Loss | Recovery |
|---|---|---|
| **Normal close** | None | `OnUnloaded` + `MainWindow.OnClosing` → session saved |
| **Tab switch** | None | `OnUnloaded` saves session |
| **Crash / power loss** | ≤30 seconds | `_autoSaveTimer` persists every 30s in background |
| **App restart** | None (last save) | `GetPendingWorkspaceSessionId()` → `RestoreSession()` |
| **Project deleted externally** | Partial | `RestoreSession` checks `Directory.Exists(ProjectPath)` — gracefully handles missing path |

### Data Flow (after fixes)

```
First load
  → OnLoaded: pendingId? → RestoreSession() → recreates tree from saved state
  → If no session: create new → load from config.WorkspacePath
  → AutoSave timer started (30s)
User browses files, expands folders, selects files
  → State tracked in _expandedFolders, _selectedFilePath, _scrollOffset, _searchFilter
  → AutoSave persists every 30s in background
User switches tab
  → OnUnloaded: autoSaveTimer stopped → SaveTreeState() → SaveSession() persisted to disk
User returns to Workspace
  → OnLoaded: pendingId set by MainWindow → RestoreSession() from disk
  → Tree rebuilt from session data
User closes app
  → OnUnloaded fires → SaveSession() → all data persisted
User reopens app after crash
  → MainWindow.OnLoaded: saved.LastWorkspaceSessionId → pendingWorkspaceSessionId
  → WorkspaceView.OnLoaded: RestoreSession(pendingId) → full state restored
```

### Session Persistence Calls

| Trigger | Method | Frequency |
|---|---|---|
| On new project | `SaveSession()` in `OnOpenProject` | Per project open |
| On tab switch | `SaveSession()` in `OnUnloaded` | Per navigation |
| Periodic background | `SaveSession()` via `_autoSaveTimer` | Every 30 seconds |

### Files Changed

| File | Change |
|---|---|
| `ui/LlamaDev.UI.Core/Models/SessionData.cs` | Added `WorkspaceSessionData` model |
| `ui/LlamaDev.UI.Core/Models/AppState.cs` | Added `LastWorkspaceSessionId` |
| `ui/LlamaDev.UI.Core/Services/SessionService.cs` | Added `SaveWorkspaceSession()` / `LoadWorkspaceSession()` |
| `ui/LlamaDev.UI/MainWindow.xaml.cs` | Added workspace session fields, methods, restore on startup, persist in SaveState |
| `ui/LlamaDev.UI/Views/WorkspaceView.xaml.cs` | Full session rewrite: `_sessionId`, `_autoSaveTimer`, `RestoreSession()`, `SaveSession()`, `ReportSessionId()`, lifecycle in `OnLoaded`/`OnUnloaded` |

### Fixes Found During Testing

1. **`OnLoaded` missing `LoadWorkspace()` call after `RestoreSession`**: When `RestoreSession(pendingId)` succeeded, it set `_sessionId`, `_projectPath`, `_expandedFolders`, etc. but **never called `LoadWorkspace()`**. The tree remained empty, so `RestoreExpandedState()` and `RestoreSelectedFile()` at lines 88-101 had no items to act on. **Fix**: Added `else if (!string.IsNullOrEmpty(_projectPath) && Directory.Exists(_projectPath)) { LoadWorkspace(); }` after the new-session creation block.

2. **`SaveSession()` reset `CreatedAt` to `DateTime.Now`**: Every call to `SaveSession()` created a new `WorkspaceSessionData()` whose constructor defaulted `CreatedAt = DateTime.Now`, overwriting the original creation timestamp. **Fix**: Added `_sessionCreatedAt` field; `RestoreSession()` sets it from `data.CreatedAt`; `OnLoaded` new-session path sets it to `DateTime.Now`; `SaveSession()` passes `CreatedAt = _sessionCreatedAt`.

### Testing Results

| Test | Scenario | Result |
|---|---|---|
| **Normal close** | Set appstate → Workspace with valid session ID → launch → wait 10s → CloseMainWindow | ✅ `currentPage: "Workspace"` preserved; `lastWorkspaceSessionId` saved back |
| **AutoSave** | Launch with workspace → wait 45s → force kill (crash) | ✅ Session file updated with real expanded folders from tree; `updatedAt` reflects save time; index updated |
| **Crash recovery** | Kill process abruptly → verify session file on disk | ✅ Session data intact; index updated with workspace entry |
| **Restore after crash** | Set appstate with same session ID → relaunch → close normally | ✅ `currentPage: "Workspace"`; session ID preserved through close |
| **createdAt preservation** | Verify `createdAt` in session file after multiple save cycles | ✅ Fix works — original `createdAt` unchanged after `SaveSession` calls |

### Build Verification

```
LlamaDev.UI -> bin/Release/net8.0-windows/LlamaDev.UI.dll
0 Erro(s), 0 Aviso(s)
Executables: _release\LlamaDev-Test\LlamaDev.UI.exe
```

---

## SPRINT 117 — FOUNDATION VALIDATION

**Completed on:** 2026-07-29

### Objective

Build a stress test / foundation validation tool to verify the stability of LlamaDev's core services under load. This is a **validation-only sprint** — no app code is modified; only the test tool and documentation are created.

### Tool: StressTestTool

**Project:** `ui/StressTestTool/StressTestTool.csproj`  
**Target:** `net8.0-windows` with `UseWPF=true`  
**Dependencies:** `LlamaDev.UI.Core` (service types)

The tool performs **6 phases** of testing:

| Phase | Description | Ops |
|---|---|---|
| **1. Service Stress** | 500 NavigationService iterations (10-page cycle) with state verification after each cycle | 500 |
| **2. Navigation Edge Cases** | Re-registration, `CanNavigate` validation, 300-op rapid burst | ~300 |
| **3. Session Service Stress** | Create 100 sessions, list all, delete 100 | 200 |
| **4. Config Service Stress** | Load/save cycles with port rotation | 100 |
| **5. Leak & Memory Detection** | Baseline snapshots, GC pressure test (50×100KB allocs), thread/handle tracking | continuous |
| **6. Exception Analysis** | Categorizes all exceptions as expected (test assertions) vs unexpected | continuous |

### Results

```
Phase 1: 500 NavigationService iterations in 3.0s → PASS
Phase 2: All edge cases OK → PASS
Phase 3: 100 sessions created in 934ms, deleted in 909ms → PASS
Phase 4: 100 config cycles in 28ms → PASS
Phase 5: Baseline delta 1.3 MB (phases 1-4), GC pressure delta 33.2 MB → OK
Phase 6: 2 exceptions (both expected test assertions), 0 unexpected → PASS
```

### Key Metrics

| Metric | Value |
|---|---|
| Total operations executed | ~1,300 |
| NavigationService throughput | 167 ops/s |
| Session create throughput | 107 ops/s |
| Session delete throughput | 112 ops/s |
| Config throughput | 2,700 ops/s |
| Memory growth (real stress) | 1.3 MB |
| Peak memory (with GC pressure) | 144 MB |
| Unexpected exceptions | 0 |

### Files Created

| File | Description |
|---|---|
| `ui/StressTestTool/StressTestTool.csproj` | .NET 8 Windows console app project |
| `ui/StressTestTool/Program.cs` | `StressRunner` class with all 6 phases |

### Reports

Report files are stored in `%APPDATA%/llamadev/reports/stress-test-{timestamp}.txt`.

### Build Verification

```
StressTestTool -> bin/Debug/net8.0-windows/StressTestTool.dll
0 Erro(s)
Executables: stress test runs in-process via dotnet run
```
