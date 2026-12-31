# LlamaDev

<p align="center">
  <img src="ui/LlamaDev.UI/Assets/LlamaDev-256.png" width="160" alt="LlamaDev Logo"/>
</p>

<p align="center">
  <a href="https://github.com/luizfernando1096lf-art/LlamaDev/actions/workflows/ci.yml"><img src="https://github.com/luizfernando1096lf-art/LlamaDev/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/rust-1.91%2B-orange.svg" alt="Rust 1.91+">
  <img src="https://img.shields.io/badge/.NET-8.0-512BD4.svg" alt=".NET 8">
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-1.3.0-blue.svg" alt="Version 1.3.0"></a>
</p>

Local AI development agent powered by llama.cpp.

## What is LlamaDev?

LlamaDev is a Windows desktop application that provides two modes of AI-assisted development:

- **Chat** — Direct conversation with a local LLM via llama.cpp's OpenAI-compatible API
- **Agent** — Autonomous code generation, editing, and building via an 8-step pipeline

## Architecture

- **Backend:** 20-crate Rust workspace (agent engine, context, prompt, patch, build, connector, etc.)
- **Frontend:** .NET 8 WPF application with full i18n (English + Brazilian Portuguese)
- **Communication:** Chat uses HTTP to llama.cpp; Agent launches the CLI subprocess

## Quick Start

1. Install [.NET 8.0 Runtime](https://dotnet.microsoft.com/download/dotnet/8.0) and [llama.cpp](https://github.com/ggml-org/llama.cpp)
2. Build the .NET solution: `dotnet build ui/LlamaDev.sln -c Release`
3. Build the Rust CLI (required by the Agent view): `cargo build --release --bin llamadev`
4. Run the application from `ui/LlamaDev.UI/bin/Release/net8.0-windows/LlamaDev.UI.exe`
5. Follow the configuration wizard to set up the llama.cpp backend and model

> The Agent view expects `llamadev.exe` (the Rust CLI) next to `LlamaDev.UI.exe`.

### Build requirements

- Windows 10/11 (x64)
- .NET 8 SDK for building the UI
- Rust 1.91+ with the MSVC toolchain for the workspace (see [CONTRIBUTING.md](CONTRIBUTING.md))

## Project Structure

```
LlamaDev/
├── crates/                    # 20 Rust crates
│   ├── llamadev-common/       # Shared types, traits, config, debug events
│   ├── llamadev-cli/          # CLI entry point (llamadev.exe)
│   ├── llamadev-orchestrator/ # Central coordinator (8-step pipeline)
│   ├── llamadev-agent/        # Pipeline abstraction
│   ├── llamadev-planner/      # LLM-powered task planning
│   ├── llamadev-executor/     # Step-by-step execution
│   ├── llamadev-context/      # File selection, budget, scoring
│   ├── llamadev-prompt/       # Prompt assembly, compression
│   ├── llamadev-patch/        # Patch parsing, validation, application, revert
│   ├── llamadev-build/        # Build runner, error parsing
│   ├── llamadev-connector/    # LLM HTTP client (OpenAI API)
│   ├── llamadev-workspace/    # Filesystem abstraction and isolation
│   ├── llamadev-terminal/     # Command allowlist and terminal helpers
│   ├── llamadev-permission/   # Permission management
│   ├── llamadev-memory/       # Session/project memory (stub)
│   ├── llamadev-chat/         # Chat session management
│   ├── llamadev-infrastructure/ # Event bus, logging, config
│   ├── llamadev-git/          # Git operations (stub)
│   ├── llamadev-search/       # Semantic search (stub)
│   └── llamadev-indexer/      # AST indexing (stub)
├── ui/                        # .NET WPF application
│   ├── LlamaDev.sln           # .NET solution (Core, UI, tests, StressTestTool)
│   ├── LlamaDev.UI/           # WPF views, app entry
│   ├── LlamaDev.UI.Core/      # Models, services, localization
│   ├── LlamaDev.UI.Core.Tests/ # xUnit tests for the Core library
│   └── StressTestTool/        # Manual stress-test console tool
├── docs/                      # Technical documentation and audit reports
└── .github/                   # CI workflow, issue/PR templates, Dependabot
```

## Testing

```powershell
# Rust tests (382 tests)
cargo test --workspace --no-fail-fast

# Rust formatting and lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# .NET build (Release) + tests
dotnet build ui/LlamaDev.sln -c Release --nologo
dotnet test ui/LlamaDev.UI.Core.Tests/LlamaDev.UI.Core.Tests.csproj -c Release --nologo
```

See [TESTING.md](TESTING.md) for the full testing protocol and Definition of Done.

## Documentation

| Document | Description |
|----------|-------------|
| [PHASES.md](PHASES.md) | Implementation phases (1-20) |
| [ROADMAP.md](ROADMAP.md) | Project priorities and roadmap |
| [CHANGELOG.md](CHANGELOG.md) | Version history |
| [TODO.md](TODO.md) | Completed and pending tasks |
| [docs/architecture.md](docs/architecture.md) | Full architecture document |
| [docs/agent-engine.md](docs/agent-engine.md) | Agent engine technical spec |
| [AGENT_ARCHITECTURE.md](AGENT_ARCHITECTURE.md) | Current agent architecture |
| [SESSION_SYSTEM.md](SESSION_SYSTEM.md) | Session persistence system |
| [WORKSPACE_SYSTEM.md](WORKSPACE_SYSTEM.md) | Workspace management |
| [LLAMACPP_INTEGRATION.md](LLAMACPP_INTEGRATION.md) | llama.cpp integration |
| [TESTING.md](TESTING.md) | Testing protocol and DoD |
| [docs/AUDIT-REPORT-2026-12-30.md](docs/AUDIT-REPORT-2026-12-30.md) | Latest full audit (Rust + C# + repository) |
| [docs/archive/](docs/archive/README.md) | Archived historical reports (earlier sprints and audits) |

## Contributing

Contributions are welcome! Read [CONTRIBUTING.md](CONTRIBUTING.md), follow the
[Code of Conduct](CODE_OF_CONDUCT.md), and check [SUPPORT.md](SUPPORT.md) for
where to ask questions. Security issues should be reported privately per
[SECURITY.md](SECURITY.md).

## License

MIT — see [LICENSE](LICENSE).
