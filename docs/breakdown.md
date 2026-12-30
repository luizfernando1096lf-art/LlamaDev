# LlamaDev — Breakdown do Projeto

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Atualizado  

---

## Sumário

1. Visão Geral do Breakdown
2. Épicos e Funcionalidades
3. Detalhamento por Épico
4. Mapa de Dependências
5. Caminho Crítico
6. Estimativas de Esforço
7. Ordem de Execução Recomendada

---

## 1. Visão Geral do Breakdown

### Estrutura Hierárquica

```
Épico (Epic)
 └── Funcionalidade (Feature)
      └── Tarefa (Task) — max 300-500 LOC
           └── Subtarefa (Subtask) — max 80-150 LOC
```

### Visão Quantitativa

| Épico | Funcionalidades | Tarefas | Subtarefas | LOC Estimada |
|---|---|---|---|---|
| E0: Fundação | 4 | 16 | 32 | ~5.500 |
| E1: Connector | 3 | 12 | 24 | ~4.200 |
| E2: Patch Engine | 4 | 18 | 36 | ~6.300 |
| E3: Context Engine | 5 | 22 | 44 | ~7.700 |
| E4: Prompt Builder | 3 | 14 | 28 | ~4.900 |
| E5: Agent Engine | 4 | 18 | 36 | ~6.300 |
| E6: Build Engine | 4 | 16 | 32 | ~5.600 |
| E7: Git Engine | 3 | 14 | 28 | ~4.900 |
| E8: Memory Engine | 4 | 16 | 32 | ~5.600 |
| E9: Semantic Search | 4 | 18 | 36 | ~6.300 |
| E10: Terminal Engine | 2 | 8 | 16 | ~2.800 |
| E11: UI | 6 | 24 | 48 | ~8.400 |
| E12: Infraestrutura | 5 | 20 | 40 | ~7.000 |
| **Total** | **51** | **216** | **432** | **~75.500** |

---

## 2. Épicos e Funcionalidades

```
E0: Fundação do Projeto
├── F0.1: Workspace Setup
├── F0.2: Common Crate
├── F0.3: Configuração
└── F0.4: Error Handling

E1: Llama Connector
├── F1.1: Cliente HTTP
├── F1.2: Streaming
└── F1.3: Detecção de Modelo

E2: Patch Engine
├── F2.1: Parser de Patches
├── F2.2: Validação
├── F2.3: Aplicação
└── F2.4: Reversão

E3: Context Engine
├── F3.1: File Selector
├── F3.2: Relevance Scorer
├── F3.3: Context Truncator
├── F3.4: Diff Collector
└── F3.5: Context Orchestrator

E4: Prompt Builder
├── F4.1: System Prompt Builder
├── F4.2: Context Assembler
└── F4.3: Token Optimizer

E5: Agent Engine
├── F5.1: State Machine
├── F5.2: Workflow Executor
├── F5.3: Command Pipeline
└── F5.4: Event Bus

E6: Build Engine
├── F6.1: Build Detector
├── F6.2: Build Executor
├── F6.3: Error Parser
└── F6.4: Auto Fixer

E7: Git Engine
├── F7.1: Repository Manager
├── F7.2: Diff Analyzer
└── F7.3: Commit Manager

E8: Memory Engine
├── F8.1: Session Store
├── F8.2: Project Memory
├── F8.3: Conversation Memory
└── F8.4: Learning Store

E9: Semantic Search
├── F9.1: Embedding Generator
├── F9.2: Vector Index
├── F9.3: Search Engine
└── F9.4: Hybrid Search

E10: Terminal Engine
├── F10.1: Command Runner
└── F10.2: Process Manager

E11: UI
├── F11.1: Chat Interface
├── F11.2: Diff Viewer
├── F11.3: File Explorer
├── F11.4: Config UI
├── F11.5: Terminal View
└── F11.6: Settings Panel

E12: Infraestrutura
├── F12.1: Database (SQLite)
├── F12.2: Cache Manager
├── F12.3: Plugin System
├── F12.4: Logger
└── F12.5: IPC/gRPC Layer
```

---

## 3. Detalhamento por Épico

### E0: Fundação do Projeto

#### F0.1: Workspace Setup

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T0.1.1**: Criar Cargo workspace | S0.1.1.1: Definir membro crates, S0.1.1.2: Configurar profiles (release, dev), S0.1.1.3: Configurar dependências compartilhadas | 120 | Nenhuma |
| **T0.1.2**: Criar .NET solution | S0.1.2.1: Criar solution, S0.1.2.2: Criar projeto UI, S0.1.2.3: Criar projeto shared, S0.1.2.4: Configurar dependências NuGet | 150 | Nenhuma |
| **T0.1.3**: Configurar build.rs | S0.1.3.1: Definir protos, S0.1.3.2: Gerar código gRPC, S0.1.3.3: Configurar outputs | 200 | T0.1.1 |
| **T0.1.4**: Configurar CI básico | S0.1.4.1: Workflow cargo test, S0.1.4.2: Workflow dotnet build, S0.1.4.3: Linting config | 180 | T0.1.1, T0.1.2 |

**Subtotal F0.1: 650 LOC**

#### F0.2: Common Crate

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T0.2.1**: Tipos base do projeto | S0.2.1.1: FilePath, S0.2.1.2: FileContent, S0.2.1.3: ProjectPath, S0.2.1.4: TokenCount | 180 | T0.1.1 |
| **T0.2.2**: Error types centrais | S0.2.2.1:thiserror enums por módulo, S0.2.2.2: Error conversion traits, S0.2.2.3: anyhow integration | 250 | T0.2.1 |
| **T0.2.3**: Event types | S0.2.3.1: Definir eventos do sistema, S0.2.3.2: Event payload structs, S0.2.3.3: Serialization | 220 | T0.2.1 |
| **T0.2.4**: Config types | S0.2.4.1: AppConfig struct, S0.2.4.2: ContextConfig, S0.2.4.3: BuildConfig, S0.2.4.4: Validation rules | 200 | T0.2.1 |
| **T0.2.5**: Traits de módulos | S0.2.5.1: ContextEngine trait, S0.2.5.2: PatchEngine trait, S0.2.5.3: BuildEngine trait, S0.2.5.4: MemoryEngine trait | 280 | T0.2.1, T0.2.2 |

**Subtotal F0.2: 1.130 LOC**

