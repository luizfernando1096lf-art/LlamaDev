# Contributing to LlamaDev

Thanks for your interest in improving LlamaDev! This guide covers the development setup, quality checks, and pull request process.

## Development setup

### Prerequisites

- Windows 10/11 (x64)
- Rust **1.91+** with the MSVC toolchain (`rustup default stable-msvc`)
- .NET 8 SDK (for the WPF UI)
- A local `llama.cpp` build (only needed to run Chat/Agent against a real model)

### Build and test

```powershell
# Rust workspace: format, lint, test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast

# .NET solution (WPF app, Core, tests, StressTestTool)
dotnet build ui/LlamaDev.sln -c Release --nologo
dotnet test ui/LlamaDev.UI.Core.Tests/LlamaDev.UI.Core.Tests.csproj -c Release --nologo
```

If the MSVC linker is not available on your machine, install the "Desktop development with C++" workload from Visual Studio Build Tools. The Rust workspace is tested on Windows because several integration tests exercise Windows commands.

## Project layout

| Path | Description |
|------|-------------|
| `crates/` | Rust workspace (20 crates): agent engine, CLI, context, prompt, patch, build, connector, workspace, UI support, etc. |
| `ui/LlamaDev.UI/` | WPF application (views, localization, application entry point) |
| `ui/LlamaDev.UI.Core/` | Shared models, services, persistence, hardware profiler |
| `ui/LlamaDev.UI.Core.Tests/` | xUnit tests for the Core library |
| `ui/StressTestTool/` | Manual stress-test console tool |
| `docs/` | Technical documentation and audit reports (historical reports in `docs/archive/`) |

## Guidelines

- Keep changes small and scoped. Do not add unrelated features or refactors in the same PR.
- Prefer the simplest solution that satisfies the requirement.
- Preserve existing architecture and conventions (e.g. atomic file writes, path validation helpers, event subscribe/unsubscribe in `OnLoaded`/`OnUnloaded`).
- Add or update tests for behavior changes.
- Never commit secrets, local config, logs, `target/`, `bin/`, `obj/`, `_release/`, or `.bak` files.
- For UI changes, verify both English and Brazilian Portuguese strings stay in sync (`Strings.Designer.cs`, `Strings.en.cs`, `StringsPtBr.cs`).

## Commit messages

Use short, imperative subjects with an optional scoped prefix:

```
fix(patch): resolve relative paths against workspace root
feat(ui): add profile import
docs: update architecture overview
```

## Pull requests

1. Fork the repository and create a topic branch.
2. Make your change and run the checks from "Build and test".
3. Fill in the pull request template, linking related issues.
4. Keep the PR focused; maintainers may ask to split larger changes.

By contributing, you agree that your contributions are licensed under the MIT License (see [LICENSE](LICENSE)) and that you will follow the [Code of Conduct](CODE_OF_CONDUCT.md).
