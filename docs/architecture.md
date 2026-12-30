# LlamaDev — Documento de Arquitetura

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Atualizado — reflete estado real do código

---

## Sumário

1. Visão Geral
2. Objetivos
3. Requisitos Funcionais
4. Requisitos Não Funcionais
5. Arquitetura Completa
6. Fluxo do Chat
7. Fluxo do Agent
8. Componentes Implementados
9. Componentes Stub (não implementados)
10. Estrutura de Pastas
11. Persistência
12. Comunicação com llama.cpp
13. Roadmap

---

## 1. Visão Geral

LlamaDev é um agente de desenvolvimento para Windows projetado desde o início para operar com modelos de linguagem locais via API OpenAI-compatível do llama.cpp. Ao contrário de ferramentas como o Aider, que foram projetadas para APIs de nuvem e adaptadas para modelos locais, LlamaDev nasce com o modelo local como cidadão de primeira classe.

O produto central não é a interface gráfica — é o **Agent Engine**, um motor de agentes eficiente, rápido, econômico em tokens e robusto. A interface (WPF/WinUI 3) é apenas um canal de interação. Toda a inteligência operacional reside no engine, não no LLM.

O sistema é composto por módulos independentes comunicando-se via interfaces trait bem definidas, permitindo substituição, teste e evolução independentes.

---

## 2. Objetivos

### 2.1 Objetivos Primários

| Objetivo | Métrica Alvo | Como Aider faz hoje |
|---|---|---|
| Economia de contexto | 60-80% menos tokens por interação | Envia arquivos inteiros repetidamente |
| Economia de tokens | 50-70% menos tokens que Aider | Sem otimização de contexto |
| Velocidade | Resposta em <2s para comandos simples | Latência de rede + overhead |
| Robustez | Zero crashes por sessão, retry automático | Falha em rede causa perda |
| Organização | Sessões salvas e restauráveis | Histórico simples |
| Planejamento | Decomposição automática de tarefas | Dependente do modelo |
| Facilidade de configuração | Setup em <5 minutos | Configuração complexa |
| Experiência para modelos locais | Zero configuração para llama.cpp | Adaptado para API OpenAI |

### 2.2 Filosofia Técnica

O LLM é um executor de tarefas, não um tomador de decisões. O Agent Engine controla:

- O que entra no contexto (seleção de arquivos)
- Quando enviar requisições (batching, debounce)
- Como interpretar respostas (parser robusto)
- O que fazer com o resultado (aplicação de patches)
- Quando pedir mais informação (decomposição de tarefas)

O LLM apenas:
- Raciocina sobre o problema
- Gera código
- Responde perguntas
- Sugere abordagens (que o engine valida)

---

## 3. Requisitos Funcionais

### 3.1 Core

| ID | Requisito | Prioridade |
|---|---|---|
| RF-001 | Chat interativo com o LLM | P0 |
| RF-002 | Geração e aplicação automática de patches | P0 |
| RF-003 | Integração com Git (commit, diff, history) | P0 |
| RF-004 | Compilação automática pós-patch | P0 |
| RF-005 | Correção automática pós-build | P1 |
| RF-006 | Planejamento de tarefas | P1 |
| RF-007 | Undo de patches | P1 |
| RF-008 | Terminal integrado | P1 |
| RF-009 | Histórico de sessões | P1 |
| RF-010 | Memória persistente do projeto | P1 |

### 3.2 Contexto Inteligente

| ID | Requisito | Prioridade |
|---|---|---|
| RF-011 | Índice semântico do projeto | P0 |
| RF-012 | Seleção automática de arquivos relevantes | P0 |
| RF-013 | Busca semântica no código | P1 |
| RF-014 | Análise AST via Tree-sitter | P1 |
| RF-015 | Cache de contexto por sessão | P1 |

### 3.3 UI

| ID | Requisito | Prioridade |
|---|---|---|
| RF-016 | Diff visual de patches | P1 |
| RF-017 | Seleção manual de arquivos | P1 |
| RF-018 | Criação automática de projetos | P2 |
| RF-019 | Refatoração guiada | P2 |
| RF-020 | Correção de bugs guiada | P2 |

---

## 4. Requisitos Não Funcionais

| ID | Requisito | Métrica |
|---|---|---|
| RNF-001 | Startup < 2 segundos | Tempo de inicialização |
| RNF-002 | RAM < 200MB em uso normal | Resident Set Size |
| RNF-003 | CPU < 5% em idle | Utilização de CPU |
| RNF-004 | Suporte a projetos com 10.000+ arquivos | Escalabilidade |
| RNF-005 | Latência de resposta < 2s para operações síncronas | Tempo de resposta |
| RNF-006 | Compatível com Windows 10+ | Plataforma |
| RNF-007 | Arquitetura testável (90%+ cobertura unitária) | Testabilidade |
| RNF-008 | Zero dependência de internet (exceto modelo) | Offline-first |
| RNF-009 | Modularidade: cada módulo compilável separadamente | Independência |
| RNF-010 | Compatível com qualquer modelo via API OpenAI-compatível | Portabilidade |

---

## 5. Arquitetura Completa

### 5.1 Diagrama de Camadas

```
┌─────────────────────────────────────────────────────────┐
│                     UI Layer (WPF/WinUI 3)              │
│                   IPC: gRPC / Named Pipes               │
├─────────────────────────────────────────────────────────┤
│                    Agent Engine (Core)                   │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ Workflow  │ │  State   │ │ Command  │ │  Event   │  │
│  │ Executor  │ │ Machine  │ │ Pipeline │ │  Bus     │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
├─────────────────────────────────────────────────────────┤
│                   Service Layer                         │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ Context  │ │  Prompt  │ │  Patch   │ │  Build   │  │
│  │ Engine   │ │ Builder  │ │  Engine  │ │  Engine  │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │  Git     │ │  Memory  │ │ Semantic │ │ Terminal │  │
│  │  Engine  │ │  Engine  │ │  Search  │ │  Engine  │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
├─────────────────────────────────────────────────────────┤
│                   Infrastructure Layer                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ Project  │ │  Llama   │ │  Tree-   │ │ SQLite   │  │
│  │ Indexer  │ │Connector │ │  sitter  │ │ Database │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
│  ┌──────────┐ ┌──────────┐                             │
│  │  Cache   │ │  Config  │                             │
│  │  Manager │ │  Manager │                             │
│  └──────────┘ └──────────┘                             │
└─────────────────────────────────────────────────────────┘
```

### 5.2 Princípios de Arquitetura

1. **Dependency Inversion**: Camadas superiores dependem de abstrações (traits), não de implementações
2. **Single Responsibility**: Cada módulo tem exatamente uma razão para mudar
3. **Open/Closed**: Extensível via plugins sem modificar código existente
4. **Interface Segregation**: Interfaces pequenas e específicas
5. **Event-Driven Internamente**: Módulos se comunicam via Event Bus para desacoplamento
6. **Request-Response Externamente**: UI se comunica via gRPC/IPC