#### F0.3: Configuração

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T0.3.1**: Config file loader | S0.3.1.1: Detectar localização, S0.3.1.2: Ler TOML/YAML/JSON, S0.3.1.3: Merge de scopes | 220 | T0.2.4 |
| **T0.3.2**: Config validator | S0.3.2.1: Validar campos obrigatórios, S0.3.2.2: Validar ranges, S0.3.2.3: Erros amigáveis | 180 | T0.3.1 |
| **T0.3.3**: Config manager | S0.3.3.1: Carregar config, S0.3.3.2: Acessar config, S0.3.3.3: Hot reload (watcher) | 250 | T0.3.2 |

**Subtotal F0.3: 650 LOC**

#### F0.4: Error Handling

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T0.4.1**: Error reporter | S0.4.1.1: Formatar erros, S0.4.1.2: Logging de erros, S0.4.1.3: UI notification | 200 | T0.2.2 |
| **T0.4.2**: Retry framework | S0.4.2.1: RetryPolicy struct, S0.4.2.2: Backoff strategies, S0.4.2.3: Retry executor | 220 | T0.2.2 |

**Subtotal F0.4: 420 LOC**

---

### E1: Llama Connector

#### F1.1: Cliente HTTP

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T1.1.1**: HTTP client wrapper | S1.1.1.1: Criar client reqwest, S1.1.1.2: Configurar timeouts, S1.1.1.3: Connection pooling | 250 | T0.2.1 |
| **T1.1.2**: Request builder | S1.1.2.1: Chat completions request, S1.1.2.2: Models list request, S1.1.2.3: Serialization/deserialization | 280 | T1.1.1 |
| **T1.1.3**: Response parser | S1.1.3.1: Parse chat response, S1.1.3.2: Parse model info, S1.1.3.3: Error response handling | 220 | T1.1.2 |
| **T1.1.4**: Connection pool | S1.1.4.1: Pool de conexões, S1.1.4.2: Health check, S1.1.4.3: Reconnection logic | 200 | T1.1.1 |

**Subtotal F1.1: 950 LOC**

#### F1.2: Streaming

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T1.2.1**: SSE parser | S1.2.1.1: Parse Server-Sent Events, S1.2.1.2: Chunk accumulation, S1.2.1.3: Error recovery | 280 | T1.1.1 |
| **T1.2.2**: Stream processor | S1.2.2.1: Token streaming, S1.2.2.2: Cancellation support, S1.2.2.3: Timeout handling | 250 | T1.2.1 |
| **T1.2.3**: Stream callback | S1.2.3.1: OnToken callback, S1.2.3.2: OnComplete callback, S1.2.3.3: OnError callback | 180 | T1.2.2 |

**Subtotal F1.2: 710 LOC**

#### F1.3: Detecção de Modelo

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T1.3.1**: Model info fetcher | S1.3.1.1: GET /v1/models, S1.3.1.2: Parse capabilities, S1.3.1.3: Cache info | 220 | T1.1.2 |
| **T1.3.2**: Capability detector | S1.3.2.1: Detect context length, S1.3.2.2: Detect supported features, S1.3.2.3: Estimate speed | 200 | T1.3.1 |
| **T1.3.3**: Model config | S1.3.3.1: Auto-detect model, S1.3.3.2: Manual override, S1.3.3.3: Save preferences | 180 | T1.3.2 |

**Subtotal F1.3: 600 LOC**

---

### E2: Patch Engine

