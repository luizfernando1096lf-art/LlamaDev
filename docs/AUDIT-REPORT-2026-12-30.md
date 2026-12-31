# Auditoria completa — 2026-12-30

Revisão do workspace Rust (20 crates), da UI WPF (.NET 8) e dos arquivos de
repositório, com correção de bugs, limpeza de lints e preparação para GitHub.

## Escopo e regras

- Alterações mínimas e focadas em bugs reais; nenhuma funcionalidade nova.
- Sem mudança de arquitetura ou de contratos públicos.
- Sugestões fora do escopo foram apenas registradas (seção final).

## Validação executada

| Verificação | Resultado |
|---|---|
| `cargo fmt --all -- --check` | OK |
| `cargo clippy --workspace --all-targets` | OK (0 warnings) |
| `cargo test --workspace --no-fail-fast` | OK — **382 testes** (0 falhas) |
| `dotnet build ui/LlamaDev.UI/LlamaDev.UI.csproj -c Release --nologo` | OK — 0 erros, 0 avisos |

> Nota de ambiente: nesta máquina não há `link.exe`/MSVC CRT instalado; os testes
> Rust foram executados com a toolchain `stable-x86_64-pc-windows-gnullvm` e
> `RUSTFLAGS='-C linker=rust-lld'`, sem alterar a configuração do projeto.
> O CI em `windows-latest` usa a toolchain MSVC padrão.

## Bugs corrigidos — Rust

| Área | Problema | Correção |
|---|---|---|
| `llamadev-cli` | Mock `create` gerava patch de uma linha incompatível com o parser; `modify` sem cabeçalho de hunk consistente; `modify` não reconhecido no roteamento mock; parser de args sem validação de valor; erros retornavam exit code 0 | Patch multi-linha válido, hunk `@@ -1,1 +1,1 @@`, roteamento corrigido, `take_value`, `exit(1)` em erro; testes de regressão adicionados |
| `llamadev-patch` — applicator/validator | Caminhos relativos não eram resolvidos contra `workspace_root` na aplicação/validação (podiam escapar do workspace conforme CWD) | `resolve_path` + validação com `workspace_root`; `Modify` em alvo não-arquivo/UTF-8 inválido vira erro de validação em vez de panic; testes novos |
| `llamadev-patch` — reverter | `.tmp` órfão em falha; backup ausente ou rename cross-device sem fallback robusto | `restore_entry`, limpeza em erro, fallback rename→write com erro combinado |
| `llamadev-patch` — parser | Truncagem `MAX_TEXT` podia cortar no meio de um caractere UTF-8; `strip_prefix` manual | Truncagem respeita `is_char_boundary`; `strip_prefix(' ')` |
| `llamadev-context` — gatherer | `panic!` em metadata ilegível; metadata duplicada | `filter_map` + `tracing::warn!`; deduplicação |
| `llamadev-connector` — client | Truncagem de body HTTP por bytes (podia quebrar UTF-8); `save_to_file` não atômico e criava diretório pai vazio | Truncagem por `chars().take(1024)`; escrita atômica com `.tmp` limpo em erro |
| `llamadev-common` — debug | Limpeza de redaction apontada pelo clippy | Ajuste em `debug.rs` |
| `llamadev-orchestrator` / testes | Testes de build executavam `cargo build --release` completo sem necessidade (lento e pesado) | `cargo check --release` nas 5 ocorrências |
| Workspace | Lints de clippy e formatação inconsistentes | `cargo clippy --fix` + correções manuais; `cargo fmt --all` |
| `llamadev-permission` | Descrição com mojibake no `Cargo.toml` | Texto corrigido (UTF-8) |

## Bugs corrigidos — WPF / C#