---

## 6. Fluxo Interno

### 6.1 Fluxo Geral de uma Interação

```
Usuário digita mensagem
        │
        ▼
    UI Layer
        │
        ▼ (IPC)
    Agent Engine
        │
        ├──► Context Engine: seleciona arquivos relevantes
        │         │
        │         ▼
        │    Project Indexer: busca no índice
        │         │
        │         ▼
        │    Semantic Search: busca por significado
        │
        ├──► Prompt Builder: monta o prompt
        │         │
        │         ▼
        │    Memory Engine: recupera contexto relevante
        │         │
        │         ▼
        │    Compila prompt final
        │
        ├──► Llama Connector: envia ao modelo
        │         │
        │         ▼
        │    Recebe resposta (streaming)
        │
        ├──► Patch Engine: parseia e valida patches
        │         │
        │         ▼
        │    Aplica patches ao código
        │
        ├──► Build Engine: compila (se aplicável)
        │         │
        │         ▼
        │    Se falhou → Gera novo prompt de correção
        │    Se OK → Continua
        │
        ├──► Git Engine: opcionalmente cria commit
        │
        ├──► Memory Engine: salva aprendizado
        │
        ▼
    UI exibe resultado
```

---

## 7. Componentes

### 7.1 Agent Engine

**Responsabilidade:** Orquestrar todo o ciclo de vida de uma interação.

**Componentes internos:**
- `WorkflowExecutor`: Executa sequências de passos
- `StateMachine`: Gerencia estados da conversa
- `CommandPipeline`: Processa comandos especiais
- `EventBus`: Distribui eventos entre módulos

**Dependências:** Todos os outros módulos (via traits).

### 7.2 Context Engine

**Responsabilidade:** Determinar quais arquivos e informações incluir no contexto de cada requisição ao LLM.

**Componentes internos:**
- `FileSelector`: Seleciona arquivos automaticamente
- `RelevanceScorer`: Pontua relevância de arquivos
- `ContextTruncator`: Trunca contexto para caber no limite do modelo
- `DiffCollector`: Coleta diffs recentes

**Dependências:** Project Indexer, Semantic Search, Memory Engine.

### 7.3 Prompt Builder

**Responsabilidade:** Montar o prompt final a ser enviado ao LLM, otimizado para economia de tokens.

**Componentes internos:**
- `SystemPromptBuilder`: Constrói o system prompt
- `ContextAssembler`: Monta o contexto com arquivos
- `InstructionFormatter`: Formata instruções
- `TokenEstimator`: Estima tokens antes de enviar
- `PromptCompressor`: Comprime prompt se exceder limite

**Dependências:** Context Engine, Memory Engine, Config Manager.

### 7.4 Patch Engine

**Responsabilidade:** Extrair, validar e aplicar patches no código fonte.

**Componentes internos:**
- `PatchParser`: Extrai patches da resposta do LLM
- `PatchValidator`: Valida estrutura e aplicabilidade
- `PatchApplicator`: Aplica patches aos arquivos
- `PatchReverter`: Desfaz patches (undo)
- `DiffGenerator`: Gera diffs visuais

**Dependências:** Project Indexer, Git Engine (para backup).

### 7.5 Build Engine

**Responsabilidade:** Compilar o projeto e detectar erros.

**Componentes internos:**
- `BuildDetector`: Detecta sistema de build (cargo, msbuild, etc.)
- `BuildExecutor`: Executa compilação
- `ErrorParser`: Parseia erros de compilação
- `FixSuggester`: Sugere correções para erros

**Dependências:** Terminal Engine, Project Indexer.

### 7.6 Git Engine

**Responsabilidade:** Todas as operações Git necessárias.

**Componentes internos:**
- `RepositoryManager`: Abre e gerencia repositórios
- `DiffAnalyzer`: Analisa diffs
- `CommitManager`: Cria e gerencia commits
- `BranchManager`: Gerencia branches
- `HistoryBrowser`: Navega histórico

**Dependências:** libgit2.

### 7.7 Memory Engine

**Responsabilidade:** Manter memória persistente do projeto e das interações.

**Componentes internos:**
- `SessionStore`: Armazena sessões
- `ProjectMemory`: Memória do projeto (decisões, padrões)
- `ConversationMemory`: Resumo de conversas anteriores
- `LearningStore`: Aprendizados acumulados

**Dependências:** SQLite, Config Manager.

### 7.8 Semantic Search

**Responsabilidade:** Busca por significado no código fonte.

**Componentes internos:**
- `EmbeddingGenerator`: Gera embeddings locais
- `VectorIndex`: Índice vetorial em memória
- `SearchEngine`: Executa buscas semânticas
- `HybridSearch`: Combina busca semântica + lexical

**Dependências:** Tree-sitter, SQLite.

### 7.9 Project Indexer

**Responsabilidade:** Manter um índice atualizado de todo o projeto.

**Componentes internos:**
- `FileSystemWatcher`: Monitora mudanças
- `ASTAnalyzer`: Analisa AST dos arquivos
- `SymbolExtractor`: Extrai símbolos (funções, classes, etc.)
- `DependencyGraph`: Grafo de dependências
- `IndexStore`: Armazena o índice

**Dependências:** Tree-sitter, SQLite.

### 7.10 Llama Connector

**Responsabilidade:** Comunicar com o modelo via API OpenAI-compatível.

**Componentes internos:**
- `ApiClient`: Cliente HTTP para a API
- `StreamProcessor`: Processa streaming de respostas
- `ModelCapabilities`: Detecta capabilities do modelo
- `ConnectionPool`: Gerencia conexões
- `RetryPolicy`: Políticas de retry

**Dependências:** HTTP client (reqwest/hyper).

### 7.11 Terminal Engine

**Responsabilidade:** Executar comandos de terminal de forma segura.

**Componentes internos:**
- `CommandRunner`: Executa comandos
- `OutputCapturer`: Captura stdout/stderr
- `ProcessManager`: Gerencia processos
- `Sandbox`: Isolamento de processos

**Dependências:** Windows API.

### 7.12 Infrastructure

| Componente | Responsabilidade |
|---|---|
| `Config Manager` | Carrega e valida configurações |
| `Cache Manager` | Gerencia cache em disco e memória |
| `Database` | SQLite para persistência |
| `Plugin System` | Carrega e gerencia plugins |
| `Event Bus` | Distribui eventos assíncronos |
| `Logger` | Logging estruturado |
| `Error Handler` | Tratamento centralizado de erros |

---

## 8. Comunicação entre Módulos

### 8.1 Princípios

1. **Traits para dependências**: Módulos dependem de traits, nunca de implementações concretas
2. **Event Bus para desacoplamento**: Eventos assíncronos entre módulos
3. **gRPC para UI↔Engine**: Comunicação entre processos
4. **Zero compartilhamento de estado**: Cada módulo owns seu estado

### 8.2 Padrões de Comunicação