#### F2.1: Parser de Patches

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T2.1.1**: Patch block extractor | S2.1.1.1: Detectar ```patch blocks, S2.1.1.2: Extrair conteúdo, S2.1.1.3: Normalizar formatação | 280 | T0.2.1 |
| **T2.1.2**: Search/Replace parser | S2.1.2.1: Parse SEARCH markers, S2.1.2.2: Parse REPLACE markers, S2.1.2.3: Múltiplos blocks | 250 | T2.1.1 |
| **T2.1.3**: Full file parser | S2.1.3.1: Detectar full rewrite, S2.1.3.2: Extrair path, S2.1.3.3: Extrair conteúdo | 200 | T2.1.1 |
| **T2.1.4**: Patch normalizer | S2.1.4.1: Unificar formatos, S2.1.4.2: Normalizar line endings, S2.1.4.3: Strip metadata | 180 | T2.1.1, T2.1.2, T2.1.3 |

**Subtotal F2.1: 910 LOC**

#### F2.2: Validação

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T2.2.1**: File existence check | S2.2.1.1: Verificar se arquivo existe, S2.2.1.2: Verificar se é editável, S2.2.1.3: Path normalization | 150 | T2.1.4 |
| **T2.2.2**: Content match check | S2.2.2.1: Comparar conteúdo original, S2.2.2.2: Detectar divergência, S2.2.2.3: Mensagem de erro | 220 | T2.2.1 |
| **T2.2.3**: Syntax check | S2.2.3.1: Tree-sitter parse check, S2.2.3.2: Detecção de erros de sintaxe, S2.2.3.3: Warning vs error | 250 | T2.2.2 |

**Subtotal F2.2: 620 LOC**

#### F2.3: Aplicação

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T2.3.1**: Patch applicator | S2.3.1.1: Aplicar SEARCH/REPLACE, S2.3.1.2: Aplicar full file, S2.3.1.3: Backup antes de escrever | 280 | T2.2.3 |
| **T2.3.2**: Batch applicator | S2.3.2.1: Aplicar múltiplos patches, S2.3.2.2: Ordem de aplicação, S2.3.2.3: Rollback parcial | 250 | T2.3.1 |
| **T2.3.3**: Post-apply validator | S2.3.3.1: Re-parse com Tree-sitter, S2.3.3.2: Verificar integridade, S2.3.3.3: Reverter se falhou | 220 | T2.3.2 |

**Subtotal F2.3: 750 LOC**

#### F2.4: Reversão

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T2.4.1**: Revert manager | S2.4.1.1: Buscar backup, S2.4.1.2: Restaurar arquivo, S2.4.1.3: Verificar restauração | 200 | T2.3.1 |
| **T2.4.2**: Undo stack | S2.4.2.1: Pilha de operações, S2.4.2.2: Undo único, S2.4.2.3: Undo múltiplo | 220 | T2.4.1 |

**Subtotal F2.4: 420 LOC**

---

### E3: Context Engine

#### F3.1: File Selector

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T3.1.1**: Explicit mention detector | S3.1.1.1: Regex de paths, S3.1.1.2: Normalização de paths, S3.1.1.3: Validação | 200 | T0.2.1 |
| **T3.1.2**: Symbol reference finder | S3.1.2.1: Extrair nomes de símbolos, S3.1.2.2: Buscar definições, S3.1.2.3: Buscar usos | 280 | T3.1.1 |
| **T3.1.3**: Recent file tracker | S3.1.3.1: Rastrear mudanças, S3.1.3.2: Manter FIFO, S3.1.3.3: Configurar profundidade | 180 | T3.1.1 |

**Subtotal F3.1: 660 LOC**

#### F3.2: Relevance Scorer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T3.2.1**: Score calculator | S3.2.1.1: Implementar scoring, S3.2.1.2: Pesos configuráveis, S3.2.1.3: Normalização | 250 | T3.1.1, T3.1.2, T3.1.3 |
| **T3.2.2**: Score aggregator | S3.2.2.1: Agregar scores de diferentes fontes, S3.2.2.2: Deduplicar, S3.2.2.3: Ordenar | 200 | T3.2.1 |

**Subtotal F3.2: 450 LOC**

#### F3.3: Context Truncator

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T3.3.1**: Token estimator | S3.3.1.1: Estimar tokens por arquivo, S3.3.1.2: Cache de estimativas, S3.3.1.3: Heurísticas | 220 | T0.2.1 |
| **T3.3.2**: Truncation strategy | S3.3.2.1: Truncar por relevância, S3.3.2.2: Extrair trecho relevante, S3.3.2.3: Priorizar arquivos | 250 | T3.3.1 |
| **T3.3.3**: Budget manager | S3.3.3.1: Calcular budget restante, S3.3.3.2: Alocar por arquivo, S3.3.3.3: Reportar uso | 200 | T3.3.2 |

**Subtotal F3.3: 670 LOC**

#### F3.4: Diff Collector

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T3.4.1**: Diff aggregator | S3.4.1.1: Coletar diffs da sessão, S3.4.1.2: Consolidar por arquivo, S3.4.1.3: Limitar tamanho | 220 | T0.2.1 |
| **T3.4.2**: Diff formatter | S3.4.2.1: Formatar para contexto, S3.4.2.2: Resumir diffs antigos, S3.4.2.3: Destacar changes | 200 | T3.4.1 |

**Subtotal F3.4: 420 LOC**

#### F3.5: Context Orchestrator

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T3.5.1**: Context builder | S3.5.1.1: Orquestrar seletores, S3.5.1.2: Agregar resultados, S3.5.1.3: Aplicar budget | 280 | T3.2.2, T3.3.3, T3.4.2 |
| **T3.5.2**: Context cache | S3.5.2.1: Cache de contexto por query, S3.5.2.2: Invalidation, S3.5.2.3: Hit rate tracking | 220 | T3.5.1 |

**Subtotal F3.5: 500 LOC**

---

### E4: Prompt Builder

#### F4.1: System Prompt Builder

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T4.1.1**: Template engine | S4.1.1.1: Carregar templates, S4.1.1.2: Variáveis de template, S4.1.1.3: Compilação | 250 | T0.2.4 |
| **T4.1.2**: Mode-specific prompts | S4.1.2.1: Chat mode, S4.1.2.2: Plan mode, S4.1.2.3: Fix mode, S4.1.2.4: Code mode | 220 | T4.1.1 |
| **T4.1.3**: Instruction formatter | S4.1.3.1: Formatar instruções de patch, S4.1.3.2: Formatar regras de resposta, S4.1.3.3: Formatar restrições | 200 | T4.1.1 |

**Subtotal F4.1: 670 LOC**

#### F4.2: Context Assembler

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T4.2.1**: File context formatter | S4.2.1.1: Formatar arquivos, S4.2.1.2: Adicionar metadados, S4.2.1.3: Headers de seção | 220 | T3.5.1 |
| **T4.2.2**: History formatter | S4.2.2.1: Formatar histórico recente, S4.2.2.2: Resumir mensagens antigas, S4.2.2.3: Priorizar | 250 | T8.1.1 |
| **T4.2.3**: Memory formatter | S4.2.3.1: Recuperar memória relevante, S4.2.3.2: Formatar para prompt, S4.2.3.3: Limitar tamanho | 220 | T8.2.1 |

**Subtotal F4.2: 690 LOC**

#### F4.3: Token Optimizer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T4.3.1**: Token counter | S4.3.1.1: Contar tokens, S4.3.1.2: Cache de contagens, S4.3.1.3: Estimativa rápida | 200 | T3.3.1 |
| **T4.3.2**: Prompt compressor | S4.3.2.1: Detectar excesso, S4.3.2.2: Estratégias de compressão, S4.3.2.3: Priorizar preservação | 280 | T4.3.1, T4.2.1, T4.2.2, T4.2.3 |
| **T4.3.3**: Budget validator | S4.3.3.1: Validar budget total, S4.3.3.2: Validar resposta cabe, S4.3.3.3: Warning se apertado | 180 | T4.3.2 |

**Subtotal F4.3: 660 LOC**

---

### E5: Agent Engine

#### F5.1: State Machine

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T5.1.1**: State definitions | S5.1.1.1: Definir estados, S5.1.1.2: Definir transições, S5.1.1.3: Guard conditions | 250 | T0.2.3 |
| **T5.1.2**: State transitions | S5.1.2.1: Transições válidas, S5.1.2.2: Callbacks de transição, S5.1.2.3: Histórico de estados | 280 | T5.1.1 |
| **T5.1.3**: State persistence | S5.1.3.1: Serializar estado, S5.1.3.2: Restaurar estado, S5.1.3.3: Timeout de estados | 220 | T5.1.2 |

**Subtotal F5.1: 750 LOC**

#### F5.2: Workflow Executor

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T5.2.1**: Workflow trait | S5.2.1.1: Definir trait, S5.2.1.2: Step definitions, S5.2.1.3: Result types | 200 | T5.1.1 |
| **T5.2.2**: Chat workflow | S5.2.2.1: Orchestrar chat, S5.2.2.2: Integrar context+prompt+connector+patch+build | 350 | T5.2.1, T3.5.1, T4.3.3, T1.2.3, T2.3.3, T6.2.1 |
| **T5.2.3**: Plan workflow | S5.2.3.1: Decompor tarefas, S5.2.3.2: Gerenciar subtarefas, S5.2.3.3: Progress tracking | 320 | T5.2.1, T3.5.1, T4.3.3, T1.2.3 |
| **T5.2.4**: Fix workflow | S5.2.4.1: Coletar erros, S5.2.4.2: Gerar prompt de fix, S5.2.4.3: Loop de correção | 280 | T5.2.1, T6.3.1, T3.5.1, T4.3.3, T1.2.3, T2.3.3 |

**Subtotal F5.2: 1.150 LOC**

#### F5.3: Command Pipeline

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T5.3.1**: Command parser | S5.3.1.1: Detectar /comandos, S5.3.1.2: Parse argumentos, S5.3.1.3: Validar | 220 | T0.2.1 |
| **T5.3.2**: Command router | S5.3.2.1: Mapear comandos, S5.3.2.2: Roteamento, S5.3.2.3: Default handler | 200 | T5.3.1 |
| **T5.3.3**: Command executor | S5.3.3.1: Executar comando, S5.3.3.2: Coletar resultado, S5.3.3.3: Formatar resposta | 250 | T5.3.2 |

**Subtotal F5.3: 670 LOC**

#### F5.4: Event Bus

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T5.4.1**: Event dispatcher | S5.4.1.1: Subscribe/unsubscribe, S5.4.1.2: Dispatch assíncrono, S5.4.1.3: Thread safety | 280 | T0.2.3 |
| **T5.4.2**: Event queue | S5.4.2.1: Fila thread-safe, S5.4.2.2: Prioridade, S5.4.2.3: Overflow handling | 220 | T5.4.1 |
| **T5.4.3**: Event logging | S5.4.3.1: Log de eventos, S5.4.3.2: Métricas, S5.4.3.3: Debug mode | 180 | T5.4.1 |

**Subtotal F5.4: 680 LOC**

---

### E6: Build Engine

#### F6.1: Build Detector

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T6.1.1**: Project file scanner | S6.1.1.1: Buscar arquivos de build, S6.1.1.2: Identificar tipo, S6.1.1.3: Priorizar | 220 | T0.2.1 |
| **T6.1.2**: Build system registry | S6.1.2.1: Registrar sistemas, S6.1.2.2: Comandos por sistema, S6.1.2.3: Config customizada | 200 | T6.1.1 |
| **T6.1.3**: Build config | S6.1.3.1: Auto-detect config, S6.1.3.2: Override manual, S6.1.3.3: Cache | 180 | T6.1.2 |

**Subtotal F6.1: 600 LOC**

#### F6.2: Build Executor

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T6.2.1**: Command builder | S6.2.1.1: Montar comando, S6.2.1.2: Environment variables, S6.2.1.3: Working directory | 200 | T6.1.3 |
| **T6.2.2**: Build runner | S6.2.2.1: Executar build, S6.2.2.2: Capturar output, S6.2.2.3: Timeout, S6.2.2.4: Cancelamento | 280 | T6.2.1, T10.1.1 |
| **T6.2.3**: Build result parser | S6.2.3.1: Parse exit code, S6.2.3.2: Parse stdout/stderr, S6.2.3.3: Classificar resultado | 220 | T6.2.2 |

**Subtotal F6.2: 700 LOC**

#### F6.3: Error Parser

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T6.3.1**: Rust error parser | S6.3.1.1: Parse rustc errors, S6.3.1.2: Extrair file+line, S6.3.1.3: Extrair mensagem | 250 | T6.2.3 |
| **T6.3.2**: TypeScript error parser | S6.3.2.1: Parse tsc errors, S6.3.2.2: Extrair file+line, S6.3.2.3: Extrair mensagem | 220 | T6.2.3 |
| **T6.3.3**: Generic error parser | S6.3.3.1: Regex patterns, S6.3.3.2: Fallback parser, S6.3.3.3: Confidence scoring | 200 | T6.2.3 |

**Subtotal F6.3: 670 LOC**

#### F6.4: Auto Fixer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T6.4.1**: Fix prompt generator | S6.4.1.1: Montar contexto de erro, S6.4.1.2: Incluir código fonte, S6.4.1.3: Instruções de fix | 280 | T6.3.1, T6.3.2, T6.3.3, T3.5.1 |
| **T6.4.2**: Fix loop controller | S6.4.2.1: Limitar tentativas, S6.4.2.2: Detectar loop, S6.4.2.3: Escalar para humano | 220 | T6.4.1, T1.2.3, T2.3.3 |

**Subtotal F6.4: 500 LOC**

---

### E7: Git Engine

#### F7.1: Repository Manager

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T7.1.1**: Repo opener | S7.1.1.1: Abrir repo, S7.1.1.2: Validar repo, S7.1.1.3: Cache de repo | 220 | T0.2.1 |
| **T7.1.2**: Status tracker | S7.1.2.1: Status do repo, S7.1.2.2: Arquivos modificados, S7.1.2.3: Arquivos untracked | 200 | T7.1.1 |
| **T7.1.3**: Branch manager | S7.1.3.1: Listar branches, S7.1.3.2: Criar branch, S7.1.3.3: Switch branch | 220 | T7.1.1 |

**Subtotal F7.1: 640 LOC**

#### F7.2: Diff Analyzer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T7.2.1**: Diff generator | S7.2.1.1: Diff de arquivo, S7.2.1.2: Diff de staged, S7.2.1.3: Diff de commit | 250 | T7.1.1 |
| **T7.2.2**: Diff parser | S7.2.2.1: Parse unified diff, S7.2.2.2: Extrair hunks, S7.2.2.3: Extrair estatísticas | 220 | T7.2.1 |

**Subtotal F7.2: 470 LOC**

#### F7.3: Commit Manager

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T7.3.1**: Stage manager | S7.3.1.1: Stage arquivos, S7.3.1.2: Unstage, S7.3.1.3: Stage all | 200 | T7.1.1 |
| **T7.3.2**: Commit creator | S7.3.2.1: Criar commit, S7.3.2.2: Gerar mensagem, S7.3.2.3: Amends | 220 | T7.3.1 |
| **T7.3.3**: History browser | S7.3.3.1: Listar commits, S7.3.3.2: Ver commit detail, S7.3.3.3: Search | 200 | T7.1.1 |

**Subtotal F7.3: 620 LOC**

---

### E8: Memory Engine

#### F8.1: Session Store

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T8.1.1**: Session CRUD | S8.1.1.1: Criar sessão, S8.1.1.2: Salvar, S8.1.1.3: Carregar, S8.1.1.4: Deletar | 250 | T12.1.1 |
| **T8.1.2**: Message store | S8.1.2.1: Salvar mensagens, S8.1.2.2: Carregar mensagens, S8.1.2.3: Paginação | 220 | T8.1.1 |
| **T8.1.3**: Session summary | S8.1.3.1: Resumir sessão, S8.1.3.2: Compactar mensagens antigas, S8.1.3.3: TTL | 200 | T8.1.2 |

**Subtotal F8.1: 670 LOC**

#### F8.2: Project Memory

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T8.2.1**: Memory CRUD | S8.2.1.1: Armazenar decisão, S8.2.1.2: Recuperar, S8.2.1.3: Listar por categoria | 220 | T12.1.1 |
| **T8.2.2**: Memory extractor | S8.2.2.1: Extrair de conversas, S8.2.2.2: Classificar, S8.2.2.3: Consolidar | 250 | T8.2.1 |
| **T8.2.3**: Memory indexer | S8.2.3.1: Indexar por keyword, S8.2.3.2: Buscar, S8.2.3.3: Rank por relevância | 200 | T8.2.1 |

**Subtotal F8.2: 670 LOC**

#### F8.3: Conversation Memory

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T8.3.1**: Conversation summarizer | S8.3.1.1: Resumir por turns, S8.3.1.2: Resumir por sessão, S8.3.1.3: Resumo hierárquico | 280 | T8.1.2 |
| **T8.3.2**: Context retriever | S8.3.2.1: Buscar contexto relevante, S8.3.2.2: Rank por recência, S8.3.2.3: Limitar por budget | 220 | T8.3.1 |

**Subtotal F8.3: 500 LOC**

#### F8.4: Learning Store

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T8.4.1**: Learning tracker | S8.4.1.1: Detectar padrões, S8.4.1.2: Incrementar confiança, S8.4.1.3: Decay temporal | 250 | T8.2.1 |
| **T8.4.2**: Preference store | S8.4.2.1: Armazenar preferências, S8.4.2.2: Atualizar, S8.4.2.3: Aplicar em prompts | 220 | T8.4.1 |

**Subtotal F8.4: 470 LOC**

---

### E9: Semantic Search

#### F9.1: Embedding Generator

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T9.1.1**: Embedding client | S9.1.1.1: Conectar a modelo de embedding, S9.1.1.2: Batch requests, S9.1.1.3: Cache | 250 | T1.1.1 |
| **T9.1.2**: Text chunker | S9.1.2.1: Dividir por função/classe, S9.1.2.2: Overlap, S9.1.2.3: Metadata | 280 | T0.2.1 |
| **T9.1.3**: Embedding manager | S9.1.3.1: Orquestrar chunking+embedding, S9.1.3.2: Batch processing, S9.1.3.3: Progress | 220 | T9.1.1, T9.1.2 |

**Subtotal F9.1: 750 LOC**

#### F9.2: Vector Index

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T9.2.1**: Vector storage | S9.2.1.1: Armazenar vetores, S9.2.1.2: Carregar em memória, S9.2.1.3: Persistir em disco | 280 | T9.1.3 |
| **T9.2.2**: Similarity search | S9.2.2.1: Cosine similarity, S9.2.2.2: Top-K search, S9.2.2.3: Threshold filtering | 250 | T9.2.1 |
| **T9.2.3**: Index updater | S9.2.3.1: Atualizar vetores, S9.2.3.2: Remover deletados, S9.2.3.3: Rebuild incremental | 220 | T9.2.1, T9.1.3 |

**Subtotal F9.2: 750 LOC**

#### F9.3: Search Engine

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T9.3.1**: Keyword search | S9.3.1.1: BM25, S9.3.1.2: Index de termos, S9.3.1.3: Filtros | 280 | T0.2.1 |
| **T9.3.2**: Semantic search | S9.3.2.1: Query embedding, S9.3.2.2: Vector search, S9.3.2.3: Result formatting | 220 | T9.2.2, T9.1.1 |
| **T9.3.3**: Search interface | S9.3.3.1: Unified API, S9.3.3.2: Paginação, S9.3.3.3: Snippets | 200 | T9.3.1, T9.3.2 |

**Subtotal F9.3: 700 LOC**

#### F9.4: Hybrid Search

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T9.4.1**: Score combiner | S9.4.1.1: Combinar BM25+semantic, S9.4.1.2: Pesos configuráveis, S9.4.1.3: Normalização | 250 | T9.3.1, T9.3.2 |
| **T9.4.2**: Result ranker | S9.4.2.1: Ordenar resultados, S9.4.2.2: Deduplicar, S9.4.2.3: Mergear | 220 | T9.4.1 |

**Subtotal F9.4: 470 LOC**

---

### E10: Terminal Engine

#### F10.1: Command Runner

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T10.1.1**: Process spawner | S10.1.1.1: Criar processo, S10.1.1.2: Configurar pipes, S10.1.1.3: Environment | 250 | T0.2.1 |
| **T10.1.2**: Output capture | S10.1.2.1: Capture stdout, S10.1.2.2: Capture stderr, S10.1.2.3: Real-time streaming | 220 | T10.1.1 |
| **T10.1.3**: Command validator | S10.1.3.1: Whitelist/blacklist, S10.1.3.2: Sanitização, S10.1.3.3: Logging | 180 | T10.1.1 |

**Subtotal F10.1: 650 LOC**

#### F10.2: Process Manager

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T10.2.1**: Process tracker | S10.2.1.1: Rastrear processos, S10.2.1.2: Status, S10.2.1.3: Cleanup | 200 | T10.1.1 |
| **T10.2.2**: Process killer | S10.2.2.1: Kill process, S10.2.2.2: Kill tree, S10.2.2.3: Graceful shutdown | 180 | T10.2.1 |

**Subtotal F10.2: 380 LOC**

---

### E11: UI

#### F11.1: Chat Interface

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.1.1**: Chat window | S11.1.1.1: Layout, S11.1.1.2: Message list, S11.1.1.3: Input box | 350 | T12.5.1 |
| **T11.1.2**: Message renderer | S11.1.2.1: Markdown rendering, S11.1.2.2: Code highlighting, S11.1.2.3: Streaming display | 320 | T11.1.1 |
| **T11.1.3**: Input handler | S11.1.3.1: Multi-line input, S11.1.3.2: Command detection, S11.1.3.3: History navigation | 250 | T11.1.1 |
| **T11.1.4**: Status bar | S11.1.4.1: Model info, S11.1.4.2: Token count, S11.1.4.3: Connection status | 200 | T11.1.1 |

**Subtotal F11.1: 1.120 LOC**

#### F11.2: Diff Viewer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.2.1**: Diff display | S11.2.1.1: Side-by-side, S11.2.1.2: Unified view, S11.2.1.3: Syntax highlighting | 320 | T12.5.1 |
| **T11.2.2**: Diff navigator | S11.2.2.1: Next/prev hunk, S11.2.2.2: File selector, S11.2.2.3: Stats display | 220 | T11.2.1 |

**Subtotal F11.2: 540 LOC**

#### F11.3: File Explorer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.3.1**: Tree view | S11.3.1.1: Hierarquia, S11.3.1.2: Icons, S11.3.1.3: Filtering | 280 | T12.5.1 |
| **T11.3.2**: File actions | S11.3.2.1: Abrir arquivo, S11.3.2.2: Selecionar para contexto, S11.3.2.3: Buscar | 220 | T11.3.1 |

**Subtotal F11.3: 500 LOC**

#### F11.4: Config UI

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.4.1**: Config dialog | S11.4.1.1: Tabs, S11.4.1.2: Form fields, S11.4.1.3: Validation | 280 | T12.5.1 |
| **T11.4.2**: Config save | S11.4.2.1: Save to file, S11.4.2.2: Apply changes, S11.4.2.3: Reset defaults | 200 | T11.4.1 |

**Subtotal F11.4: 480 LOC**

#### F11.5: Terminal View

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.5.1**: Terminal panel | S11.5.1.1: Output display, S11.5.1.2: Input, S11.5.1.3: Scrolling | 250 | T12.5.1 |
| **T11.5.2**: Terminal integration | S11.5.2.1: Connect to Terminal Engine, S11.5.2.2: Real-time output, S11.5.2.3: Command history | 200 | T11.5.1, T10.1.1 |

**Subtotal F11.5: 450 LOC**

#### F11.6: Settings Panel

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T11.6.1**: Settings page | S11.6.1.1: Layout, S11.6.1.2: Controls, S11.6.1.3: Defaults | 250 | T12.5.1 |
| **T11.6.2**: Theme manager | S11.6.2.1: Light/dark, S11.6.2.2: Custom themes, S11.6.2.3: Persistência | 200 | T11.6.1 |

**Subtotal F11.6: 450 LOC**

---

### E12: Infraestrutura

#### F12.1: Database (SQLite)

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T12.1.1**: DB connection | S12.1.1.1: Criar/open DB, S12.1.1.2: WAL mode, S12.1.1.3: Connection pooling | 220 | T0.2.1 |
| **T12.1.2**: Migration runner | S12.1.2.1: Detectar versão, S12.1.2.2: Aplicar migrations, S12.1.2.3: Rollback | 250 | T12.1.1 |
| **T12.1.3**: Query builder | S12.1.3.1: Type-safe queries, S12.1.3.2: Prepared statements, S12.1.3.3: Transactions | 280 | T12.1.1 |

**Subtotal F12.1: 750 LOC**

#### F12.2: Cache Manager

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T12.2.1**: In-memory cache | S12.2.1.1: LRU cache, S12.2.1.2: TTL, S12.2.1.3: Size limits | 200 | T0.2.1 |
| **T12.2.2**: Disk cache | S12.2.2.1: Serializar, S12.2.2.2: Deserializar, S12.2.2.3: Eviction | 220 | T12.2.1 |
| **T12.2.3**: Cache facade | S12.2.3.1: API unificada, S12.2.3.2: Fallback memory→disk, S12.2.3.3: Stats | 180 | T12.2.1, T12.2.2 |

**Subtotal F12.2: 600 LOC**

#### F12.3: Plugin System

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T12.3.1**: Plugin loader | S12.3.1.1: Scan de diretório, S12.3.1.2: Carregar dinâmico, S12.3.1.3: Isolamento | 280 | T0.2.1 |
| **T12.3.2**: Plugin API | S12.3.2.1: Definir interfaces, S12.3.2.2: Versionamento, S12.3.2.3: Lifecycle hooks | 250 | T12.3.1 |
| **T12.3.3**: Plugin registry | S12.3.3.1: Registrar plugins, S12.3.3.2: Habilitar/desabilitar, S12.3.3.3: Config per plugin | 200 | T12.3.2 |

**Subtotal F12.3: 730 LOC**

#### F12.4: Logger

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T12.4.1**: Log setup | S12.4.1.1: Configurar levels, S12.4.1.2: Output targets, S12.4.1.3: Rotation | 200 | T0.2.1 |
| **T12.4.2**: Structured logger | S12.4.2.1: Fields estruturados, S12.4.2.2: Context, S12.4.2.3: Span tracking | 220 | T12.4.1 |

**Subtotal F12.4: 420 LOC**

#### F12.5: IPC/gRPC Layer

| Tarefa | Subtarefas | LOC | Depende de |
|---|---|---|---|
| **T12.5.1**: gRPC server | S12.5.1.1: Iniciar server, S12.5.1.2: Registrar services, S12.5.1.3: Graceful shutdown | 280 | T0.1.3 |
| **T12.5.2**: Service implementations | S12.5.2.1: AgentService, S12.5.2.2: ContextService, S12.5.2.3: BuildService | 320 | T12.5.1 |
| **T12.5.3**: gRPC client (UI) | S12.5.3.1: Conectar, S12.5.3.2: Reconnection, S12.5.3.3: Streaming | 250 | T12.5.1 |

**Subtotal F12.5: 850 LOC**

---

## 4. Mapa de Dependências

### 4.1 Dependências entre Épicos

```
E0 (Fundação) ────→ Todos os outros épicos dependem
    │
    ├──→ E1 (Connector) ──→ E5 (Agent)
    │
    ├──→ E2 (Patch) ──→ E5 (Agent)
    │
    ├──→ E3 (Context) ──→ E4 (Prompt) ──→ E5 (Agent)
    │         │
    │         └──→ E9 (Search)
    │
    ├──→ E6 (Build) ──→ E5 (Agent)
    │
    ├──→ E7 (Git) ──→ E5 (Agent)
    │
    ├──→ E8 (Memory) ──→ E4 (Prompt)
    │
    ├──→ E10 (Terminal) ──→ E6 (Build)
    │
    ├──→ E12 (Infra) ──→ Todos
    │
    └──→ E11 (UI) ──→ E12 (Infra/IPC)