| Área | Problema | Correção |
|---|---|---|
| Path containment | `StartsWith` por prefixo aceitava irmãos como `C:\ModelsEvil` para `C:\Models` (`ServerProcessService`, `LlamaCppValidator`, `HardwareProfiler`, `SessionService`, `CommandBuilder`) | Helper `PathSafety.IsWithinDirectory` baseado em `Path.GetRelativePath` e usado em todos os pontos |
| `ServerProcessService` | Probe de VRAM com `task.Wait(6s)` bloqueando a UI e cache estático sem sincronização; `WaitForExit` antes de ler stdout (risco de deadlock) | `Lazy<Task<int?>>` com `Task.Run` (aquecido no construtor), leitura assíncrona do stdout, `WaitForExit` com timeout; `Start()` não bloqueia |
| `HardwareProfiler` | `RunWmic`/`RunCommand` liam stdout depois de `WaitForExit` (deadlock de pipe); caminho validado por prefixo; `.tmp` órfão | Leitura concorrente do stdout, `PathSafety`, `finally` para limpar `.tmp`, versão do app via `AssemblyInformationalVersion` |
| `LlamaCppValidator` | `HttpResponseMessage` não descartado; path check por prefixo | `using var response`; `PathSafety` |
| Tema | Default inconsistente (`AppConfig`, `ThemeManager`, `ThemeData`, wizard usavam `Light`; app e docs assumem `Dark`) | Default `Dark` em todos os pontos |
| `ProfileService` / `ProfileStore` | Parser aceitava nomes inválidos, porta fora de faixa, comentários inline não tratados; unescape em duas passadas corrompia `\\\"`; `Active` não escapado nem limpo quando inexistente; `.tmp` órfão | Validação de nome/porta, `StripInlineComment`, unescape single-pass, escape de `\r\n\t` e `Active`, limpeza de `Active` inválido em load/save, escrita atômica com `finally`; `Create/Edit/Duplicate` validam nomes |
| Escritas atômicas | `.tmp` podia sobrar se `File.Move` falhasse (`ConfigService`, `ThemeManager`, `AppPersistenceService`, etc.) | `try/finally` em todos; `LocalizationService.SaveLanguage` agora também é atômico |
| `MainWindow` | `RefreshLocalization` chamava `NavigateTo(_currentPage)`, recriando a página a cada troca de idioma; `IncrementMessageCount` não thread-safe; `OnClosing` instanciava `AgentView` sob demanda; About com `v0.1.0-dev` fixo | Removido o `NavigateTo`; `Interlocked.Increment`; verifica `ContentArea.Content is AgentView`; usa `HardwareProfiler.AppVersion` |
| `App` | `OnUnhandledException` anexava `InnerException?.Message` vazio | Só inclui inner exception quando presente |
| `ServerView` | Assinaturas de eventos no construtor e remoção em `OnUnloaded` sem reassinar em `OnLoaded` (view cacheada parava de atualizar) | Assina em `OnLoaded`, remove em `OnUnloaded` |
| `LogsView` | `EntriesChanged` assinado no construtor e novamente em `OnLoaded` (dupla assinatura) | Removida a assinatura do construtor |
| `AgentView` | `OnUnloaded` removia `Loaded`/`Unloaded` e handlers dos timers (após voltar à página, autosave/timer paravam); cancelamento podia esperar `stderrTask` indefinidamente com o processo vivo | Mantém handlers de classe e ticks; para timers em `OnUnloaded`; em cancelamento mata o processo antes de aguardar stderr e lança `OperationCanceledException` |
| `ChatView` | `HttpResponseMessage` não descartado; `_cts` podia ser anulado por `OnUnloaded` e causar `NullReferenceException` no catch; CTS descartado de forma duplicada | `using var response`; CTS local `generationCts` usado no catch/finally; `OnUnloaded` apenas cancela; `using`/dispose único |
| `DashboardView` | Coleta de hardware síncrona na UI; `GetAsync` sem dispose; probe sem validar host/porta; `LoadAdvisor` chamava `Collect()` na UI | `Task.Run` para `HardwareProfiler.Collect`; `using var response`; validação de host local + porta; `LoadAdvisor` não coleta hardware |
| `ConfigurationAdvisorView` | `HardwareProfiler.Collect()` síncrono no construtor da view | Coleta assíncrona em `OnLoaded` via `Task.Run` |
| `ModelsView` | `FileSystemWatcher` continuava ativo após sair da página e não era religado ao voltar | `StopWatcher()` em `OnUnloaded`; reinicia em `OnLoaded` |
| `WorkspaceView` | `Dispatcher.BeginInvoke` não observado (CS4014) | `_ = Dispatcher.BeginInvoke(...)` |
| `SettingsView` | Teste de conexão sem validar host/porta e sem descartar a resposta | Validação de host/porta + `using var response` |
| `ConfigurationWizardView` | Porta sem faixa; `Theme = "Light"` fixo | Porta validada `1..65535`; tema padrão (Dark) |

## Preparação para GitHub