```
UI ←─────────gRPC/Named Pipes─────────→ Agent Engine
                                            │
                                    ┌───────┼───────┐
                                    │       │       │
                              Context Engine │   Patch Engine
                                    │       │       │
                              Prompt Builder │   Build Engine
                                    │       │       │
                              Memory Engine  │   Git Engine
                                            │
                                    Event Bus (async)
```

### 8.3 Interface Traits (Rust)

Cada módulo expõe uma trait:

```rust
// Exemplo conceitual
trait ContextEngine: Send + Sync {
    async fn select_files(&self, query: &str, project: &Project) -> Result<Vec<FilePath>>;
    async fn build_context(&self, files: &[FilePath], limit: usize) -> Result<Context>;
}

trait PatchEngine: Send + Sync {
    async fn parse(&self, response: &str) -> Result<Vec<Patch>>;
    async fn validate(&self, patches: &[Patch]) -> Result<Vec<ValidPatch>>;
    async fn apply(&self, patches: &[ValidPatch]) -> Result<ApplyResult>;
    async fn revert(&self, apply_result: &ApplyResult) -> Result<()>;
}
```

### 8.4 Event Bus

Eventos do sistema:

| Evento | Emissor | Consumidor |
|---|---|---|
| `UserMessageReceived` | UI | Agent Engine |
| `ContextFilesSelected` | Context Engine | Prompt Builder |
| `PromptReady` | Prompt Builder | Llama Connector |
| `LlmResponseReceived` | Llama Connector | Patch Engine |
| `PatchApplied` | Patch Engine | Build Engine |
| `BuildCompleted` | Build Engine | Agent Engine |
| `BuildFailed` | Build Engine | Agent Engine |
| `CommitCreated` | Git Engine | UI |
| `ErrorOccurred` | Qualquer | Agent Engine, UI |
| `SessionSaved` | Memory Engine | UI |

---

## 9. Estrutura de Pastas

```
LlamaDev/
├── crates/
│   ├── llamadev-agent/          # Agent Engine (core orchestrator)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── workflow/
│   │   │   ├── state/
│   │   │   ├── command/
│   │   │   └── event/
│   │   └── Cargo.toml
│   │
│   ├── llamadev-context/        # Context Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── selector/
│   │   │   ├── scorer/
│   │   │   ├── truncator/
│   │   │   └── diff_collector.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-prompt/         # Prompt Builder
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── system/
│   │   │   ├── assembler/
│   │   │   ├── compressor/
│   │   │   └── token_estimator.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-patch/          # Patch Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── parser/
│   │   │   ├── validator.rs
│   │   │   ├── applicator.rs
│   │   │   └── reverter.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-build/          # Build Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── detector/
│   │   │   ├── executor/
│   │   │   ├── error_parser.rs
│   │   │   └── fixer.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-git/            # Git Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── repository.rs
│   │   │   ├── diff.rs
│   │   │   ├── commit.rs
│   │   │   └── branch.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-memory/         # Memory Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── session.rs
│   │   │   ├── project.rs
│   │   │   ├── conversation.rs
│   │   │   └── learning.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-search/         # Semantic Search
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── embedding.rs
│   │   │   ├── vector_index.rs
│   │   │   ├── search.rs
│   │   │   └── hybrid.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-indexer/        # Project Indexer
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── watcher.rs
│   │   │   ├── ast.rs
│   │   │   ├── symbols.rs
│   │   │   ├── dependencies.rs
│   │   │   └── store.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-connector/      # Llama Connector
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── client.rs
│   │   │   ├── stream.rs
│   │   │   ├── capabilities.rs
│   │   │   └── retry.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-terminal/       # Terminal Engine
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── runner.rs
│   │   │   ├── capture.rs
│   │   │   └── process.rs
│   │   └── Cargo.toml
│   │
│   ├── llamadev-common/         # Tipos compartilhados
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── error.rs
│   │   │   ├── config.rs
│   │   │   ├── project.rs
│   │   │   └── events.rs
│   │   └── Cargo.toml
│   │
│   └── llamadev-infrastructure/ # Infraestrutura
│       ├── src/
│       │   ├── lib.rs
│       │   ├── cache/
│       │   ├── database/
│       │   ├── plugin/
│       │   ├── event_bus.rs
│       │   ├── logger.rs
│       │   └── config_manager.rs
│       └── Cargo.toml
│
├── ui/
│   ├── LlamaDev.UI/             # WPF/WinUI 3
│   │   ├── App.xaml
│   │   ├── MainWindow.xaml
│   │   ├── ViewModels/
│   │   ├── Views/
│   │   ├── Services/
│   │   ├── Converters/
│   │   ├── Controls/
│   │   └── LlamaDev.UI.csproj
│   │
│   └── LlamaDev.UI.Core/        # Shared UI logic
│       ├── Services/
│       ├── Models/
│       └── LlamaDev.UI.Core.csproj
│
├── proto/
│   ├── agent.proto              # gRPC definitions
│   └── context.proto
│
├── migrations/
│   ├── 001_initial.sql
│   └── 002_add_memory.sql
│
├── plugins/                     # Plugin SDK examples
│   └── README.md
│
├── tests/
│   ├── integration/
│   └── e2e/
│
├── docs/
│   └── architecture.md
│
├── Cargo.toml                   # Workspace
├── LlamaDev.sln                 # .NET Solution
├── build.rs
└── README.md
```

---

## 10. Fluxo do Agent Engine

```
┌─────────────────────────────────────────┐
│           Agent Engine                   │
│                                         │
│  ┌───────────────────────────────────┐  │
│  │         State Machine             │  │
│  │                                   │  │
│  │  Idle → Receiving → Processing    │  │
│  │    ↑                      │       │  │
│  │    │                      ▼       │  │
│  │  Complete ←── Error ←── Applying  │  │
│  │                         │         │  │
│  │                         ▼         │  │
│  │                      Building     │  │
│  │                         │         │  │
│  │                    ┌────┴────┐    │  │
│  │                    ▼         ▼    │  │
│  │                 Success    Failed │  │
│  │                    │         │    │  │
│  │                    ▼         ▼    │  │
│  │                 Complete   Retry  │  │
│  └───────────────────────────────────┘  │
│                                         │
│  ┌───────────────────────────────────┐  │
│  │         Workflow Executor         │  │
│  │                                   │  │
│  │  1. Receber mensagem do usuário   │  │
│  │  2. Classificar intenção          │  │
│  │  3. Executar workflow apropriado  │  │
│  │  4. Coletar resultado             │  │
│  │  5. Retornar para UI              │  │
│  └───────────────────────────────────┘  │
│                                         │
│  ┌───────────────────────────────────┐  │
│  │         Command Pipeline          │  │
│  │                                   │  │
│  │  /plan → PlanWorkflow             │  │
│  │  /build → BuildWorkflow           │  │
│  │  /undo → UndoWorkflow             │  │
│  │  /diff → DiffWorkflow             │  │
│  │  /history → HistoryWorkflow       │  │
│  │  /memory → MemoryWorkflow         │  │
│  │  (default) → ChatWorkflow         │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
```