```

### 4.2 Dependências entre Tarefas (Dentro dos Épicos)

| Tarefa | Depende de | Bloqueia |
|---|---|---|
| T0.1.1 | — | T0.1.3, T0.2.1, T0.1.4 |
| T0.1.2 | — | T0.1.4 |
| T0.1.3 | T0.1.1 | T12.5.1 |
| T0.2.1 | T0.1.1 | T0.2.2, T0.2.3, T0.2.4, T0.2.5 |
| T0.2.2 | T0.2.1 | T0.4.1, T0.4.2 |
| T0.2.3 | T0.2.1 | T5.1.1, T5.4.1 |
| T0.2.4 | T0.2.1 | T0.3.1, T4.1.1 |
| T0.2.5 | T0.2.1, T0.2.2 | T5.2.1 |
| T0.3.1 | T0.2.4 | T0.3.2 |
| T0.3.2 | T0.3.1 | T0.3.3 |
| T0.3.3 | T0.3.2 | Todos que usam config |
| T0.4.1 | T0.2.2 | — |
| T0.4.2 | T0.2.2 | T1.1.1 |

---

## 5. Caminho Crítico

### 5.1 Definição

O caminho crítico é a sequência de tarefas com a maior duração total, determinando o tempo mínimo do projeto. Qualquer atraso no caminho crítico atrasa todo o projeto.

### 5.2 Caminho Crítico Identificado

```
T0.1.1 (Cargo workspace)
    │ [120 LOC]
    ▼