- `LICENSE` (MIT), `.gitignore` (Rust, .NET, runtime/artefatos), `.gitattributes`
  (normalização LF/CRLF e binários), `.editorconfig`.
- `.github/workflows/ci.yml`: job Rust em `windows-latest` (`fmt --check`,
  `clippy -D warnings`, `test --workspace --no-fail-fast`) e job .NET
  (`restore` + `build -c Release -warnaserror`), com cache de Cargo e
  `permissions: contents: read`.
- `.github/dependabot.yml` (Cargo, NuGet, GitHub Actions, semanal).
- Templates: `.github/ISSUE_TEMPLATE/{bug_report,feature_request,config}.yml`,
  `.github/PULL_REQUEST_TEMPLATE.md`.
- Documentos: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1),
  `SECURITY.md`, `SUPPORT.md`.
- Versões alinhadas em **1.3.0** (Cargo workspace, csproj, changelog);
  `rust-version = "1.91"` (edição 2024, let-chains, `str::floor_char_boundary`), herdado por todos os crates; dependências internas não utilizadas removidas de `[workspace.dependencies]` para manter o clippy `-D warnings` limpo em toolchains mais novas.
- README atualizado (20 crates, 382 testes, passo de build do CLI Rust, links de
  contribuição/segurança); TODO e CHANGELOG atualizados.
- Removidos 80 arquivos `.bak` gerados por testes antigos em
  `crates/llamadev-patch/`.

## Pós-publicação (2026-12-30)

- Repositório público criado em `luizfernando1096lf-art/LlamaDev` (o usuário
  `luizfernando1096` não existia; a conta autenticada disponível era
  `luizfernando1096lf-art`). Links de `OWNER` substituídos.
- Habilitados: alertas de vulnerabilidade, atualizações de segurança automáticas
  do Dependabot, secret scanning com push protection, Discussions e
  private vulnerability reporting. MIT detectada pelo GitHub.
- PRs do Dependabot: #1 (setup-dotnet 4→6), #2 (checkout 4→7), #3 (reqwest
  0.12→0.13), #5 (futures-util 0.3.33→0.34), #6 (toml 0.8→1.2), #7
  (tracing-subscriber 0.3.23→0.24) e #8 (rustls 0.23.42→0.49) mergeados com CI
  verde; #4 (uuid 1.24→1.30) foi substituído pelo PR agrupado #9 (uuid +
  serde, serde_json, tokio, async-trait, thiserror, anyhow e chrono em
  minor/patch), também mergeado com CI verde.
- Dependabot configurado para agrupar atualizações minor/patch por ecossistema
  (Cargo, NuGet, GitHub Actions); majors continuam em PRs individuais.
- Badges adicionados ao README (CI, licença MIT, Rust 1.91+, .NET 8, versão).
- Limpeza local feita (arquivos ignorados, não publicados): `target/` (6,3 GB
  liberados), `_release/`, `ui/_release/`, `.llamadev/`, `tmp/`, `Hello.cs`,
  `test_output.txt`, `test_results.txt` e `bin/`/`obj/`. Mantidos
  `projetos/`, `migrations/`, `proto/` e `Leia a documentação existente antes.txt`
  (este último é o guia de escopo do usuário).

## Acompanhamento das sugestões (2026-12-31)

Itens 3, 4, 6, 7, 8, 9 e 10 implementados; itens 1 e 2 concluídos/decididos;
item 5 permanece pendente de definição de empacotamento.