### 10.1 Workflows

| Workflow | Descrição | Módulos envolvidos |
|---|---|---|
| `ChatWorkflow` | Conversa + patch + build | Context, Prompt, Connector, Patch, Build, Memory |
| `PlanWorkflow` | Decomposição de tarefas | Context, Prompt, Connector, Memory |
| `BuildWorkflow` | Compilação manual | Build, Terminal |
| `UndoWorkflow` | Desfazer último patch | Patch, Git |
| `DiffWorkflow` | Mostrar diffs | Patch, Git |
| `HistoryWorkflow` | Histórico de sessões | Memory |
| `MemoryWorkflow` | Gerenciar memória | Memory |
| `FixWorkflow` | Correção automática pós-erro | Build, Context, Prompt, Connector, Patch |

---

## 11. Fluxo do Context Engine

```
┌──────────────────────────────────────────────────┐
│              Context Engine                       │
│                                                  │
│  Input: mensagem do usuário + projeto atual       │
│                                                  │
│  Passo 1: Seleção Automática                     │
│  ┌────────────────────────────────────────────┐  │
│  │  1.1 Buscar por arquivos mencionados       │  │
│  │      explicitamente na mensagem             │  │
│  │                                            │  │
│  │  1.2 Buscar por símbolos relevantes        │  │
│  │      (funções, classes, variáveis)          │  │
│  │                                            │  │
│  │  1.3 Buscar por padrões semânticos         │  │
│  │      (embeddings + BM25)                    │  │
│  │                                            │  │
│  │  1.4 Incluir arquivos modificados           │  │
│  │      recentemente                           │  │
│  │                                            │  │
│  │  1.5 Incluir arquivos relacionados          │  │
│  │      (imports, dependências)                │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 2: Pontuação                              │
│  ┌────────────────────────────────────────────┐  │
│  │  Cada arquivo recebe score:                 │  │
│  │  - Menção explícita: +10                    │  │
│  │  - Símbolo referenciado: +8                 │  │
│  │  - Semântica similar: +6 (normalizado)      │  │
│  │  - Modificado recentemente: +4              │  │
│  │  - Importado: +3                            │  │
│  │  - No mesmo diretório: +1                   │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 3: Seleção Final                          │
│  ┌────────────────────────────────────────────┐  │
│  │  3.1 Ordenar por score                      │  │
│  │  3.2 Selecionar top-N por limite de tokens  │  │
│  │  3.3 Se arquivo muito grande:               │  │
│  │      - Extrair apenas trecho relevante      │  │
│  │      - Usar Tree-sitter para extrair        │  │
│  │        definição + contexto                 │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 4: Construção do Contexto                 │
│  ┌────────────────────────────────────────────┐  │
│  │  4.1 Formatar arquivos selecionados         │  │
│  │  4.2 Adicionar metadados (path, linguagem)  │  │
│  │  4.3 Estimar tokens totais                  │  │
│  │  4.4 Se exceder limite: truncar ou dividir  │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Output: Context { files: Vec<FileContext>,       │
│                   total_tokens: usize }           │
└──────────────────────────────────────────────────┘
```

---

## 12. Fluxo do Prompt Builder

```
┌──────────────────────────────────────────────────┐
│              Prompt Builder                       │
│                                                  │
│  Input: Context + Config + UserMessage           │
│                                                  │
│  Passo 1: System Prompt                          │
│  ┌────────────────────────────────────────────┐  │
│  │  - Role: "Você é LlamaDev..."              │  │
│  │  - Regras de formatação de patch            │  │
│  │  - Restrições de segurança                  │  │
│  │  - Instruções de resposta                   │  │
│  │  - Template fixo por modo (chat/plan/fix)   │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 2: Context Assembly                       │
│  ┌────────────────────────────────────────────┐  │
│  │  - Arquivos relevantes (do Context Engine)  │  │
│  │  - Memória do projeto                       │  │
│  │  - Estado atual da sessão                   │  │
│  │  - Histórico recente (últimas N mensagens)  │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 3: User Instruction                      │
│  ┌────────────────────────────────────────────┐  │
│  │  - Mensagem do usuário                      │  │
│  │  - Comandos especiais processados           │  │
│  │  - Instruções adicionais do workflow        │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 4: Otimização                             │
│  ┌────────────────────────────────────────────┐  │
│  │  4.1 Estimar tokens do prompt completo      │  │
│  │  4.2 Se dentro do limite: OK                │  │
│  │  4.3 Se exceder:                            │  │
│  │      - Priorizar: system > user > context   │  │
│  │      - Remover arquivos menos relevantes    │  │
│  │      - Truncar arquivos grandes              │  │
│  │      - Resumir histórico antigo              │  │
│  │  4.4 Validar que resposta cabe no budget     │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Output: Prompt {                                │
│    system: String,                               │
│    context: Vec<FileContext>,                     │
│    messages: Vec<Message>,                        │
│    estimated_tokens: usize                        │
│  }                                               │
└──────────────────────────────────────────────────┘
```

### 12.1 Estratégia de Compressão de Prompt

```
Budget Total: 32K tokens (exemplo)
├── System Prompt: 800 tokens (fixo)
├── Resposta esperada: 2048 tokens (reservado)
├── Histórico: 4096 tokens (últimas 10 mensagens)
├── Memória: 1024 tokens
└── Arquivos: ~24K tokens (variável)
    ├── Arquivo #1 (main.rs): 8K tokens
    ├── Arquivo #2 (lib.rs): 6K tokens
    ├── Arquivo #3 (utils.rs): 4K tokens
    ├── Trecho relevante de #4: 3K tokens
    └── Trecho relevante de #5: 3K tokens
```

---

## 13. Fluxo do Patch Engine