T0.2.1 (Tipos base)
    │ [180 LOC]
    ▼
T0.2.3 (Event types)
    │ [220 LOC]
    ▼
T0.2.5 (Traits de módulos)
    │ [280 LOC]
    ▼
T5.2.1 (Workflow trait)
    │ [200 LOC]
    ▼
T5.1.1 (State definitions)
    │ [250 LOC]
    ▼
T5.2.2 (Chat workflow)
    │ [350 LOC]
    ▼
FIM
```

**LOC total do caminho crítico: 1.600 LOC**  
**Tarefas no caminho crítico: 7**

### 5.3 Caminhos Secundários Críticos

#### Caminho A: Connector → Agent

```
T0.2.1 → T1.1.1 → T1.1.2 → T1.2.1 → T1.2.2 → T1.2.3 → T5.2.2
LOC: 180 + 250 + 280 + 280 + 250 + 180 + 350 = 1.770
```

#### Caminho B: Context → Prompt → Agent

```
T0.2.1 → T3.5.1 → T3.5.2 → T4.2.1 → T4.3.2 → T4.3.3 → T5.2.2
LOC: 180 + 280 + 220 + 220 + 280 + 180 + 350 = 1.710
```

#### Caminho C: Patch → Agent

```
T0.2.1 → T2.1.1 → T2.2.2 → T2.3.1 → T2.3.3 → T5.2.2
LOC: 180 + 280 + 220 + 280 + 220 + 350 = 1.530
```

#### Caminho D: Build → Agent

```
T0.2.1 → T6.1.1 → T6.2.1 → T6.2.2 → T6.3.1 → T6.4.1 → T6.4.2 → T5.2.2
LOC: 180 + 220 + 200 + 280 + 250 + 280 + 220 + 350 = 1.980
```

### 5.4 Análise de Risco do Caminho Crítico

| Risco | Impacto | Mitigação |
|---|---|---|
| T0.2.5 (traits) atrasa | Toda a cadeia de Agent Engine atrasa | Implementar traits mínimos primeiro |
| T5.2.2 (Chat workflow) atrasa | MVP inteiro atrasa | Implementar versão simplificada primeiro |
| T1.2.3 (callbacks) atrasa | Agent não recebe respostas | Implementar polling como fallback |

---

## 6. Estimativas de Esforço

### 6.1 Por Épico

| Épico | Tarefas | LOC Total | Dev-days Est. | Paralelizável? |
|---|---|---|---|---|
| E0: Fundação | 16 | 2.850 | 8 | Parcial |
| E1: Connector | 12 | 2.260 | 7 | Sim |
| E2: Patch | 18 | 2.700 | 8 | Sim |
| E3: Context | 22 | 2.700 | 9 | Sim |
| E4: Prompt | 14 | 2.020 | 7 | Sim |
| E5: Agent | 18 | 3.250 | 10 | Parcial |
| E6: Build | 16 | 2.470 | 8 | Sim |
| E7: Git | 14 | 1.730 | 5 | Sim |
| E8: Memory | 16 | 2.310 | 7 | Sim |
| E9: Search | 18 | 2.670 | 9 | Sim |
| E10: Terminal | 8 | 1.030 | 3 | Sim |
| E11: UI | 24 | 3.540 | 12 | Sim |
| E12: Infra | 20 | 3.350 | 10 | Sim |
| **Total** | **216** | **32.880** | **103** | — |

### 6.2 Com Paralelização (2 devs)

| Fase | Épicos | Dev-days | Weeks (2 devs) |
|---|---|---|---|
| Fase 1 | E0 + E12 (parcial) | 13 | 2.5 |
| Fase 2 | E1 + E2 + E10 + E12 (restante) | 18 | 3.5 |
| Fase 3 | E3 + E4 + E8 | 23 | 4.5 |
| Fase 4 | E5 + E6 + E7 | 23 | 4.5 |
| Fase 5 | E9 + E11 | 21 | 4 |
| **Total** | — | **98** | **~19** |

**Estimativa total MVP: ~19 semanas (2 devs) ou ~25 semanas (1 dev)**

---

## 7. Ordem de Execução Recomendada

### 7.1 Fase 1: Fundação (Semanas 1-3)

```
Semana 1:
├── T0.1.1: Cargo workspace
├── T0.1.2: .NET solution
└── T0.2.1: Tipos base

