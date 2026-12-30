# Workspace System

## Overview

The workspace is the project directory that the Agent operates on. It contains the source files that the Agent reads, modifies, and creates.

## Configuration

The workspace path is configured in:
- **Settings View:** Browse and select a directory
- **Config:** `AppConfig.WorkspacePath` persisted in `config.json`
- **AgentSessionData:** Stored per-session for history

## Workspace Crate (`llamadev-workspace`)

### Purpose
Filesystem abstraction for the project directory.

### API
- `list_files()` — List all files in workspace (respects gitignore)
- `read_file(path)` — Read file content
- `write_file(path, content)` — Write file content (with permission check)
- `exists(path)` — Check if file exists

### Features
- Gitignore-aware file filtering
- Permission integration (sensitive writes require approval)
- Directory traversal with `walkdir`

## Workspace View (UI)

### Path
`ui/LlamaDev.UI/Views/WorkspaceView.xaml.cs`

### Features
- Recursive directory tree display (TreeView)
- Ignores: `.git`, `node_modules`, `bin`, `obj`, `.vs`, `packages`, etc.
- File type icons (code, markup, images, archives, executables)
- Search/filter across all files
- Click to select (future: open in editor)

## Workspace in the Agent Pipeline

### Step 1: Workspace Scan
When the Agent receives a task:
1. `Workspace::list_files()` scans the workspace directory
2. Files are filtered by extension (`.cs`, `.rs`, `.py`, `.js`, `.ts`, etc.)
3. Binary files are detected and excluded
4. `WorkspaceIndex` caches file metadata

### Context Gathering
The Context Engine uses the workspace:
1. `FileSelector` filters files by relevance
2. `RelevanceSorter` scores files by keyword matching
3. `ContextBudget` limits total tokens/bytes
4. `ContextGatherer` loads selected file contents

### Patch Application
The Patch Engine writes to the workspace:
1. `PatchApplicator` receives parsed patches
2. Creates backup of original file
3. Applies changes (line replacement, insertion, creation)
4. Creates parent directories if needed
5. Permission check for sensitive operations

## Workspace Mock (CLI)

The CLI has a mock mode for testing:
- `list_workspace_files()` — Scans for `.cs`/`.rs` files
- `read_file_content()` — Reads file for context-aware patching
- Pattern matching for: create file, create in subdir, add method, replace string, fix error, build
- Direct file write mode (avoids patch format issues)

## File Filtering

### Ignored Directories
```
.git, .vs, .idea, node_modules, bin, obj, packages,
target, dist, build, __pycache__, .next, .nuxt
```

### Ignored Files
```
*.exe, *.dll, *.so, *.dylib, *.o, *.obj,
*.user, *.suo, *.cache, *.pyc, Thumbs.db
```

### Supported Code Extensions
```
.cs, .rs, .py, .js, .ts, .tsx, .jsx, .go, .java,
.c, .cpp, .h, .hpp, .rb, .php, .swift, .kt
```