```
┌──────────────────────────────────────────────────┐
│              Patch Engine                         │
│                                                  │
│  Input: Resposta do LLM                          │
│                                                  │
│  Passo 1: Parse                                  │
│  ┌────────────────────────────────────────────┐  │
│  │  1.1 Detectar formato do patch:             │  │
│  │      - ```patch ... ``` (bloco markdown)    │  │
│  │      - SEARCH/REPLACE                       │  │
│  │      - Full file rewrite                    │  │
│  │                                            │  │
│  │  1.2 Extrair blocos de patch                │  │
│  │                                            │  │
│  │  1.3 Para cada bloco:                       │  │
│  │      - Identificar arquivo alvo             │  │
│  │      - Extrair conteúdo original            │  │
│  │      - Extrair conteúdo novo                │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 2: Validação                              │
│  ┌────────────────────────────────────────────┐  │
│  │  2.1 Verificar se arquivo existe            │  │
│  │  2.2 Verificar se conteúdo original         │  │
│  │      corresponde ao conteúdo atual          │  │
│  │  2.3 Verificar se patch é aplicável         │  │
│  │      (sem conflitos)                        │  │
│  │  2.4 Verificar sintaxe básica               │  │
│  │      (Tree-sitter validation)               │  │
│  │  2.5 Se patch inválido:                     │  │
│  │      - Log erro detalhado                   │  │
│  │      - Pedir correção ao LLM               │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 3: Backup                                 │
│  ┌────────────────────────────────────────────┐  │
│  │  3.1 Criar snapshot dos arquivos            │  │
│  │      afetados antes de modificar            │  │
│  │  3.2 Salvar no SQLite (para undo)          │  │
│  │  3.3 Opcionalmente: commit Git              │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 4: Aplicação                              │
│  ┌────────────────────────────────────────────┐  │
│  │  4.1 Para cada patch válido:                │  │
│  │      - Ler arquivo atual                    │  │
│  │      - Aplicar substituições                │  │
│  │      - Verificar resultado                  │  │
│  │      - Escrever arquivo                     │  │
│  │                                            │  │
│  │  4.2 Verificar integridade:                 │  │
│  │      - Tree-sitter parse check              │  │
│  │      - Sem erros de sintaxe                 │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 5: Validação Pós-Aplicação                │
│  ┌────────────────────────────────────────────┐  │
│  │  5.1 Parse com Tree-sitter                  │  │
│  │  5.2 Se parse OK: sucesso                   │  │
│  │  5.3 Se parse falhou:                       │  │
│  │      - Reverter                            │  │
│  │      - Reportar erro                        │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Output: PatchResult {                           │
│    applied: Vec<AppliedPatch>,                   │
│    failed: Vec<FailedPatch>,                     │
│    backup_id: BackupId                           │
│  }                                               │
└──────────────────────────────────────────────────┘
```

---

## 14. Fluxo da Memória

```
┌──────────────────────────────────────────────────┐
│              Memory Engine                        │
│                                                  │
│  ┌────────────────────────────────────────────┐  │
│  │           Tipos de Memória                  │  │
│  │                                            │  │
│  │  1. Sessão:                                │  │
│  │     - Mensagens da sessão atual             │  │
│  │     - Estado do workflow                    │  │
│  │     - Arquivos modificados                  │  │
│  │     - Timestamps                            │  │
│  │                                            │  │
│  │  2. Projeto:                               │  │
│  │     - Decisões de arquitetura               │  │
│  │     - Padrões de código                     │  │
│  │     - Configurações importantes             │  │
│  │     - Convenções do projeto                 │  │
│  │                                            │  │
│  │  3. Conversa:                              │  │
│  │     - Resumo de sessões anteriores          │  │
│  │     - Decisões tomadas                      │  │
│  │     - Erros e soluções                      │  │
│  │                                            │  │
│  │  4. Aprendizado:                           │  │
│  │     - Padrões de correção                   │  │
│  │     - Preferências do usuário               │  │
│  │     - Estilo de código                      │  │
│  │     - Comandos frequentes                   │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  ┌────────────────────────────────────────────┐  │
│  │           Ciclo de Vida                     │  │
│  │                                            │  │
│  │  Salvar:                                   │  │
│  │    1. Ao final de cada sessão               │  │
│  │    2. Após cada patch aplicado              │  │
│  │    3. A cada N mensagens                    │  │
│  │    4. Quando usuário pede explicitamente    │  │
│  │                                            │  │
│  │  Recuperar:                                │  │
│  │    1. Ao iniciar nova sessão                │  │
│  │    2. Quando contexto é insuficiente        │  │
│  │    3. Quando usuário pergunta sobre         │  │
│  │       decisões passadas                     │  │
│  │    4. Para enriquecer prompts               │  │
│  │                                            │  │
│  │  Consolidar:                               │  │
│  │    1. Periodicamente (background)           │  │
│  │    2. Resumir sessões antigas               │  │
│  │    3. Extrair padrões                      │  │
│  │    4. Limpar dados obsoletos                │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  ┌────────────────────────────────────────────┐  │
│  │           Schema SQLite                     │  │
│  │                                            │  │
│  │  sessions:                                 │  │
│  │    id, project_path, started_at,           │  │
│  │    ended_at, summary, message_count         │  │
│  │                                            │  │
│  │  messages:                                 │  │
│  │    id, session_id, role, content,           │  │
│  │    timestamp, tokens_used                   │  │
│  │                                            │  │
│  │  project_memory:                           │  │
│  │    id, project_path, key, value,            │  │
│  │    category, created_at                     │  │
│  │                                            │  │
│  │  patches:                                  │  │
│  │    id, session_id, file_path,               │  │
│  │    original_content, new_content,           │  │
│  │    applied_at, reverted                     │  │
│  │                                            │  │
│  │  learnings:                                │  │
│  │    id, project_path, pattern,               │  │
│  │    description, confidence,                 │  │
│  │    occurrences, last_seen                   │  │
│  └────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────┘
```

---

## 15. Fluxo do Build Engine

```
┌──────────────────────────────────────────────────┐
│              Build Engine                         │
│                                                  │
│  Passo 1: Detecção                               │
│  ┌────────────────────────────────────────────┐  │
│  │  1.1 Verificar arquivos de build:           │  │
│  │      - Cargo.toml → cargo build            │  │
│  │      - package.json → npm run build        │  │
│  │      - *.csproj → dotnet build / msbuild   │  │
│  │      - CMakeLists.txt → cmake              │  │
│  │      - Makefile → make                     │  │
│  │      - *.sln → msbuild                     │  │
│  │                                            │  │
│  │  1.2 Cache do tipo de build detectado       │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 2: Execução                               │
│  ┌────────────────────────────────────────────┐  │
│  │  2.1 Executar comando de build              │  │
│  │  2.2 Capturar stdout e stderr              │  │
│  │  2.3 Timeout configurável                  │  │
│  │  2.4 Cancelar se usuário pedir              │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 3: Análise de Erros                       │
│  ┌────────────────────────────────────────────┐  │
│  │  3.1 Parsear erros por compilador:          │  │
│  │      - rustc errors                         │  │
│  │      - tsc errors                           │  │
│  │      - MSBuild errors                       │  │
│  │      - gcc/clang errors                     │  │
│  │                                            │  │
│  │  3.2 Para cada erro:                        │  │
│  │      - Arquivo e linha                      │  │
│  │      - Tipo de erro                         │  │
│  │      - Mensagem                             │  │
│  │      - Contexto (código fonte)              │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Passo 4: Correção Automática (se habilitada)    │
│  ┌────────────────────────────────────────────┐  │
│  │  4.1 Compilar lista de erros                │  │
│  │  4.2 Criar prompt de correção:              │  │
│  │      - Erros                                │  │
│  │      - Código fonte dos arquivos afetados   │  │
│  │      - Instruções de correção               │  │
│  │  4.3 Enviar ao LLM                         │  │
│  │  4.4 Aplicar patches de correção            │  │
│  │  4.5 Re-compilar                           │  │
│  │  4.6 Repetir até:                          │  │
│  │      - Sucesso ou                           │  │
│  │      - Máximo de tentativas (3-5)          │  │
│  │                                            │  │
│  │  4.7 Se falhar após max retries:           │  │
│  │      - Reportar ao usuário                 │  │
│  │      - Sugerir correção manual             │  │
│  └────────────────────────────────────────────┘  │
│                                                  │
│  Output: BuildResult {                           │
│    success: bool,                                │
│    errors: Vec<BuildError>,                      │
│    fixes_attempted: usize,                       │
│    fixed: bool                                   │
│  }                                               │
└──────────────────────────────────────────────────┘
```