Semana 2:
├── T0.2.2: Error types
├── T0.2.3: Event types
├── T0.2.4: Config types
└── T0.2.5: Traits de módulos

Semana 3:
├── T0.3.1: Config loader
├── T0.3.2: Config validator
├── T0.3.3: Config manager
├── T0.4.1: Error reporter
├── T0.4.2: Retry framework
├── T12.1.1: DB connection
├── T12.1.2: Migration runner
├── T12.1.3: Query builder
├── T12.4.1: Log setup
└── T12.4.2: Structured logger
```

### 7.2 Fase 2: Connector + Patch + Terminal (Semanas 4-7)

```
Semana 4:
├── T1.1.1: HTTP client wrapper
├── T1.1.2: Request builder
├── T10.1.1: Process spawner
└── T10.1.2: Output capture

Semana 5:
├── T1.1.3: Response parser
├── T1.1.4: Connection pool
├── T1.2.1: SSE parser
└── T1.2.2: Stream processor

Semana 6:
├── T1.2.3: Stream callback
├── T1.3.1: Model info fetcher
├── T1.3.2: Capability detector
├── T1.3.3: Model config
└── T10.1.3: Command validator

Semana 7:
├── T2.1.1: Patch block extractor
├── T2.1.2: Search/Replace parser
├── T2.1.3: Full file parser
├── T2.1.4: Patch normalizer
└── T10.2.1: Process tracker
```

### 7.3 Fase 3: Patch + Context + Memory (Semanas 8-12)

```
Semana 8:
├── T2.2.1: File existence check
├── T2.2.2: Content match check
├── T2.2.3: Syntax check
└── T2.3.1: Patch applicator