| # | Status | Resultado |
|---|---|---|
| 1 | Concluído | Links, badges e metadados apontam para `luizfernando1096lf-art/LlamaDev`. |
| 2 | Decidido | Artefatos temporários removidos; `projetos/`, `migrations/`, `proto/`, `tests/`, `LlamaDev/` e o guia local mantidos por decisão do usuário (ignorados pelo git). |
| 3 | Implementado | Novo projeto `ui/LlamaDev.UI.Core.Tests` (xUnit 2.6.2) com 49 testes para `PathSafety`, `ProfileService`/`ProfileStore`, `ConfigService`, `CommandBuilder` e `ServerProcessService.ResolveModelPath`; CI executa `dotnet test`. |
| 4 | Implementado | 51 linhas de dependências não usadas removidas de 19 crates (ex.: `anyhow` em `llamadev-permission`, `uuid` dev-dep em `llamadev-connector`); `[workspace.dependencies]` mantém apenas dependências referenciadas. |
| 5 | Pendente | `.github/workflows/release.yml` adiado até definir empacotamento/assinatura (registrado em `TODO.md`). |
| 6 | Implementado | `AgentView` localizado com 65 chaves `Agent_*` nos 3 arquivos `Strings` (489 chaves sincronizadas); títulos, passos, status, resumo de resultado e erros usam `Strings`. |
| 7 | Implementado | `ModelsView.LoadModels` executa a varredura de `*.gguf` em `Task.Run` com guarda de versão (`_loadVersion`) contra cargas concorrentes. |
| 8 | Implementado (ajustado) | Verificação real mostrou que `ErrorLight` e `NavButtonActive` são usadas em code-behind e foram mantidas; removidas apenas `InputBorderBrush`, `SeparatorBrush` e `ToolbarBackground` de `App.xaml`, `Themes/Dark.xaml` e `Themes/Light.xaml`. |
| 9 | Implementado | 9 relatórios históricos movidos para `docs/archive/` com `docs/archive/README.md`; referências em README e `PHASES.md` atualizadas. |
| 10 | Implementado | `ui/LlamaDev.sln` inclui Core, UI, Core.Tests e `StressTestTool`; CI restaura/compila a solução; `StressTestTool` recebe o caminho do executável por argumento ou `LLAMADEV_UI_EXE` em vez de caminho fixo. |

Validação local em 2026-12-31: `dotnet build ui/LlamaDev.sln -c Release -warnaserror`
(0 erros/0 avisos), `dotnet test` (49/49), `cargo fmt --all -- --check`,
`cargo metadata --locked`, `cargo clippy --workspace --all-targets -- -D warnings`
e `cargo test --workspace` (382/382). Para o build local com gnullvm, as features
TLS do `reqwest` foram desabilitadas temporariamente porque `aws-lc-sys` exige
`clang`; o CI em `windows-latest` valida a configuração completa.

## Sugestões fora do escopo (histórico - 2026-12-30)

1. **Repositório remoto**: substituir `OWNER` quando o repositório for movido
   para outra conta/org (atualmente os links apontam para
   `luizfernando1096lf-art/LlamaDev`). Badges já adicionados ao README.
2. **Limpeza de artefatos locais** antes do primeiro commit: confirmar e remover
   `projetos/`, `migrations/`, `proto/`, `tests/` (raiz), `tmp/`, `_release/`,
   `ui/_release/`, `LlamaDev/` (diretório vazio), `Hello.cs`, `test_output.txt`,
   `test_results.txt` e `Leia a documentação existente antes.txt`. Todos (exceto
   os três últimos, já cobertos) devem ser avaliados quanto a conteúdo útil.
3. **Projeto de testes C#**: não existe projeto de testes automatizados para
   `LlamaDev.UI.Core`; adicionar xUnit cobrindo `PathSafety`, `ProfileService`,
   `ConfigService`, `ServerProcessService.ResolveModelPath` e `CommandBuilder`.
4. **Dependências não utilizadas**: revisar `Cargo.toml` dos crates (ex.:
   `anyhow` em `llamadev-permission`) com `cargo machete`/`cargo udeps`.
5. **Release workflow**: adicionar `.github/workflows/release.yml` para publicar
   binários assinados quando houver definição de empacotamento (o diretório
   `_release/` atual é local e não versionado).
6. **Localização do AgentView**: vários textos do `AgentView` ainda estão
   hardcoded em inglês (`"Executing pipeline..."`, `"Completed"`, etc.); migrar
   para `Strings` (3 arquivos sincronizados).
7. **Scan de modelos**: `ModelsView.LoadModels` enumera `*.gguf` de forma
   recursiva na thread de UI; para pastas muito grandes, mover a varredura para
   `Task.Run`.
8. **Chaves XAML não utilizadas**: `ErrorLight`, `InputBorderBrush`,
   `NavButtonActive`, `SeparatorBrush`, `ToolbarBackground` estão definidas nos
   dicionários e não são referenciadas; remover ou usar.
9. **Relatórios antigos em `docs/`**: considerar mover os relatórios históricos
   para `docs/archive/` para destacar a documentação atual.
10. **`StressTestTool`**: projeto não está na solução nem é compilado pelo CI;
    validar se ainda é necessário e, se sim, incluí-lo em um `.sln`.