---

## 16. Estratégia para Economia de Tokens

### 16.1 Princípios

1. **Nunca enviar arquivo inteiro se trecho basta**
2. **Comprimir contexto repetitivo**
3. **Cache de respostas do LLM**
4. **Batch de operações similares**
5. **Prompt templates fixos e otimizados**

### 16.2 Técnicas Concretas

| Técnica | Economia | Implementação |
|---|---|---|
| Extração de trecho via AST | 60-80% | Tree-sitter extrai apenas definição + contexto |
| Compressão de histórico | 40-60% | Resumir mensagens antigas |
| Cache de embeddings | 90%+ | Reutilizar embeddings de arquivos não modificados |
| Prompt templates fixos | 20-30% | System prompts pré-compilados, sem instruções冗余 |
| Batch de arquivos | 30-50% | Agrupar arquivos pequenos em uma única requisição |
| Seleção inteligente | 50-70% | Enviar apenas arquivos realmente relevantes |
| Diff em vez de arquivo completo | 80-95% | Enviar apenas o diff, não o arquivo inteiro |

### 16.3 Exemplo Prático

**Aider (atual):**
```
Envia: arquivo.rs inteiro (500 linhas = ~4000 tokens)
       + arquivo2.rs inteiro (300 linhas = ~2400 tokens)
       + mensagem (50 tokens)
       = ~6450 tokens
```

**LlamaDev (proposto):**
```
Envia: trecho relevante de arquivo.rs (50 linhas = ~400 tokens)
       + trecho relevante de arquivo2.rs (30 linhas = ~240 tokens)
       + símbolos relacionados (20 tokens)
       + memória (100 tokens)
       + mensagem (50 tokens)
       = ~810 tokens

Economia: 87%
```

---

## 17. Estratégia para Seleção Automática de Arquivos

### 17.1 Pipeline de Seleção

```
Mensagem do Usuário
        │
        ▼
┌─────────────────────────────┐
│  Filtro 1: Menção Explícita │  "modifique src/main.rs"
│  Score: +10                 │  → src/main.rs selecionado
└─────────────┬───────────────┘
              │
              ▼
┌─────────────────────────────┐
│  Filtro 2: Referência       │  "a função calculate_total"
│  de Símbolo                 │  → busca por calculate_total
│  Score: +8                  │  → arquivo que define a função
└─────────────┬───────────────┘
              │
              ▼
┌─────────────────────────────┐
│  Filtro 3: Busca Semântica  │  "corrige o bug de login"
│  Score: +6                  │  → embeddings similares
│  (top 10 por score)         │  → arquivos de autenticação
└─────────────┬───────────────┘
              │
              ▼
┌─────────────────────────────┐
│  Filtro 4: Modificações     │  Arquivos alterados
│  Recentes                   │  na sessão atual
│  Score: +4                  │  → contexto do que já mudou
└─────────────┬───────────────┘
              │
              ▼
┌─────────────────────────────┐
│  Filtro 5: Dependências     │  Imports de arquivos
│  Score: +3                  │  selecionados
│                             │  → módulos importados
└─────────────┬───────────────┘
              │
              ▼
┌─────────────────────────────┐
│  Filtro 6: Mesmo            │  Arquivos no mesmo
│  Diretório                  │  diretório que os
│  Score: +1                  │  selecionados
└─────────────┬───────────────┘
              │
              ▼
    Ordenar por Score
    Selecionar top-N (por budget de tokens)
```

### 17.2 Limites Configuráveis

```toml
[context]
max_files = 10              # Máximo de arquivos no contexto
max_tokens_per_file = 4096  # Tokens por arquivo
max_total_tokens = 24000    # Budget total para arquivos
min_relevance_score = 3     # Score mínimo para incluir
include_recent = 5          # Sempre incluir últimos N arquivos modificados
```

---

## 18. Estratégia para Cache

### 18.1 Níveis de Cache

```
┌──────────────────────────────────────────────┐
│              Cache Levels                     │
│                                              │
│  Level 1: Memória (in-process)               │
│  ┌──────────────────────────────────────┐    │
│  │  - Embeddings de arquivos            │    │
│  │  - ASTs parseados                    │    │
│  │  - Índice de símbolos                │    │
│  │  - TTL: sessão                       │    │
│  │  - Invalidação: file watcher          │    │
│  └──────────────────────────────────────┘    │
│                                              │
│  Level 2: Disco (SQLite)                     │
│  ┌──────────────────────────────────────┐    │
│  │  - Índice do projeto                 │    │
│  │  - Embeddings vetoriais              │    │
│  │  - Histórico de sessões              │    │
│  │  - Memória do projeto                │    │
│  │  - TTL: indefinido                   │    │
│  │  Invalidação: manual + automática    │    │
│  └──────────────────────────────────────┘    │
│                                              │
│  Level 3: LLM Response Cache                 │
│  ┌──────────────────────────────────────┐    │
│  │  - Respostas do LLM para prompts     │    │
│  │    idênticos                         │    │
│  │  - TTL: 24 horas                     │    │
│  │  - Key: hash(prompt + model)         │    │
│  │  - Útil para retries                 │    │
│  └──────────────────────────────────────┘    │
│                                              │
│  Level 4: Build Cache                        │
│  ┌──────────────────────────────────────┐    │
│  │  - Resultados de compilação          │    │
│  │  - Erros já analisados               │    │
│  │  - Correções já aplicadas            │    │
│  │  TTL: sessão                         │    │
│  └──────────────────────────────────────┘    │
└──────────────────────────────────────────────┘
```

### 18.2 Invalidação de Cache

| Evento | Cache afetado | Ação |
|---|---|---|
| Arquivo modificado | Level 1 (AST, embeddings) | Re-parse, re-embed |
| Arquivo deletado | Level 1, 2 | Remover entradas |
| Sessão encerrada | Level 1 | Limpar tudo |
| Novo projeto aberto | Level 1 | Limpar e reconstruir |
| Config mudou | Level 1, 2 | Reconstruir |

---

## 19. Estratégia para Grandes Projetos

### 19.1 Desafios

- 10.000+ arquivos
- RAM alta para índice completo
- Índice vetorial grande
- Busca lenta

### 19.2 Soluções