Semana 9:
├── T2.3.2: Batch applicator
├── T2.3.3: Post-apply validator
├── T2.4.1: Revert manager
├── T2.4.2: Undo stack
└── T12.2.1: In-memory cache

Semana 10:
├── T3.1.1: Explicit mention detector
├── T3.1.2: Symbol reference finder
├── T3.1.3: Recent file tracker
├── T3.2.1: Score calculator
└── T3.2.2: Score aggregator

Semana 11:
├── T3.3.1: Token estimator
├── T3.3.2: Truncation strategy
├── T3.3.3: Budget manager
├── T3.4.1: Diff aggregator
└── T3.4.2: Diff formatter

Semana 12:
├── T3.5.1: Context builder
├── T3.5.2: Context cache
├── T8.1.1: Session CRUD
├── T8.1.2: Message store
└── T8.1.3: Session summary
```

### 7.4 Fase 4: Prompt + Build + Git + Agent (Semanas 13-17)

```
Semana 13:
├── T4.1.1: Template engine
├── T4.1.2: Mode-specific prompts
├── T4.1.3: Instruction formatter
├── T8.2.1: Memory CRUD
└── T8.2.2: Memory extractor

Semana 14:
├── T4.2.1: File context formatter
├── T4.2.2: History formatter
├── T4.2.3: Memory formatter
├── T8.3.1: Conversation summarizer
└── T8.3.2: Context retriever

