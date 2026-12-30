# Security Policy

## Supported versions

| Version | Supported |
|---------|-----------|
| 1.3.x   | Yes       |
| < 1.3   | No        |

## Reporting a vulnerability

Please **do not** open a public issue for security problems.

Report vulnerabilities privately through GitHub's [Security Advisories](https://github.com/luizfernando1096lf-art/LlamaDev/security/advisories/new)
("Report a vulnerability") on the repository's Security tab. Include:

- A description of the issue and its impact
- Steps to reproduce or a proof of concept
- Affected version/commit and environment (Windows version, .NET, Rust)
- Any suggested fix or mitigation

You should receive an acknowledgement within 48 hours. We will keep you informed
about the progress of the fix and coordinate disclosure with you.

## Scope

LlamaDev runs locally on Windows and talks to a local `llama.cpp` server. Areas of
particular interest include:

- Workspace isolation and path traversal protections (patch apply/revert, file tools)
- Command/argument injection in server and build processes
- Local-only network probing (SSRF guards)
- Session, config, backup, and profile file handling
- Secret leakage in logs or exported reports

Out of scope: vulnerabilities in `llama.cpp` itself, in GGUF model files, or in
third-party dependencies (report those upstream; Dependabot keeps dependencies
updated here).