| Solução | Implementação |
|---|---|
| Índice incremental | Indexar apenas arquivos modificados desde último index |
| Lazy loading | Carregar ASTs e embeddings sob demanda |
| Paginação de contexto | Nunca carregar mais que N arquivos por vez |
| Compressão de embeddings | Usar quantização (8-bit) para embeddings |
| Sharding do índice | Dividir índice por diretório/linguagem |
| Background indexing | Indexar em thread separada, não bloquear UI |
| Hierarchical search | Buscar no diretório primeiro, depois refinar |
| Bloom filters | Para rejeição rápida de arquivos não relevantes |
| LRU cache agressivo | Limitar memória com eviction policy |

### 19.3 Limites Configuráveis

```toml
[project]
max_index_size = 50000      # Máximo de arquivos indexados
background_indexing = true  # Indexar em background
embedding_batch_size = 64   # Batch para geração de embeddings
max_ram_mb = 512            # Limite de RAM para o índice
```

---

## 20. Estratégia para Projetos Pequenos

### 20.1 Características

- <50 arquivos
- Startup deve ser instantâneo
- Pouca memória necessária
- Busca semântica pode ser opcional

### 20.2 Otimizações

| Otimização | Efeito |
|---|---|
| Indexar tudo na memória | Sem overhead de disco |
| Sem background threading | Simplificar execução |
| Busca por keyword primeiro | Sem embeddings se projeto for pequeno |
| Cache agressivo | Reusar tudo |
| Auto-detect tamanho | Adaptar estratégia automaticamente |

### 20.3 Auto-Detect

```rust
if project.file_count < 50 {
    // Modo lite: tudo em memória, sem background
    Strategy::InMemory
} else if project.file_count < 5000 {
    // Modo normal: SQLite + cache
    Strategy::Normal
} else {
    // Modo grande: incremental + background + sharding
    Strategy::Large
}
```

---

## 21. Pipeline Completo de Execução