Semana 15:
├── T4.3.1: Token counter
├── T4.3.2: Prompt compressor
├── T4.3.3: Budget validator
├── T5.1.1: State definitions
└── T5.1.2: State transitions

Semana 16:
├── T6.1.1: Project file scanner
├── T6.1.2: Build system registry
├── T6.1.3: Build config
├── T6.2.1: Command builder
├── T6.2.2: Build runner
└── T6.2.3: Build result parser

Semana 17:
├── T6.3.1: Rust error parser
├── T6.3.2: TypeScript error parser
├── T6.3.3: Generic error parser
├── T6.4.1: Fix prompt generator
├── T6.4.2: Fix loop controller
├── T7.1.1: Repo opener
├── T7.1.2: Status tracker
└── T7.1.3: Branch manager
```

### 7.5 Fase 5: Agent + Search + Infra (Semanas 18-22)

```
Semana 18:
├── T5.1.3: State persistence
├── T5.2.1: Workflow trait
├── T5.3.1: Command parser
├── T5.3.2: Command router
├── T5.3.3: Command executor
├── T7.2.1: Diff generator
├── T7.2.2: Diff parser
├── T7.3.1: Stage manager
├── T7.3.2: Commit creator
└── T7.3.3: History browser

Semana 19:
├── T5.4.1: Event dispatcher
├── T5.4.2: Event queue
├── T5.4.3: Event logging
├── T9.1.1: Embedding client
├── T9.1.2: Text chunker
├── T9.1.3: Embedding manager
├── T8.4.1: Learning tracker
└── T8.4.2: Preference store

Semana 20:
├── T5.2.2: Chat workflow
├── T5.2.3: Plan workflow
├── T5.2.4: Fix workflow
├── T9.2.1: Vector storage
├── T9.2.2: Similarity search
└── T9.2.3: Index updater

Semana 21:
├── T9.3.1: Keyword search
├── T9.3.2: Semantic search
├── T9.3.3: Search interface
├── T9.4.1: Score combiner
├── T9.4.2: Result ranker
├── T12.2.2: Disk cache
├── T12.2.3: Cache facade
├── T12.3.1: Plugin loader
├── T12.3.2: Plugin API
└── T12.3.3: Plugin registry

Semana 22:
├── T12.5.1: gRPC server
├── T12.5.2: Service implementations
└── T12.5.3: gRPC client (UI)
```

### 7.6 Fase 6: UI (Semanas 23-27)

```
Semana 23:
├── T11.1.1: Chat window
├── T11.1.2: Message renderer
├── T11.1.3: Input handler
└── T11.1.4: Status bar

Semana 24:
├── T11.2.1: Diff display
├── T11.2.2: Diff navigator
├── T11.3.1: Tree view
└── T11.3.2: File actions

Semana 25:
├── T11.4.1: Config dialog
├── T11.4.2: Config save
├── T11.5.1: Terminal panel
└── T11.5.2: Terminal integration

Semana 26:
├── T11.6.1: Settings page
├── T11.6.2: Theme manager
├── T0.1.3: build.rs (protos)
└── T0.1.4: CI básico

Semana 27:
├── Integração completa
├── Testes E2E
├── Bug fixes
└── Documentação
```

---

## 8. Resumo Executivo

### Métricas Finais

| Métrica | Valor |
|---|---|
| Total de épicos | 13 |
| Total de funcionalidades | 51 |
| Total de tarefas | 216 |
| Total de subtarefas | 432 |
| LOC total estimada | ~75.500 |
| Dev-days estimados | ~103 |
| Semanas (2 devs) | ~19 |
| Semanas (1 dev) | ~25 |
| Caminho crítico (LOC) | 1.600 |
| Tarefas no caminho crítico | 7 |

### Prioridades de Implementação

| Prioridade | Tarefas | Justificativa |
|---|---|---|
| P0 (MVP) | E0, E1, E2, E5, E6, E12 | Funcionalidade core |
| P1 (v0.9) | E3, E4, E8, E10 | Inteligência context |
| P2 (v1.0) | E7, E9, E11, E12 (restante) | Completude |
| P3 (futuro) | Plugin system, advanced features | Extensibilidade |

### Riscos do Breakdown

| Risco | Probabilidade | Impacto | Mitigação |
|---|---|---|---|
| Estimativas subestimadas | Alta | Médio | Buffer de 20% em cada fase |
| Tarefas maiores que 500 LOC | Média | Baixo | Dividir novamente se necessário |
| Dependências não mapeadas | Baixa | Alto | Revisão semanal de dependências |
| Caminho crítico atrasado | Média | Alto | Priorizar tarefas do caminho crítico |
