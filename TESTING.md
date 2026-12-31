# Testing

## Test Counts

| Component | Tests | Status |
|-----------|-------|--------|
| Rust workspace | 382 | All passing |
| .NET Core (xUnit) | 49 | All passing |
| .NET UI | Build only | 0 errors, 0 warnings |

## Running Tests

```powershell
# Rust tests
cargo test --workspace --no-fail-fast

# .NET solution build and Core tests
dotnet build ui/LlamaDev.sln -c Release --nologo
dotnet test ui/LlamaDev.UI.Core.Tests/LlamaDev.UI.Core.Tests.csproj -c Release --nologo
```

## Rust Test Distribution

| Crate | Tests | Description |
|-------|-------|-------------|
| llamadev-common | ~110 | Types, traits, config, events, debug |
| llamadev-patch | ~44 | Parser, validator, applicator, reverter |
| llamadev-context | ~38 | Selector, sorter, budget, gatherer |
| llamadev-prompt | ~30 | System, assembler, compressor, estimator |
| llamadev-orchestrator | ~26 | Pipeline integration |
| llamadev-planner | ~23 | LLM plan generation |
| llamadev-workspace | ~19 | File operations |
| llamadev-connector | ~18 | HTTP client, streaming |
| llamadev-chat | ~16 | Session management |
| llamadev-executor | ~16 | Task execution |
| llamadev-permission | ~15 | Permission checks |
| llamadev-agent | ~9 | Pipeline abstraction |
| llamadev-infrastructure | ~6 | Event bus, logging |
| llamadev-build | ~5 | Build runner |
| llamadev-memory | 0 | Stub |
| llamadev-git | 0 | Stub |
| llamadev-search | 0 | Stub |
| llamadev-indexer | 0 | Stub |
| llamadev-cli | 0 | Binary |

## Agent Integration Tests

The agent has 10 mandatory integration test cases:

| Test | Description | Method |
|------|-------------|--------|
| TC01 | Create new file | Orchestrator pipeline |
| TC02 | Create directory structure | Orchestrator pipeline |
| TC03 | Modify existing file | Orchestrator pipeline |
| TC04 | Add function to file | Orchestrator pipeline |
| TC05 | Fix compilation error | Orchestrator pipeline |
| TC06 | Execute build | Build engine |
| TC07 | Validate files modified | File comparison |
| TC08 | Validate no external changes | Scope check |
| TC09 | Error reporting | Error output |
| TC10 | Final report | Summary of TC01-TC09 |

## Agent 5 Mandatory Tests (via Orchestrator)

| # | Task | Expected Result |
|---|------|-----------------|
| 1 | Criar arquivo Hello.cs | File created with correct content |
| 2 | Editar Calculator.cs (add Subtract) | Method added successfully |
| 3 | Criar pasta src/models/User.cs | Directory and file created |
| 4 | Modificar App.cs (replace text) | String replaced correctly |
| 5 | Executar build | Build succeeds (exit code 0) |

## Definition of Done

A feature is NOT complete until ALL of the following are true:

### 1. Compiles
```bash
cargo test --workspace        # 0 errors
dotnet build ui/LlamaDev.sln -c Release  # 0 errors, 0 warnings
```

### 2. Executes
- The feature runs without crashing
- No unhandled exceptions in C# UI
- No panics in Rust code

### 3. Automated Tests Pass
```bash
cargo test --workspace        # All 382 tests pass
dotnet test ui/LlamaDev.UI.Core.Tests/LlamaDev.UI.Core.Tests.csproj -c Release  # All 49 tests pass
```

### 4. Manual Tests Pass
- User can interact with the feature via UI
- Feature works end-to-end (input → processing → output)
- Edge cases are handled (empty input, missing files, etc.)

### 5. Documentation Updated
- PHASES.md updated with new phase
- CHANGELOG.md updated with version entry
- TODO.md updated (completed items moved, new items added)
- ROADMAP.md updated if priorities changed
- Relevant technical docs updated (architecture, module docs)

### 6. No Regressions
- Existing features still work
- No new warnings introduced
- No performance degradation

## Test Workspace

Agent tests use a fresh temporary workspace per test:
- Created in system temp directory
- Cleaned up after test completes
- No side effects on real projects
- Mock LLM responses (no real server needed)