```
┌─────────────────────────────────────────────────────────────┐
│                    PIPELINE COMPLETO                         │
│                                                             │
│  Usuário envia mensagem                                     │
│         │                                                   │
│         ▼                                                   │
│  ┌──────────────────┐                                       │
│  │ 1. UI receives   │  Input validation                    │
│  │    message       │  Command detection                   │
│  └────────┬─────────┘                                       │
│           │ gRPC                                            │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 2. Agent Engine  │  Route to workflow                   │
│  │    dispatches    │  Initialize state                    │
│  └────────┬─────────┘                                       │
│           │                                                 │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 3. Context Engine│  Select relevant files               │
│  │    builds context│  Score relevance                     │
│  └────────┬─────────┘  Build token budget                  │
│           │                                                 │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 4. Prompt Builder│  Assemble system prompt              │
│  │    creates prompt│  Add context files                   │
│  └────────┬─────────┘  Add user message                    │
│           │  Optimize for tokens                            │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 5. Llama Connector│  Send to llama.cpp                  │
│  │    sends request │  Process streaming response          │
│  └────────┬─────────┘  Parse response                      │
│           │                                                 │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 6. Patch Engine  │  Parse patches from response         │
│  │    processes     │  Validate patches                    │
│  └────────┬─────────┘  Apply patches                       │
│           │  Verify syntax (Tree-sitter)                    │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 7. Build Engine  │  Detect build system                 │
│  │    compiles      │  Execute build                       │
│  └────────┬─────────┘  Parse errors                        │
│           │                                                 │
│     ┌─────┴─────┐                                          │
│     ▼           ▼                                          │
│  Build OK   Build Failed                                    │
│     │           │                                           │
│     │           ▼                                           │
│     │  ┌──────────────────┐                                │
│     │  │ 8. Fix Workflow  │  Generate fix prompt           │
│     │  │    (max 3-5x)    │  Send to LLM                  │
│     │  │                  │  Apply fix patches             │
│     │  └────────┬─────────┘  Rebuild                       │
│     │           │                                           │
│     │     Loop until OK or max retries                     │
│     │           │                                           │
│     ▼           ▼                                          │
│  ┌──────────────────┐                                       │
│  │ 9. Memory Engine │  Save session                        │
│  │    persists      │  Update project memory               │
│  └────────┬─────────┘  Consolidate learnings               │
│           │                                                 │
│           ▼                                                 │
│  ┌──────────────────┐                                       │
│  │ 10. UI displays  │  Show diff                           │
│  │     result       │  Show build status                   │
│  └──────────────────┘  Ready for next input                │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 22. Roadmap do MVP

### Fase 1: Fundação (Semanas 1-4)

| Entrega | Detalhes |
|---|---|
| Workspace setup | Cargo workspace, .NET solution, protos |
| llamadev-common | Tipos compartilhados, error handling, config |
| llamadev-connector | Conexão com llama.cpp, streaming básico |
| llamadev-patch | Parser de patches, aplicação básica |
| UI básica | Chat window, envio de mensagens, display de respostas |

**Resultado:** Chat funcional com aplicação de patches básica.

### Fase 2: Contexto (Semanas 5-8)

| Entrega | Detalhes |
|---|---|
| llamadev-indexer | Indexação de projeto, AST parsing |
| llamadev-context | Seleção de arquivos, scoring |
| llamadev-prompt | Montagem de prompt, otimização |
| Cache básico | SQLite + in-memory |

**Resultado:** Seleção automática de arquivos funcionando.

### Fase 3: Build (Semanas 9-10)

| Entrega | Detalhes |
|---|---|
| llamadev-build | Detecção de build, execução, parse de erros |
| llamadev-terminal | Execução de comandos |
| Fix workflow | Correção automática pós-erro |

**Resultado:** Pipeline completo chat→patch→build→fix.

### Fase 4: Git (Semana 11)

| Entrega | Detalhes |
|---|---|
| llamadev-git | Integração com libgit2 |
| Undo workflow | Revert de patches |
| Commit workflow | Commits automáticos |

**Resultado:** Versionamento integrado.

### Fase 5: Memória (Semana 12)

| Entrega | Detalhes |
|---|---|
| llamadev-memory | Sessões, memória do projeto |
| History workflow | Navegação de histórico |
| Session persistence | Salvar/restaurar sessões |

**Resultado:** MVP completo.

**Total MVP: ~12 semanas**

---

## 23. Roadmap da Versão 1.0

### Fase 6: Semântica (Semanas 13-16)

| Entrega | Detalhes |
|---|---|
| llamadev-search | Embeddings, busca semântica, hybrid search |
| Índice vetorial | Armazenamento e busca |
| Background indexing | Indexação incremental |

### Fase 7: Planejamento (Semanas 17-18)

| Entrega | Detalhes |
|---|---|
| Plan workflow | Decomposição de tarefas |
| Task breakdown | Árvore de subtarefas |
| Progress tracking | Acompanhamento de progresso |

### Fase 8: UI Avançada (Semanas 19-22)

| Entrega | Detalhes |
|---|---|
| Diff visual | Visualização de diffs |
| File explorer | Navegação do projeto |
| Config UI | Interface de configuração |
| Settings | Preferências do usuário |

### Fase 9: Polish (Semanas 23-24)

| Entrega | Detalhes |
|---|---|
| Testes E2E | Cobertura completa |
| Performance tuning | Otimização de gargalos |
| Error handling | Tratamento robusto |
| Documentation | Documentação completa |

**Total v1.0: ~24 semanas (6 meses)**

---

## 24. Roadmap Futuro

### v1.1 — Plugin System
- SDK para plugins
- Plugin marketplace
- Plugins de linguagem específicos
- Plugins de build específicos

### v1.2 — Multi-Model
- Fallback entre modelos
- Roteamento por tarefa (coding vs planning)
- Ensemble de respostas
- Benchmark automático

### v1.3 — Collaboration
- Shared sessions
- Code review assistido
- Pair programming via rede
- Integração com GitHub/GitLab

### v1.4 — Advanced Memory
- Grafos de conhecimento
- Relacionamento entre decisões
- Análise de padrões de código
- Sugestões proativas

### v2.0 — Cross-Platform
- Linux support
- macOS support
- UI em Tauri (ou equivalente)
- Sync entre dispositivos

---

## 25. Riscos Técnicos

| ID | Risco | Probabilidade | Impacto | Descrição |
|---|---|---|---|---|
| RT-001 | Tree-sitter bindings Rust incompletos | Alta | Alto | Nem todas as linguagens têm bindings maduros |
| RT-002 | llama.cpp API instável | Média | Alto | API do llama.cpp pode mudar entre versões |
| RT-003 | Embeddings locais de baixa qualidade | Média | Alto | Modelos locais podem gerar embeddings ruins |
| RT-004 | WPF limitações cross-platform | Baixa | Médio | WPF é Windows-only |
| RT-005 | Performance de parsing em projetos grandes | Alta | Médio | 10K+ arquivos podem causar lentidão |
| RT-006 | conflitos de patches | Média | Médio | Patches podem conflitar com mudanças externas |
| RT-007 | libgit2 bindings Rust | Média | Médio | Bindings podem estar incompletos |
| RT-008 | gRPC overhead para IPC local | Baixa | Baixo | Pode ser overkill para comunicação local |
| RT-009 | RAM insuficiente para embeddings grandes | Média | Médio | Projetos grandes podem exigir muita RAM |
| RT-010 | Build engines heterogêneos | Alta | Médio | Cada linguagem tem seu sistema de build |

---

## 26. Estratégias de Mitigação

| Risco | Mitigação |
|---|---|
| RT-001 (Tree-sitter) | Começar com linguagens bem suportadas (Rust, JS, Python, C). Usar tree-sitter CLI como fallback. |
| RT-002 (llama.cpp API) | Abstrair toda comunicação atrás de trait `LlamaConnector`. Testes de contrato. Versionamento de API. |
| RT-003 (Embeddings) | Usar modelo de embedding dedicado (não o modelo de código). Fallback para BM25 puro. Hybrid search. |
| RT-004 (WPF) | UI Core em C# puro. Fácil de trocar por Avalonia/MAUI depois. |
| RT-005 (Performance) | Background indexing, lazy loading, cache agressivo, limites configuráveis. |
| RT-006 (Conflitos) | Snapshot antes de cada patch. Validação via Tree-sitter. Merge tools. |
| RT-007 (libgit2) | Usar git CLI como fallback. Não depender de features avançadas. |
| RT-008 (gRPC) | Usar Named Pipes ou IPC direto como alternativa. Benchmark antes de decidir. |
| RT-009 (RAM) | Embeddings em disco com mmap. Quantização. Eviction policy. |
| RT-010 (Build) | Arquitetura plugin para builds. Cada linguagem = um plugin. |

---

## 27. Revisão Final

### 27.1 Gargalos Identificados

1. **Gargalo de IO**: Tree-sitter parsing + file reading em projetos grandes
   - Mitigação: Background threading, cache, lazy loading

2. **Gargalo de CPU**: Geração de embeddings para indexação
   - Mitigação: Batch processing, modelo de embedding leve, cache

3. **Gargalo de Memória**: Índice vetorial para projetos grandes
   - Mitigação: mmap, quantização, sharding, eviction

4. **Gargalo de Rede**: Comunicação com llama.cpp (latência)
   - Mitigação: Streaming, pipelining, retry com backoff

### 27.2 Acoplamentos Desnecessários (Revisados)

✅ **Nenhum acoplamento perigoso detectado.** 

- Cada módulo depende apenas de traits de outros módulos
- Event Bus desacopla comunicação assíncrona
- Infrastructure é dependência de todos, mas é camada estável
- UI depende apenas de gRPC/IPC, não de módulos internos

### 27.3 Riscos de Desempenho (Revisados)

1. **Startup**: Tree-sitter + index load pode ser lento
   - Solução: Background init, mostrar UI primeiro, carregar em background

2. **Streaming**: Resposta do LLM precisa ser processada em tempo real
   - Solução: Pipeline assíncrono, processar enquanto recebe

3. **Patch Application**: Muitos arquivos = muitas escritas
   - Solução: Batch write, verificação apenas após todos aplicados

4. **Build Execution**: Build pode ser lento
   - Solução: Timeout configurável, cancelamento, output incremental

### 27.4 Problemas de Escalabilidade (Revisados)

1. **Projetos muito grandes (50K+ arquivos)**
   - Solução: Modo "huge project" com indexação por diretório, busca hierárquica

2. **Muitas sessões simultâneas**
   - Solução: Connection pooling, shared cache, WAL mode no SQLite

3. **Histórico acumulado**
   - Solução: Compactação periódica, resumos, TTL em dados antigos

### 27.5 Verificação de Consistência

| Verificação | Status |
|---|---|
| Todos os módulos têm dependências via traits | ✅ |
| Event Bus cobre todas as comunicações assíncronas | ✅ |
| Nenhum módulo conhece implementação de outro | ✅ |
| UI totalmente desacoplada do backend | ✅ |
| Cache invalidation está definida para todos os níveis | ✅ |
| Limites configuráveis para todos os parâmetros | ✅ |
| Estratégia de fallback para todas as dependências externas | ✅ |
| Pipeline completo de extremo a extremo definido | ✅ |

---

## Conclusão

A arquitetura do LlamaDev está pronta para implementação. O MVP pode ser entregue em ~12 semanas, com a versão 1.0 completa em ~6 meses.

Os pontos-chave diferenciadores são:

1. **Agent Engine como produto**: Toda inteligência está no engine, não no LLM
2. **Economia de tokens**: Seleção inteligente de arquivos + compressão de contexto
3. **Modularidade real**: Cada módulo é independente e substituível
4. **Modelo local como cidadão de primeira classe**: Zero adaptação necessária
5. **Build automático com correção**: Pipeline completo de desenvolvimento

A implementação deve seguir a ordem do MVP: Fundação → Contexto → Build → Git → Memória.
