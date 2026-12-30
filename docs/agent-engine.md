# LlamaDev — Agent Engine: Documento Técnico

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Atualizado — reflete estado real do código  
**Autor:** Principal AI Systems Engineer

---

## Sumário

1. Visão Geral do Agent Engine
2. Filosofia de Design
3. Dois Modos: Chat e Agent
4. Pipeline do Agent (8 etapas)
5. Módulos Implementados
6. Módulos Stub (não implementados)
7. Debug Pipeline
8. Persistência
9. Comunicação com llama.cpp
10. Conclusão

---

## 1. Visão Geral do Agent Engine

### 1.1 Definição

O Agent Engine é o núcleo中枢 do LlamaDev. Ele orquestra todas as operações de desenvolvimento assistido por IA, controlando o ciclo de vida completo de cada tarefa — desde a recepção de um objetivo do usuário até a entrega de código funcional, compilado e versionado.

### 1.2 Princípio Fundamental

O Agent Engine é um **sistema determinístico que orquestra um componente não-determinístico (o LLM)**. Todas as decisões operacionais — quando enviar requisições, quais arquivos incluir no contexto, como aplicar patches, quando re-tentar, quando cancelar — são tomadas pelo engine, nunca pelo LLM.

O LLM é tratado como um **serviço de geração de código** com interface padronizada (API OpenAI-compatível). O engine não confia cegamente nas respostas do LLM; ele valida, aplica e verifica cada resultado antes de avançar.

### 1.3 Comparação com o Aider

| Aspecto | Aider | LlamaDev Agent Engine |
|---|---|---|
| Controle de fluxo | LLM decide próximo passo | Engine decide, LLM executa |
| Contexto | Envia arquivos inteiros | Seleção inteligente via AST + semântica |
| Recuperação de erros | Manual (usuário retries) | Automática (Recovery Engine) |
| Validação | Pós-aplicação básica | Pipeline completo (lint, build, test, AST) |
| Planejamento | Implícito no prompt | Módulo dedicado com decomposição |
| Agendamento | Sequencial simples | DAG com paralelismo controlado |
| Plugin system | Não existe | API completa com lifecycle hooks |
| Modo headless | Não suportado | Suporte total via API |
| Escalabilidade | Degrada com projetos grandes | Estratégias adaptativas por tamanho |

---

## 2. Filosofia de Design

### 2.1 Princípios

1. **Determinismo Operacional**: Cada decisão do engine é previsível e auditável
2. **Zero Confiança no LLM**: Respostas sempre validadas antes de aplicar
3. **Fail-Safe**: Falha em qualquer módulo não derruba o sistema
4. **Idempotência**: Re-executar uma tarefa produz o mesmo resultado
5. **Observabilidade**: Cada ação gera evento rastreável
6. **Headless-First**: UI é cliente opcional, não dependência

### 2.2 Padrões Arquiteturais

| Padrão | Aplicação |
|---|---|
| Event-Driven | Comunicação entre módulos |
| State Machine | Ciclo de vida de tarefas |
| Pipeline | Validação e processamento |
| Strategy | Algoritmos intercambiáveis |
| Observer | Notificação assíncrona |
| Circuit Breaker | Falha controlada de serviços |
| Retry with Backoff | Recuperação de transientes |
| Saga | Transações distribuídas (patch→build→test) |

### 2.3 Contratos entre Módulos

Todo módulo se comunica exclusivamente via:

1. **Traits** (dependências síncronas injetadas)
2. **Event Bus** (comunicação assíncrona)
3. **Command/Query** (operações request-response)

Nenhum módulo conhece a implementação de outro. Apenas conhece:
- A trait que expõe
- Os eventos que emite e consome
- Os tipos de dados compartilhados

---

## 3. Arquitetura Completa

### 3.1 Diagrama de Componentes

```
┌─────────────────────────────────────────────────────────────────┐
│                        AGENT ENGINE                              │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │                     CONTROL PLANE                          │  │
│  │                                                            │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │  │
│  │  │ Planner  │→│ Scheduler │→│ Executor │→│ Validator │  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │  │
│  │       ↑                                       │           │  │
│  │       │         ┌──────────────┐              │           │  │
│  │       └─────────│ Recovery Eng │←─────────────┘           │  │
│  │                 └──────────────┘                           │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │                     DATA PLANE                             │  │
│  │                                                            │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │  │
│  │  │ Context  │  │  Prompt  │  │  Patch   │  │  Build   │  │  │
│  │  │ Engine   │  │ Builder  │  │  Engine  │  │  Engine  │  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │  │
│  │                                                            │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │  │
│  │  │   Git    │  │  Memory  │  │ Semantic │  │ Terminal │  │  │
│  │  │  Engine  │  │ Manager  │  │  Search  │  │  Engine  │  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │                    SERVICE PLANE                           │  │
│  │                                                            │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │  │
│  │  │ Session  │  │  Model   │  │  Task    │  │ Plugin   │  │  │
│  │  │ Manager  │  │ Manager  │  │ Manager  │  │ Manager  │  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │  │
│  └────────────────────────────────────────────────────────────┘  │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │                    FOUNDATION PLANE                        │  │
│  │                                                            │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │  │
│  │  │  Event   │  │  Config  │  │  Cache   │  │ Database │  │  │
│  │  │   Bus    │  │ Manager  │  │ Manager  │  │  (SQLite)│  │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │  │
│  └────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

### 3.2 Camadas

| Camada | Responsabilidade | Módulos |
|---|---|---|
| Control Plane | Orquestração e decisão | Planner, Scheduler, Executor, Validator, Recovery |
| Data Plane | Processamento de dados | Context, Prompt, Patch, Build, Git, Memory, Search, Terminal |
| Service Plane | Serviços transversais | Session, Model, Task, Plugin |
| Foundation Plane | Infraestrutura base | Event Bus, Config, Cache, Database |

### 3.3 Regra de Dependência

```
Foundation ← Service ← Data ← Control ← UI (externo)
```

Uma camada só pode depender de camadas abaixo dela. Nunca acima.

---

## 4. Event Bus

### 4.1 Objetivo

O Event Bus é o sistema nervoso central do Agent Engine. Todos os módulos se comunicam assincronamente através dele, garantindo total desacoplamento.

### 4.2 Responsabilidade

- Receber eventos de qualquer módulo
- Distribuir eventos para todos os subscribers interessados
- Garantir order dentro de um stream
- Suportar filtros por tipo de evento
- Suportar handlers síncronos e assíncronos
- Fornecer métricas de throughput e latência

### 4.3 Dados de Entrada

| Tipo | Descrição |
|---|---|
| `Event` | Struct com tipo, payload, timestamp, source |
| `Subscriber` | Handler + filtro de eventos |
| `Priority` | Prioridade de processamento |

### 4.4 Dados de Saída

| Tipo | Descrição |
|---|---|
| `EventHandlerResult` | OK, Retry, Skip, Error |
| `EventMetrics` | Contadores, latências |

### 4.5 APIs Públicas

```rust
trait EventBus: Send + Sync {
    // Publicar evento
    fn publish(&self, event: Event) -> Result<()>;
    
    // Subscrever a eventos
    fn subscribe<F>(&self, filter: EventFilter, handler: F) -> SubscriptionId
    where
        F: EventHandler + Send + Sync + 'static;
    
    // Cancelar inscrição
    fn unsubscribe(&self, id: SubscriptionId) -> Result<()>;
    
    // Publicar e aguardar primeiro handler
    async fn publish_and_wait(&self, event: Event) -> Result<()>;
    
    // Métricas
    fn metrics(&self) -> BusMetrics;
}
```

### 4.6 Eventos do Sistema

#### Control Plane Events

| Evento | Payload | Emissor | Consumidores |
|---|---|---|---|
| `ObjectiveReceived` | ObjectiveId, text | UI/API | Planner |
| `PlanCreated` | PlanId, Vec<Task> | Planner | Scheduler |
| `TaskScheduled` | TaskId, ScheduledAt | Scheduler | Executor |
| `TaskStarted` | TaskId, ExecutorId | Executor | Task Manager |
| `TaskCompleted` | TaskId, Result | Executor | Scheduler, Memory |
| `TaskFailed` | TaskId, Error | Executor | Recovery Engine |
| `TaskCancelled` | TaskId, Reason | Scheduler | Executor |
| `ValidationStarted` | TaskId, ValidationType | Validator | — |
| `ValidationPassed` | TaskId, ValidationType | Validator | Scheduler |
| `ValidationFailed` | TaskId, ValidationError | Validator | Recovery Engine |
| `RecoveryStarted` | TaskId, Strategy | Recovery Engine | — |
| `RecoveryCompleted` | TaskId, Result | Recovery Engine | Scheduler |
| `RecoveryExhausted` | TaskId, MaxRetries | Recovery Engine | UI |

#### Data Plane Events

| Evento | Payload | Emissor | Consumidores |
|---|---|---|---|
| `ContextUpdated` | ContextId, Files | Context Engine | Prompt Builder |
| `PromptReady` | PromptId, Prompt | Prompt Builder | Executor |
| `PatchGenerated` | PatchId, Patches | Executor | Patch Engine |
| `PatchApplied` | PatchId, Result | Patch Engine | Validator |
| `PatchReverted` | PatchId | Patch Engine | — |
| `BuildStarted` | BuildId | Build Engine | — |
| `BuildSucceeded` | BuildId, Duration | Build Engine | Scheduler |
| `BuildFailed` | BuildId, Errors | Build Engine | Recovery Engine |
| `TestsPassed` | TestId, Count | Validator | Scheduler |
| `TestsFailed` | TestId, Failures | Validator | Recovery Engine |
| `GitCommitCreated` | CommitId, Sha | Git Engine | — |
| `MemorySaved` | MemoryId, Type | Memory Manager | — |
| `SemanticSearchCompleted` | SearchId, Results | Semantic Search | Context Engine |

#### Service Plane Events

| Evento | Payload | Emissor | Consumidores |
|---|---|---|---|
| `SessionCreated` | SessionId | Session Manager | — |
| `SessionResumed` | SessionId | Session Manager | — |
| `SessionSaved` | SessionId | Session Manager | — |
| `ModelChanged` | ModelId, Previous | Model Manager | Executor |
| `ModelConnectionLost` | ModelId | Model Manager | Recovery Engine |
| `ModelConnectionRestored` | ModelId | Model Manager | — |
| `PluginLoaded` | PluginId | Plugin Manager | — |
| `PluginUnloaded` | PluginId, Reason | Plugin Manager | — |
| `PluginError` | PluginId, Error | Plugin Manager | — |

#### Foundation Events

| Evento | Payload | Emissor | Consumidores |
|---|---|---|---|
| `ConfigChanged` | ConfigKey, Old, New | Config Manager | Todos |
| `CacheHit` | CacheKey | Cache Manager | — |
| `CacheMiss` | CacheKey | Cache Manager | — |
| `DatabaseError` | Error | Database | Recovery Engine |

### 4.7 Implementação Conceitual

O Event Bus é implementado como um **Tokio broadcast channel** com:

1. **Tópicos por tipo**: Cada tipo de evento tem seu próprio channel
2. **Buffer circular**: Últimos N eventos acessíveis (replay)
3. **Handlers em threads separadas**: Não bloqueiam o publisher
4. **Filtros de subscription**: Cada subscriber recebe apenas eventos de interesse
5. **Métricas em tempo real**: Throughput, latência, erros

### 4.8 Eventos de Domínio vs Eventos de Infraestrutura

| Tipo | Exemplos | Processamento |
|---|---|---|
| Domain Events | TaskCompleted, BuildFailed | Processados por handlers de negócio |
| Integration Events | ConfigChanged, ModelChanged | Processados por handlers de infra |
| System Events | CacheHit, DatabaseError | Processados por handlers de sistema |

### 4.9 Ciclo de Vida

```
1. Módulo publica evento
2. Event Bus recebe
3. Event Bus identifica subscribers
4. Event Bus despacha para cada subscriber
5. Cada subscriber processa assincronamente
6. Event Bus coleta resultados
7. Event Bus publica eventos derivados (se houver)
8. Ciclo repete
```

### 4.10 Possíveis Gargalos

| Gargalo | Causa | Mitigação |
|---|---|---|
| throughput baixo | Muitos eventos/s | Buffer maior, batch processing |
| latência alta | Handlers lentos | Handlers rápidos, timeout |
| memory pressure | Muitos subscribers | Limite de subscribers por tópico |
| dead handler | Handler travado | Timeout por handler, watchdog |

### 4.11 Estratégias de Otimização

1. **Batch publishing**: Agrupar múltiplos eventos em uma publicação
2. **Lazy dispatch**: Despachar apenas quando subscriber estiver idle
3. **Event coalescing**: Fundir eventos duplicados (ex: múltiplos ContextUpdated)
4. **Backpressure**: Limitar fila por subscriber
5. **Metrics sampling**: Amostrar métricas em vez de contar cada evento

---

## 5. Módulo: Planner

### 5.1 Objetivo

Transformar objetivos de alto nível do usuário em planos de execução estruturados, com tarefas granulares, dependências claras e estimativas de esforço.

### 5.2 Responsabilidade

- Receber objetivos em linguagem natural
- Decompor em tarefas atômicas
- Definir dependências entre tarefas
- Estimar complexidade de cada tarefa
- Priorizar tarefas
- Adaptar plano quando contexto muda
- Nunca executar — apenas planejar

### 5.3 Dados de Entrada

| Tipo | Descrição |
|---|---|
| `Objective` | Texto do objetivo do usuário |
| `ProjectContext` | Índice do projeto, linguagens, estrutura |
| `MemoryContext` | Memórias relevantes do projeto |
| `Constraints` | Limitações (tempo, escopo, dependências) |

### 5.4 Dados de Saída

| Tipo | Descrição |
|---|---|
| `Plan` | Lista ordenada de tarefas com dependências |
| `Task` | Tarefa atômica com metadata |
| `TaskGraph` | Grafo de dependências (DAG) |
| `Estimate` | Estimativa de esforço por tarefa |

### 5.5 APIs Públicas

```rust
trait Planner: Send + Sync {
    // Criar plano a partir de objetivo
    async fn create_plan(&self, objective: Objective, ctx: ProjectContext) -> Result<Plan>;
    
    // Replanejar (quando contexto muda)
    async fn replan(&self, plan_id: PlanId, reason: ReplanReason) -> Result<Plan>;
    
    // Decompor tarefa grande em subtarefas
    async fn decompose(&self, task: Task, ctx: ProjectContext) -> Result<Vec<Task>>;
    
    // Estimar esforço
    async fn estimate(&self, task: Task, ctx: ProjectContext) -> Result<Estimate>;
    
    // Validar plano
    fn validate_plan(&self, plan: &Plan) -> Result<ValidationResult>;
    
    // Obter plano atual
    fn get_plan(&self, plan_id: PlanId) -> Option<&Plan>;
}
```

### 5.6 Detalhamento do Processo de Planejamento

#### Fase 1: Análise do Objetivo

```
Input: "Criar um ERP completo com módulos de vendas, estoque e financeiro"

Passo 1.1: Extrair entidades
├── "ERP" → sistema complexo, múltiplos módulos
├── "vendas" → módulo de vendas
├── "estoque" → módulo de estoque
└── "financeiro" → módulo financeiro

Passo 1.2: Identificar sub-objetivos
├── Arquitetura do sistema
├── Modelo de dados
├── Autenticação
├── Módulo de vendas
├── Módulo de estoque
├── Módulo financeiro
├── Integração entre módulos
├── Testes
└── Documentação

Passo 1.3: Classificar complexidade
├── Escopo: Grande (3+ módulos)
├── Dependências: Alta (módulos se integram)
├── Risco: Médio (ERPs são complexos)
└── Prioridade: Alta (objetivo principal)
```

#### Fase 2: Decomposição Hierárquica

```
Nível 0: Objetivo
└── "Criar ERP"

Nível 1: Épicos
├── E1: Arquitetura e Infraestrutura
├── E2: Módulo de Autenticação
├── E3: Módulo de Vendas
├── E4: Módulo de Estoque
├── E5: Módulo Financeiro
├── E6: Integrações
├── E7: Testes
└── E8: Deploy

Nível 2: Funcionalidades (por épico)
E1:
├── F1.1: Definir arquitetura
├── F1.2: Configurar projeto
├── F1.3: Setup de banco
└── F1.4: Estrutura de pastas

E2:
├── F2.1: Modelo de usuários
├── F2.2: Login/logout
├── F2.3: Roles e permissões
└── F2.4: Sessões

E3:
├── F3.1: Cadastro de clientes
├── F3.2: Cadastro de produtos
├── F3.3: Pedidos de venda
├── F3.4: Notas fiscais
└── F3.5: Relatórios

[... e assim por diante]

Nível 3: Tarefas (por funcionalidade)
F1.1:
├── T1.1.1: Definir padrão de pastas
├── T1.1.2: Escolher framework
├── T1.1.3: Configurar dependency injection
└── T1.1.4: Criar arquivo de configuração

F2.1:
├── T2.1.1: Definir schema de users
├── T2.1.2: Criar migration
├── T2.1.3: Criar model
├── T2.1.4: Criar repository
└── T2.1.5: Criar service
```

#### Fase 3: Construção do Grafo de Dependências

```
T1.1.1 (Definir padrão)
    ├──→ T1.1.2 (Escolher framework)
    │        ├──→ T1.1.3 (DI)
    │        └──→ T1.1.4 (Config)
    │
    └──→ T1.2.1 (Setup DB) ← T1.1.2
         └──→ T2.1.1 (Schema users) ← T1.2.1
              └──→ T2.1.2 (Migration) ← T2.1.1
                   └──→ T2.1.3 (Model) ← T2.1.2
                        └──→ T2.1.4 (Repository) ← T2.1.3
                             └──→ T2.1.5 (Service) ← T2.1.4
                                  └──→ T3.1.1 (Clientes) ← T2.1.5
                                       └──→ T3.3.1 (Pedidos) ← T3.1.1
```

#### Fase 4: Estimativa e Priorização

Para cada tarefa, o Planner estima:

| Fator | Peso | Métrica |
|---|---|---|
| Complexidade | 30% | Entidades envolvidas, lógica |
| Depuração | 25% | Número de dependências |
| Tamanho | 20% | LOC estimada |
| Risco | 15% | Incerteza de implementação |
| Urgência | 10% | Posição no caminho crítico |

**Score total = Σ(fator × peso)**

Tarefas com score > 7 = Alta prioridade  
Tarefas com score 4-7 = Média prioridade  
Tarefas com score < 4 = Baixa prioridade

#### F5: Validação do Plano

O Planner valida:

1. **DAG válido**: Sem ciclos
2. **Todas as dependências existem**: Nenhuma referência quebrada
3. **Escopo completo**: Todos os sub-objetivos cobertos
4. **Estimativa viável**: Não excede constraints
5. **Balanceamento**: Nenhum gargalo com 20+ tarefas paralelas

### 5.7 Eventos Emitidos

| Evento | Quando |
|---|---|
| `PlanCreated` | Novo plano gerado |
| `PlanUpdated` | Plano modificado |
| `TaskDecomposed` | Tarefa decomposta em subtarefas |
| `PlanValidationFailed` | Plano inválido detectado |
| `ReplanTriggered` | Replanejamento iniciado |

### 5.8 Eventos Consumidos

| Evento | Ação |
|---|---|
| `ObjectiveReceived` | Iniciar planejamento |
| `TaskFailed` | Avaliar se replaneja |
| `BuildFailed` | Avaliar se replaneja |
| `ContextUpdated` | Reavaliar dependências |

### 5.9 Dependências

| Módulo | Tipo | Uso |
|---|---|---|
| Project Indexer | Leitura | Entender estrutura do projeto |
| Memory Manager | Leitura | Contexto de decisões passadas |
| Semantic Search | Leitura | Encontrar código relacionado |
| Model Manager | Leitura | capabilities do modelo atual |
| Event Bus | Escrita | Publicar eventos de plano |

### 5.10 Ciclo de Vida

```
1. Recebe ObjectiveReceived
2. Carrega contexto do projeto
3. Consulta memória relevante
4. Analisa complexidade
5. Decompõe em épicos
6. Decompõe épicos em funcionalidades
7. Decompõe funcionalidades em tarefas
8. Constrói grafo de dependências
9. Estima esforço
10. Prioriza tarefas
11. Valida plano
12. Publica PlanCreated
13. Aguarda confirmação (opcional)
14. Publica tarefas para Scheduler
```

### 5.11 Possíveis Gargalos

| Gargalo | Causa | Mitigação |
|---|---|---|
| Decomposição ruim | Modelo não entende objetivo | Prompt bem estruturado + few-shot |
| Plano muito grande | Objetivo muito ambicioso | Limitar profundidade, iterar |
| Dependências erradas | LLM não prevê acoplamento | Validação via Project Indexer |
| Estimativas incorretas | Modelo não sabe estimar | Histórico de tarefas anteriores |

### 5.12 Estratégias de Otimização

1. **Cache de planos**: Objetivos similares → planos similares
2. **Incremental**: Decompor apenas 2 níveis à frente
3. **Lazy estimation**: Estimar apenas tarefas próximas
4. **Template library**: Planos pré-definidos para padrões comuns
5. **Learning**: Ajustar estimativas baseado em resultados reais

---

## 6. Módulo: Scheduler

### 6.1 Objetivo

Garantir que tarefas sejam executadas na ordem correta, respeitando dependências, com paralelismo seguro e cancelamento limpo.

### 6.2 Responsabilidade

- Manter fila de tarefas ordenada por dependências
- Detectar tarefas prontas para execução
- Alocar tarefas para executores
- Gerenciar paralelismo controlado
- Cancelar tarefas
- Reexecutar tarefas falhas
- Reportar progresso

### 6.3 Dados de Entrada

| Tipo | Descrição |
|---|---|
| `Plan` | Plano do Planner com tarefas e dependências |
| `TaskResult` | Resultado da execução de uma tarefa |
| `CancellationRequest` | Pedido de cancelamento |
| `RetryRequest` | Pedido de reexecução |

### 6.4 Dados de Saída

| Tipo | Descrição |
|---|---|
| `ScheduledTask` | Tarefa pronta para execução |
| `ExecutionCommand` | Comando para Executor |
| `ScheduleStatus` | Estado atual do agendamento |

### 6.5 APIs Públicas

```rust
trait Scheduler: Send + Sync {
    // Submeter plano
    async fn submit_plan(&self, plan: Plan) -> Result<()>;
    
    // Obter próxima tarefa
    async fn next_task(&self) -> Option<ScheduledTask>;
    
    // Reportar conclusão
    async fn report_completion(&self, task_id: TaskId, result: TaskResult) -> Result<()>;
    
    // Cancelar tarefa
    async fn cancel(&self, task_id: TaskId, reason: String) -> Result<()>;
    
    // Reexecutar tarefa
    async fn retry(&self, task_id: TaskId) -> Result<()>;
    
    // Pausar scheduler
    async fn pause(&self) -> Result<()>;
    
    // Retomar scheduler
    async fn resume(&self) -> Result<()>;
    
    // Status atual
    fn status(&self) -> ScheduleStatus;
    
    // Progresso
    fn progress(&self) -> ProgressReport;
}
```

### 6.6 Detalhamento do Agendamento

#### 6.6.1 Dependências

Cada tarefa declare suas dependências:

```rust
struct ScheduledTask {
    id: TaskId,
    dependencies: Vec<TaskId>,  // Tarefas que devem completar antes
    priority: Priority,          // Alta, Média, Baixa
    status: TaskStatus,          // Pending, Ready, Running, Done, Failed
    retry_count: u32,           // Número de retentativas
    max_retries: u32,           // Máximo de retentativas
    timeout: Duration,          // Timeout máximo
    assigned_to: Option<ExecutorId>,  // Executor atribuído
}
```

#### 6.6.2 Fila de Execução

O Scheduler mantém 3 filas:

```
┌─────────────────────────────────────────┐
│            PRIORITY QUEUE               │
│                                         │
│  Alta: [T3, T7, T12]                   │
│  Média: [T1, T5, T8, T14]             │
│  Baixa: [T2, T9]                       │
│                                         │
│  Próxima tarefa: T3 (deps satisfeitas) │
└─────────────────────────────────────────┘

┌─────────────────────────────────────────┐
│          WAITING QUEUE                  │
│                                         │
│  [T4 (deps: T3), T6 (deps: T3, T5)]   │
│  → T4 espera T3 completar              │
│  → T6 espera T3 E T5 completarem       │
└─────────────────────────────────────────┘

┌─────────────────────────────────────────┐
│          RUNNING SET                    │
│                                         │
│  [T1 → Executor-1, T5 → Executor-2]   │
│  Paralelismo máximo: 2                 │
└─────────────────────────────────────────┘
```

#### 6.6.3 Algoritmo de Agendamento

```
fn schedule_next():
    // 1. Verificar tarefas running
    running = get_running_tasks()
    if running.len() >= max_parallelism:
        return None  // Limite atingido
    
    // 2. Verificar tarefas ready
    for task in priority_queue:
        if task.dependencies.allcompleted() and task.status == Ready:
            // 3. Alocar executor
            executor = get_available_executor()
            if executor.is_some():
                task.status = Running
                task.assigned_to = executor
                return Some(task)
    
    return None  // Nenhuma tarefa pronta
```

#### 6.6.4 Prioridades

| Prioridade | Regra | Exemplo |
|---|---|---|
| Crítica | Caminho crítico | Build do projeto principal |
| Alta | Dependência de muitas tarefas | Migration de DB |
| Média | Padrão | Implementação de feature |
| Baixa | Opcional | Documentação, testes extras |

#### 6.6.5 Paralelismo

| Configuração | Valor padrão | Descrição |
|---|---|---|
| `max_parallel_tasks` | 4 | Tarefas simultâneas |
| `max_parallel_builds` | 1 | Builds simultâneos |
| `max_parallel_patches` | 1 | Patches simultâneos |
| `resource_limits` | Configurável | RAM, CPU por tarefa |

Regras de paralelismo:
1. Tarefas de leitura (busca, análise) podem rodar em paralelo
2. Tarefas de escrita (patch, build) são serializadas
3. Build nunca roda paralelo com patch
4. Tarefas do mesmo arquivo são serializadas

#### 6.6.6 Cancelamento

```
cancel(task_id):
    1. Marcar tarefa como Cancelled
    2. Se tarefa está running:
        a. Enviar sinal de cancelamento ao executor
        b. Aguardar timeout de graceful shutdown
        c. Se não respondeu: force kill
    3. Atualizar dependentes:
        a. Tarefas que dependem da cancelada → Cancelled também
        b. Opcionalmente: marcar como Skipped
    4. Publicar TaskCancelled
```

#### 6.6.7 Reexecução

```
retry(task_id):
    1. Verificar retry_count < max_retries
    2. Incrementar retry_count
    3. Resetar status para Ready
    4. Limpar resultado anterior
    5. Re-inserir na priority queue
    6. Publicar TaskRetrying
```

### 6.7 Eventos Emitidos

| Evento | Quando |
|---|---|
| `TaskScheduled` | Tarefa atribuída a executor |
| `TaskDispatched` | Tarefa enviada para execução |
| `TaskCancelled` | Tarefa cancelada |
| `TaskRetrying` | Reexecução iniciada |
| `ScheduleCompleted` | Todas as tarefas concluídas |
| `ScheduleStalled` | Nenhuma tarefa pode avançar |
| `ParallelismChanged` | Número de executores mudou |

### 6.8 Eventos Consumidos

| Evento | Ação |
|---|---|
| `PlanCreated` | Submeter plano |
| `TaskCompleted` | Atualizar dependências, liberar executor |
| `TaskFailed` | Avaliar retry, notificar recovery |
| `TaskCancelled` | Liberar executor |
| `BuildFailed` | Pausar tarefas dependentes |

### 6.9 Dependências

| Módulo | Tipo | Uso |
|---|---|---|
| Task Manager | Leitura/Escrita | Estado das tarefas |
| Event Bus | Escrita/Leitura | Publicar/consumir eventos |
| Config Manager | Leitura | Limites de paralelismo |

### 6.10 Ciclo de Vida

```
1. Recebe PlanCreated
2. Inicializa filas
3. Para cada tarefa:
   a. Calcular dependências
   b. Se sem dependências: marcar como Ready
   c. Senão: marcar como Waiting
4. Loop principal:
   a. Verificar tarefas Running que completaram
   b. Atualizar dependências
   c. Promover tarefas Waiting → Ready
   d. Agendar tarefas Ready
   e. Aguardar timeout ou evento
5. Quando todas completaram: publicar ScheduleCompleted
```

### 6.11 Possíveis Gargalos

| Gargalo | Causa | Mitigação |
|---|---|---|
| Deadlock | A dependência circular | Validação de DAG no Planner |
| Starvation | Tarefa de baixa prioridade nunca executa | Aging de prioridade |
| Head of line blocking | Tarefa lenta bloqueia fila | Timeout + cancelamento |
| Memory pressure | Muitas tarefas em espera | Limite de fila |

### 6.12 Estratégias de Otimização

1. **Work-stealing**: Executors ociosos pegam tarefas de outros
2. **Speculative execution**: Executar tarefa mesmo com dependência provisória
3. **Priority inheritance**: Tarefa bloqueada herda prioridade de quem depende
4. **Adaptive parallelism**: Ajustar paralelismo baseado em load
5. **Checkpoint**: Salvar estado do scheduler para recovery

---

## 7. Módulo: Executor

### 7.1 Objetivo

Gerenciar a comunicação com o LLM (llama.cpp), controlando o ciclo de vida de cada requisição — envio, streaming, timeout, retry e cancelamento.

### 7.2 Responsabilidade

- Receber tarefa do Scheduler
- Montar prompt via Prompt Builder
- Enviar para LLM
- Processar resposta em streaming
- Extrair patches da resposta
- Controlar timeouts
- Gerenciar retries
- Detectar falhas
- Reportar resultados

### 7.3 Dados de Entrada

| Tipo | Descrição |
|---|---|
| `ScheduledTask` | Tarefa a executar |
| `Prompt` | Prompt montado pelo Prompt Builder |
| `ExecutionContext` | Contexto da sessão atual |

### 7.4 Dados de Saída

| Tipo | Descrição |
|---|---|
| `ExecutionResult` | Sucesso + patches gerados |
| `ExecutionError` | Falha com detalhes |
| `StreamingToken` | Token durante streaming |

### 7.5 APIs Públicas

```rust
trait Executor: Send + Sync {
    // Executar tarefa
    async fn execute(&self, task: ScheduledTask, ctx: ExecutionContext) -> Result<ExecutionResult>;
    
    // Executar com streaming
    async fn execute_streaming(
        &self,
        task: ScheduledTask,
        ctx: ExecutionContext,
    ) -> Result<StreamingExecution>;
    
    // Cancelar execução atual
    async fn cancel(&self, execution_id: ExecutionId) -> Result<()>;
    
    // Verificar se está ocupado
    fn is_busy(&self) -> bool;
    
    // Status
    fn status(&self) -> ExecutorStatus;
}

trait StreamingExecution: Send {
    // Receber próximo token
    async fn next_token(&self) -> Option<Result<String>>;
    
    // Cancelar streaming
    async fn cancel(&self) -> Result<()>;
    
    // Obter resultado parcial
    fn partial_result(&self) -> &PartialResult;
}
```

### 7.6 Detalhamento da Comunicação com llama.cpp

#### 7.6.1 Protocolo de Comunicação

```
┌──────────┐     HTTP/1.1      ┌──────────────┐
│ Executor │ ─────────────────→ │  llama.cpp   │
│          │ ←───────────────── │  server      │
│          │    SSE Stream      │              │
└──────────┘                    └──────────────┘

Endpoint: POST /v1/chat/completions
Headers:  Content-Type: application/json
Body:     { model, messages, stream: true, ... }
Response: SSE stream de chunks
```

#### 7.6.2 Ciclo de Uma Execução

```
1. Executor recebe ScheduledTask
2. Executor consulta Prompt Builder
3. Prompt Builder monta prompt completo
4. Executor constrói request:
   a. model: model_id atual
   b. messages: prompt formatado
   c. stream: true
   d. temperature: config do planner
   e. max_tokens: budget restante
5. Executor envia request via HTTP
6. Executor recebe stream de chunks
7. Para cada chunk:
   a. Acumular tokens
   b. Verificar timeout
   c. Verificar cancelamento
   d. Notificar UI (se conectada)
8. Stream completo:
   a. Parsear resposta completa
   b. Extrair blocos de patch
   c. Retornar ExecutionResult
```

#### 7.6.3 Troca de Modelo

```
trocar_modelo(novo_modelo):
    1. Verificar se modelo está disponível
    2. Se sim:
        a. Atualizar config do Model Manager
        b. Invalidar cache de capabilities
        c. Publicar ModelChanged
        d. Continuar com modelo anterior até completar tarefa atual
    3. Se não:
        a. Reportar erro
        b. Manter modelo atual
```

#### 7.6.4 Controle de Timeout

| Tipo | Timeout padrão | Configurável |
|---|---|---|
| Conexão | 10s | Sim |
| Primeiro token | 30s | Sim |
| Streaming | 300s (5min) | Sim |
| Tarefa inteira | 600s (10min) | Sim |
| Build | 300s (5min) | Sim |

```
verificar_timeout(execution):
    elapsed = now() - execution.start_time
    
    if elapsed > execution.timeout:
        // Timeout!
        cancel(execution)
        publicar ExecutionTimeout {
            execution_id,
            elapsed,
            timeout,
            partial_result
        }
        return Error(Timeout)
    
    // First token timeout
    if execution.tokens_received == 0 and elapsed > first_token_timeout:
        cancel(execution)
        publicar FirstTokenTimeout { execution_id }
        return Error(FirstTokenTimeout)
```

#### 7.6.5 Retry

```
retry(execution, error):
    // Estratégia baseada no tipo de erro
    match error {
        Timeout => {
            // Retry com timeout maior
            new_timeout = min(execution.timeout * 1.5, MAX_TIMEOUT)
            retry_with(execution, new_timeout)
        }
        ConnectionError => {
            // Retry com backoff exponencial
            delay = min(BASE_DELAY * 2^retry_count, MAX_DELAY)
            sleep(delay)
            retry_with(execution, execution.timeout)
        }
        ModelOverloaded => {
            // Retry com delay maior
            delay = 30s
            sleep(delay)
            retry_with(execution, execution.timeout)
        }
        InvalidResponse => {
            // Retry com prompt ajustado
            new_prompt = execution.prompt.append_instruction(
                "Sua resposta anterior era inválida. Use exatamente o formato: ..."
            )
            retry_with_prompt(execution, new_prompt)
        }
        MaxRetriesReached => {
            // Não retry, reportar falha
            publicar ExecutionFailed { execution_id, error, retries }
            return Error(MaxRetries)
        }
    }
```

#### 7.6.6 Cancelamento

```
cancel(execution_id):
    1. Marcar execution como Cancelled
    2. Fechar HTTP connection (drop do stream)
    3. Aguardar cleanup do connection
    4. Liberar recursos
    5. Publicar ExecutionCancelled
```

#### 7.6.7 Detecção de Falhas

| Falha | Detecção | Ação |
|---|---|---|
| Conexão perdida | HTTP error | Retry com backoff |
| Timeout | Timer | Cancelar + retry |
| Resposta vazia | Parse | Retry com prompt ajustado |
| Resposta malformada | Parse | Retry com instrução explícita |
| Modelo sobrecarregado | HTTP 503 | Retry com delay |
| Modelo indisponível | HTTP 404 | Trocar modelo, reportar |
| Memória insuficiente | HTTP 500 | Reduzir contexto, retry |
| Formato inválido | Validação | Retry com instrução de formato |

### 7.7 Eventos Emitidos

| Evento | Quando |
|---|---|
| `ExecutionStarted` | Início da execução |
| `TokenReceived` | Cada token do streaming |
| `ExecutionCompleted` | Execução concluída |
| `ExecutionFailed` | Falha na execução |
| `ExecutionTimeout` | Timeout atingido |
| `ExecutionCancelled` | Execução cancelada |
| `RetryScheduled` | Retry agendado |
| `ModelSwitched` | Modelo trocado |

### 7.8 Eventos Consumidos

| Evento | Ação |
|---|---|
| `TaskScheduled` | Iniciar execução |
| `TaskCancelled` | Cancelar execução |
| `ModelChanged` | Atualizar modelo |
| `ModelConnectionLost` | Pausar execuções |

### 7.9 Dependências

| Módulo | Tipo | Uso |
|---|---|---|
| Llama Connector | Leitura/Escrita | Comunicação HTTP |
| Prompt Builder | Leitura | Montar prompt |
| Patch Engine | Leitura | Extrair patches |
| Model Manager | Leitura | Modelo atual |
| Event Bus | Escrita | Publicar eventos |
| Config Manager | Leitura | Timeouts, limits |

### 7.10 Ciclo de Vida

```
1. Aguardando tarefa (idle)
2. Recebe TaskScheduled
3. Consulta Prompt Builder
4. Monta request
5. Envia para LLM
6. Recebe stream
7. Processa tokens
8. Completa ou falha
9. Extrai patches (se sucesso)
10. Reporta resultado
11. Volta ao estado idle
```

### 7.11 Possíveis Gargalos

| Gargalo | Causa | Mitigação |
|---|---|---|
| Lento | Modelo local lento | Reduzir contexto, usar modelo menor |
| Timeout | Modelo muito demorado | Ajustar timeout, usar streaming |
| Memória | Resposta muito grande | Truncar resposta, limitar max_tokens |
| Conexão | llama.cpp cai | Auto-reconnect, fallback |

### 7.12 Estratégias de Otimização

1. **Request batching**: Agrupar múltiplas tarefas em uma requisição (quando possível)
2. **Prompt caching**: Reutilizar partes do prompt que não mudam
3. **Streaming processing**: Processar tokens enquanto chegam
4. **Connection pooling**: Reutilizar conexões HTTP
5. **Speculative prefetch**: Carregar próximo prompt enquanto modelo processa atual

---

## 8. Módulo: Context Engine

### 8.1 Objetivo

Determinar quais informações incluir no contexto de cada requisição ao LLM, maximizando relevância e minimizando tokens.

### 8.2 Responsabilidade

- Selecionar arquivos relevantes
- Extrair trechos relevantes
- Coletar diffs recentes
- Recuperar memória contextual
- Respeitar budget de tokens
- Cache de contexto

### 8.3 APIs Públicas

```rust
trait ContextEngine: Send + Sync {
    // Construir contexto para tarefa
    async fn build_context(&self, task: &Task, session: &Session) -> Result<Context>;
    
    // Selecionar arquivos relevantes
    async fn select_files(&self, query: &str, project: &Project) -> Result<Vec<ScoredFile>>;
    
    // Extrair trecho relevante de arquivo
    async fn extract_relevant_section(&self, file: &File, query: &str) -> Result<FileSection>;
    
    // Coletar diffs da sessão
    async fn collect_diffs(&self, session: &Session) -> Result<Vec<Diff>>;
    
    // Limpar cache
    fn invalidate_cache(&self, file_path: Option<&Path>);
}
```

### 8.4 Detalhamento

(Detalhes conforme documentação de arquitetura principal — seção Context Engine)

### 8.5 Eventos Emitidos

| Evento | Quando |
|---|---|
| `ContextBuilt` | Contexto pronto |
| `ContextUpdated` | Contexto atualizado |
| `ContextTruncated` | Contexto truncado por budget |

### 8.6 Eventos Consumidos

| Evento | Ação |
|---|---|
| `TaskScheduled` | Construir contexto |
| `PatchApplied` | Invalidar cache do arquivo |
| `FileModified` | Invalidar cache |

---

## 9. Módulo: Prompt Builder

### 9.1 Objetivo

Montar prompts otimizados para economia de tokens, maximizando a qualidade da resposta do LLM.

### 9.2 Responsabilidade

- Montar system prompt por modo
- Incluir contexto selecionado
- Formatar histórico de conversa
- Incluir memória relevante
- Otimizar para budget de tokens
- Validar que resposta cabe no budget

### 9.3 APIs Públicas

```rust
trait PromptBuilder: Send + Sync {
    // Montar prompt completo
    async fn build_prompt(&self, task: &Task, context: &Context, mode: PromptMode) -> Result<Prompt>;
    
    // Montar system prompt
    fn build_system_prompt(&self, mode: PromptMode, project: &Project) -> Result<String>;
    
    // Estimar tokens
    fn estimate_tokens(&self, prompt: &Prompt) -> TokenCount;
    
    // Comprimir prompt se exceder budget
    async fn compress(&self, prompt: &Prompt, budget: TokenCount) -> Result<Prompt>;
}
```

### 9.4 Detalhamento

(Detalhes conforme documentação de arquitetura principal — seção Prompt Builder)

---

## 10. Módulo: Patch Engine

### 10.1 Objetivo

Extrair, validar, aplicar e reverter patches no código fonte de forma segura e auditável.

### 10.2 Responsabilidade

- Parsear patches de respostas do LLM
- Validar patches antes de aplicar
- Aplicar patches com backup
- Verificar integridade pós-aplicação
- Reverter patches (undo)
- Gerar diffs para visualização

### 10.3 APIs Públicas

```rust
trait PatchEngine: Send + Sync {
    // Extrair patches de resposta
    fn parse_patches(&self, response: &str) -> Result<Vec<Patch>>;
    
    // Validar patches
    async fn validate(&self, patches: &[Patch]) -> Result<Vec<ValidatedPatch>>;
    
    // Aplicar patches
    async fn apply(&self, patches: &[ValidatedPatch]) -> Result<ApplyResult>;
    
    // Reverter último patch
    async fn revert(&self, patch_id: PatchId) -> Result<RevertResult>;
    
    // Reverter todos os patches de uma sessão
    async fn revert_all(&self, session_id: SessionId) -> Result<RevertResult>;
    
    // Gerar diff
    fn generate_diff(&self, result: &ApplyResult) -> Diff;
}
```

### 10.4 Detalhamento

(Detalhes conforme documentação de arquitetura principal — seção Patch Engine)

---

## 11. Módulo: Build Engine

### 11.1 Objetivo

Detectar, executar e analisar compilações do projeto, suportando correção automática de erros.

### 11.2 Responsabilidade

- Detectar sistema de build
- Executar compilação
- Parsear erros de compilação
- Sugerir correções
- Gerenciar timeouts de build
- Suportar múltiplos compiladores

### 11.3 APIs Públicas

```rust
trait BuildEngine: Send + Sync {
    // Detectar build system
    fn detect_build_system(&self, project: &Project) -> Option<BuildSystem>;
    
    // Executar build
    async fn build(&self, project: &Project, config: BuildConfig) -> Result<BuildResult>;
    
    // Parsear erros
    fn parse_errors(&self, output: &str, system: BuildSystem) -> Vec<BuildError>;
    
    // Verificar se projeto compila
    async fn check(&self, project: &Project) -> Result<CheckResult>;
    
    // Cancelar build em andamento
    async fn cancel_build(&self) -> Result<()>;
}
```

### 11.4 Detalhamento

(Detalhes conforme documentação de arquitetura principal — seção Build Engine)

---

## 12. Módulo: Validator

### 12.1 Objetivo

Executar pipeline completo de validações pós-patch, garantindo qualidade do código antes de avançar.

### 12.2 Responsabilidade

- Compilação (via Build Engine)
- Lint (via plugins)
- Testes (via plugins)
- Formatação (via plugins)
- Análise estática (via plugins)
- Validação AST (via Tree-sitter)
- Orquestrar pipeline de validação

### 12.3 APIs Públicas

```rust
trait Validator: Send + Sync {
    // Validar após patch
    async fn validate_after_patch(&self, result: &ApplyResult) -> ValidationResult;
    
    // Validar arquivo específico
    async fn validate_file(&self, file: &File, validations: &[ValidationType]) -> ValidationResult;
    
    // Rodar validação específica
    async fn run_validation(&self, validation: ValidationType, target: &Target) -> ValidationOutput;
    
    // Pipeline completo
    async fn full_validation(&self, project: &Project) -> FullValidationResult;
    
    // Registrar validador customizado
    fn register_validator(&self, name: String, validator: Box<dyn CustomValidator>);
}
```

### 12.4 Pipeline de Validação

```
┌─────────────────────────────────────────────────────────────┐
│                   VALIDATION PIPELINE                        │
│                                                              │
│  Patch Applied                                               │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────────┐                                       │
│  │ 1. AST Validation│  Tree-sitter parse check              │
│  │    (rápido, ~1s) │  Verifica sintaxe                     │
│  └────────┬─────────┘                                       │
│           │ Se OK                                            │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 2. Format Check  │  Formatação de código                 │
│  │    (rápido, ~2s) │  rustfmt, prettier, etc.              │
│  └────────┬─────────┘                                       │
│           │ Se OK                                            │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 3. Lint          │  Análise estática                     │
│  │    (médio, ~10s) │  clippy, eslint, etc.                 │
│  └────────┬─────────┘                                       │
│           │ Se OK                                            │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 4. Build         │  Compilação                           │
│  │    (lento, ~30s) │  cargo build, tsc, etc.               │
│  └────────┬─────────┘                                       │
│           │ Se OK                                            │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 5. Tests         │  Testes unitários                     │
│  │    (lento, ~60s) │  cargo test, jest, etc.               │
│  └────────┬─────────┘                                       │
│           │ Se OK                                            │
│           ▼                                                  │
│  VALIDATION PASSED                                           │
│                                                              │
│  Em caso de falha em qualquer etapa:                        │
│  → Reportar erro detalhado                                  │
│  → Enviar para Recovery Engine                              │
│  → Aguardar decisão                                          │
└─────────────────────────────────────────────────────────────┘
```

### 12.5 Tipos de Validação

| Tipo | Ferramenta | Velocidade | Prioridade |
|---|---|---|---|
| AST Validation | Tree-sitter | ~1s | Sempre |
| Format Check | rustfmt/prettier | ~2s | Sempre |
| Lint | clippy/eslint | ~10s | Sempre |
| Build | cargo/tsc | ~30s | Sempre |
| Unit Tests | cargo test/jest | ~60s | Opcional |
| Integration Tests | custom | ~120s | Opcional |
| Static Analysis | custom | ~30s | Opcional |

### 12.6 Eventos Emitidos

| Evento | Quando |
|---|---|
| `ValidationStarted` | Pipeline iniciado |
| `ValidationStepPassed` | Etapa passou |
| `ValidationStepFailed` | Etapa falhou |
| `ValidationPassed` | Todas as etapas OK |
| `ValidationFailed` | Alguma etapa falhou |
| `ValidationReport` | Relatório completo |

### 12.7 Eventos Consumidos

| Evento | Ação |
|---|---|
| `PatchApplied` | Iniciar validação |
| `BuildFailed` | Analisar erros |
| `TestsFailed` | Analisar falhas |

---

## 13. Módulo: Recovery Engine

### 13.1 Objetivo

Detectar falhas automaticamente e executar ciclos de recuperação sem intervenção do usuário, até o sucesso ou exaustão de tentativas.

### 13.2 Responsabilidade

- Monitorar falhas do sistema
- Classificar tipo de falha
- Selecionar estratégia de recuperação
- Executar ciclo de recovery
- Escalar para humano quando necessário
- Aprender com falhas

### 13.3 APIs Públicas

```rust
trait RecoveryEngine: Send + Sync {
    // Reportar falha
    async fn report_failure(&self, failure: Failure) -> Result<RecoveryPlan>;
    
    // Executar recovery
    async fn execute_recovery(&self, plan: RecoveryPlan) -> Result<RecoveryResult>;
    
    // Verificar se deve tentar novamente
    fn should_retry(&self, failure: &Failure, history: &[RecoveryAttempt]) -> bool;
    
    // Obter histórico de recovery
    fn history(&self, task_id: TaskId) -> Vec<RecoveryAttempt>;
    
    // Resetar contador de retry
    fn reset_retries(&self, task_id: TaskId);
}
```

### 13.4 Detalhamento do Sistema de Recovery

#### 13.4.1 Tipos de Falha e Estratégias

| Tipo de Falha | Estratégia | Max Tentativas |
|---|---|---|
| `PatchInvalid` | Rollback + retry com prompt ajustado | 3 |
| `PatchConflict` | Rollback + re-extrair contexto + retry | 2 |
| `BuildFailed` | Analisar erros + retry com contexto de erro | 3 |
| `TestFailed` | Retry com contexto de teste | 2 |
| `LintFailed` | Auto-fix + retry | 2 |
| `FormatFailed` | Auto-format + retry | 1 |
| `Timeout` | Retry com timeout maior | 2 |
| `ModelUnavailable` | Trocar modelo + retry | 1 |
| `ModelOverloaded` | Aguardar + retry | 3 |
| `ContextTooLarge` | Reduzir contexto + retry | 2 |
| `InvalidResponse` | Retry com instrução explícita | 3 |
| `ConnectionLost` | Reconectar + retry | 3 |
| `Unknown` | Log + aguardar humano | 0 |

#### 13.4.2 Ciclo de Recovery

```
┌─────────────────────────────────────────────────────────────┐
│                   RECOVERY CYCLE                             │
│                                                              │
│  Falha detectada                                             │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────────┐                                       │
│  │ 1. Classificar   │  Identificar tipo de falha            │
│  │    falha         │  Extrair detalhes                     │
│  └────────┬─────────┘                                       │
│           │                                                  │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 2. Verificar     │  retry_count < max_retries?          │
│  │    tentativas    │  Histórico mostra padrão?            │
│  └────────┬─────────┘                                       │
│           │                                                  │
│     ┌─────┴─────┐                                          │
│     ▼           ▼                                          │
│  Pode retry  Não pode retry                                 │
│     │           │                                           │
│     ▼           ▼                                           │
│  ┌──────────────┐  ┌──────────────────┐                    │
│  │ 3. Rollback  │  │ ESCALAR PARA    │                    │
│  │    (se       │  │ HUMANO          │                    │
│  │  aplicável)  │  └──────────────────┘                    │
│  └──────┬───────┘                                           │
│         │                                                   │
│         ▼                                                   │
│  ┌──────────────────┐                                       │
│  │ 4. Gerar novo    │  Ajustar prompt baseado no erro      │
│  │    prompt        │  Incluir contexto de correção        │
│  └────────┬─────────┘                                       │
│           │                                                  │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 5. Retry         │  Enviar ao LLM                       │
│  │    execução      │  Processar resposta                  │
│  └────────┬─────────┘                                       │
│           │                                                  │
│           ▼                                                  │
│  ┌──────────────────┐                                       │
│  │ 6. Validar       │  Rodar pipeline de validação         │
│  │    resultado     │  Verificar se resolveu               │
│  └────────┬─────────┘                                       │
│           │                                                  │
│     ┌─────┴─────┐                                          │
│     ▼           ▼                                          │
│  Sucesso    Falhou novamente                                │
│     │           │                                           │
│     ▼           ▼                                           │
│  ┌──────────┐  Voltar ao Passo 1                            │
│  │ CONCLUIR │  (incrementar retry_count)                   │
│  └──────────┘                                               │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

#### 13.4.3 Rollback

```
rollback(patch_id):
    1. Buscar backup do patch
    2. Restaurar arquivo original
    3. Verificar restauração (AST parse)
    4. Publicar PatchReverted
    5. Limpar cache do arquivo
```

#### 13.4.4 Ajuste de Prompt

O Recovery Engine ajusta o prompt baseado no tipo de erro:

| Erro | Ajuste no Prompt |
|---|---|
| Patch inválido | "O patch anterior não era aplicável. O arquivo mudou. Use SEARCH/REPLACE." |
| Build failed | "O código gerou erros de compilação: [erros]. Corrija." |
| Test failed | "Os testes falharam: [falhas]. Corrija." |
| Formato inválido | "Use exatamente o formato ```patch ... ```" |
| Timeout | "Responda de forma mais concisa." |
| Contexto grande | "O contexto é limitado. Foque apenas no arquivo principal." |

#### 13.4.5 Detecção de Padrões

O Recovery Engine aprende com falhas repetidas:

```rust
struct FailurePattern {
    failure_type: FailureType,
    context: String,        // Ex: "arquivo src/main.rs"
    attempts: u32,          // Número de tentativas
    last_error: String,     // Último erro
    suggested_action: String,  // Ação sugerida
}
```

Se o mesmo padrão aparece 3+ vezes → escalar para humano.

### 13.5 Eventos Emitidos

| Evento | Quando |
|---|---|
| `RecoveryStarted` | Ciclo de recovery iniciado |
| `RecoveryStepCompleted` | Etapa do recovery concluída |
| `RecoveryCompleted` | Recovery bem-sucedido |
| `RecoveryExhausted` | Todas as tentativas esgotadas |
| `RecoveryEscalated` | Escalado para humano |
| `RecoveryPatternDetected` | Padrão de falha repetido |

### 13.6 Eventos Consumidos

| Evento | Ação |
|---|---|
| `TaskFailed` | Iniciar recovery |
| `PatchApplied` | Verificar se precisa recovery |
| `ValidationFailed` | Iniciar recovery |
| `BuildFailed` | Analisar e recovery |
| `TestsFailed` | Analisar e recovery |

### 13.7 Dependências

| Módulo | Tipo | Uso |
|---|---|---|
| Patch Engine | Leitura/Escrita | Rollback |
| Build Engine | Leitura | Analisar erros |
| Validator | Leitura | Resultado de validação |
| Executor | Leitura/Escrita | Retry de execução |
| Prompt Builder | Leitura/Escrita | Ajustar prompt |
| Event Bus | Escrita | Publicar eventos |
| Memory Manager | Escrita | Aprender com falhas |

### 13.8 Ciclo de Vida

```
1. Aguardando falhas (idle)
2. Recebe evento de falha
3. Classifica falha
4. Verifica se pode retry
5. Se sim:
   a. Rollback (se aplicável)
   b. Ajusta prompt
   c. Retry execução
   d. Valida resultado
   e. Se sucesso: volta ao idle
   f. Se falha: incrementa contador, repete
6. Se não:
   a. Escala para humano
   b. Salva padrão de falha
   c. Volta ao idle
```

### 13.9 Possíveis Gargalos

| Gargalo | Causa | Mitigação |
|---|---|---|
| Loop infinito | Padrão de falha não detectado | Limite máximo de retries |
| Rollback lento | Arquivo muito grande | Rollback parcial, incremental |
| Prompt muito grande | Muitas instruções de correção | Comprimir prompt |
| Aprendizado ruim | Padrões errados | Validação de padrões |

### 13.10 Estratégias de Otimização

1. **Pattern caching**: Cache de padrões de falha conhecidos
2. **Predictive rollback**: Rollback preemptivo antes de aplicar
3. **Parallel validation**: Validar múltiplas correções em paralelo
4. **Escalation heuristics**: Heurísticas inteligentes para escalar
5. **Failure forecasting**: Prever falhas baseado em contexto

---

## 14. Módulo: Git Engine

### 14.1 Objetivo

Gerenciar todas as operações Git necessárias para versionamento automático do código.

### 14.2 APIs Públicas

```rust
trait GitEngine: Send + Sync {
    // Status do repositório
    async fn status(&self) -> Result<RepoStatus>;
    
    // Diff
    async fn diff(&self, options: DiffOptions) -> Result<Diff>;
    
    // Stage
    async fn stage(&self, paths: &[PathBuf]) -> Result<()>;
    
    // Commit
    async fn commit(&self, message: &str) -> Result<CommitId>;
    
    // Criar branch
    async fn create_branch(&self, name: &str) -> Result<()>;
    
    // Switch branch
    async fn switch_branch(&self, name: &str) -> Result<()>;
    
    // Histórico
    async fn history(&self, limit: usize) -> Result<Vec<Commit>>;
    
    // Revert
    async fn revert(&self, commit_id: CommitId) -> Result<()>;
}
```

---

## 15. Módulo: Memory Manager

### 15.1 Objetivo

Manter memória persistente do projeto e das interações, enriquecendo o contexto do LLM com conhecimento acumulado.

### 15.2 APIs Públicas

```rust
trait MemoryManager: Send + Sync {
    // Salvar memória
    async fn save(&self, memory: MemoryEntry) -> Result<MemoryId>;
    
    // Recuperar memória relevante
    async fn recall(&self, query: &str, project: &Project) -> Result<Vec<MemoryEntry>>;
    
    // Salvar sessão
    async fn save_session(&self, session: &Session) -> Result<SessionId>;
    
    // Carregar sessão
    async fn load_session(&self, session_id: SessionId) -> Result<Session>;
    
    // Listar sessões
    async fn list_sessions(&self, project: &Project) -> Result<Vec<SessionSummary>>;
    
    // Consolidar memória
    async fn consolidate(&self, project: &Project) -> Result<()>;
}
```

---

## 16. Módulo: Session Manager

### 16.1 Objetivo

Gerenciar o ciclo de vida das sessões de interação.

### 16.2 APIs Públicas

```rust
trait SessionManager: Send + Sync {
    // Criar sessão
    async fn create(&self, project: Project) -> Result<Session>;
    
    // Salvar sessão
    async fn save(&self, session: &Session) -> Result<()>;
    
    // Carregar sessão
    async fn load(&self, session_id: SessionId) -> Result<Session>;
    
    // Listar sessões
    async fn list(&self, project: &Project) -> Result<Vec<SessionSummary>>;
    
    // Deletar sessão
    async fn delete(&self, session_id: SessionId) -> Result<()>;
    
    // Auto-save
    async fn auto_save(&self, session: &Session) -> Result<()>;
}
```

---

## 17. Módulo: Model Manager

### 17.1 Objetivo

Gerenciar a conexão e configuração dos modelos de linguagem.

### 17.2 APIs Públicas

```rust
trait ModelManager: Send + Sync {
    // Listar modelos disponíveis
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;
    
    // Obter modelo atual
    fn current_model(&self) -> &ModelInfo;
    
    // Trocar modelo
    async fn switch_model(&self, model_id: &str) -> Result<()>;
    
    // Verificar conexão
    async fn check_connection(&self) -> Result<ConnectionStatus>;
    
    // Obter capabilities
    async fn capabilities(&self) -> Result<ModelCapabilities>;
    
    // Auto-detect modelo
    async fn auto_detect(&self) -> Result<Option<ModelInfo>>;
}
```

---

## 18. Módulo: Task Manager

### 18.1 Objetivo

Gerenciar o estado de todas as tarefas do sistema.

### 18.2 APIs Públicas

```rust
trait TaskManager: Send + Sync {
    // Criar tarefa
    async fn create(&self, task: NewTask) -> Result<Task>;
    
    // Atualizar status
    async fn update_status(&self, task_id: TaskId, status: TaskStatus) -> Result<()>;
    
    // Obter tarefa
    async fn get(&self, task_id: TaskId) -> Result<Option<Task>>;
    
    // Listar tarefas
    async fn list(&self, filter: TaskFilter) -> Result<Vec<Task>>;
    
    // Adicionar resultado
    async fn add_result(&self, task_id: TaskId, result: TaskResult) -> Result<()>;
    
    // Obter histórico
    async fn history(&self, task_id: TaskId) -> Result<Vec<TaskEvent>>;
}
```

---

## 19. Módulo: Plugin Manager

### 19.1 Objetivo

Carregar, gerenciar e descarregar plugins que estendem a funcionalidade do Agent Engine.

### 19.2 APIs Públicas

```rust
trait PluginManager: Send + Sync {
    // Carregar plugin
    async fn load(&self, plugin_path: &Path) -> Result<PluginId>;
    
    // Descarregar plugin
    async fn unload(&self, plugin_id: PluginId) -> Result<()>;
    
    // Listar plugins carregados
    fn loaded_plugins(&self) -> Vec<PluginInfo>;
    
    // Chamar hook de plugin
    async fn call_hook(&self, hook: HookPoint, context: &HookContext) -> Result<HookResult>;
    
    // Verificar se plugin está ativo
    fn is_active(&self, plugin_id: PluginId) -> bool;
}
```

---

## 20. Plugin API

### 20.1 Objetivo

Permitir que plugins estendam qualquer parte do Agent Engine sem modificar o código core.

### 20.2 Conceito

Um plugin é um módulo dinâmico que se registra no Plugin Manager e expõe hooks que são chamados em pontos específicos do ciclo de vida.

### 20.3 Lifecycle Hooks

| Hook | Quando | Pode fazer |
|---|---|---|
| `on_startup` | Engine iniciando | Inicializar recursos |
| `on_shutdown` | Engine encerrando | Limpar recursos |
| `on_task_created` | Tarefa criada | Modificar tarefa |
| `on_task_started` | Tarefa iniciando | Preparar contexto |
| `on_task_completed` | Tarefa concluída | Processar resultado |
| `on_task_failed` | Tarefa falhou | Sugerir recovery |
| `on_prompt_building` | Prompt sendo montado | Adicionar instruções |
| `on_patch_generated` | Patch gerado | Validar/customizar |
| `on_patch_applied` | Patch aplicado | Pós-processamento |
| `on_build_started` | Build iniciando | Configurar build |
| `on_build_completed` | Build concluído | Processar resultado |
| `on_validation_running` | Validação rodando | Adicionar validações |
| `on_error` | Erro ocorrendo | Tratar/ignorar |
| `on_event` | Qualquer evento | Reagir a eventos |

### 20.4 Plugin Interface

```rust
trait Plugin: Send + Sync {
    // Nome do plugin
    fn name(&self) -> &str;
    
    // Versão
    fn version(&self) -> &str;
    
    // Hooks que este plugin implementa
    fn supported_hooks(&self) -> Vec<HookPoint>;
    
    // Handler para hook
    fn handle_hook(&self, hook: HookPoint, ctx: &HookContext) -> Result<HookResult>;
    
    // Inicialização
    fn init(&mut self, config: &PluginConfig) -> Result<()>;
    
    // Cleanup
    fn cleanup(&mut self) -> Result<()>;
}
```

### 20.5 Plugin Config

```rust
struct PluginConfig {
    enabled: bool,
    priority: u32,        // Maior = executar primeiro
    settings: HashMap<String, Value>,
    hooks: Vec<HookPoint>,
}
```

### 20.6 Exemplo de Plugin

```
Plugin: "custom-lint"
├── Hooks: [on_validation_running]
├── Config: { command: "my-lint --strict" }
└── Comportamento:
    1. Aguarda hook on_validation_running
    2. Executa my-lint no arquivo
    3. Retorna resultado de validação
    4. Se falhou: reporta erro detalhado
```

### 20.7 Segurança de Plugins

| Medida | Descrição |
|---|---|
| Isolamento | Plugins rodam em threads separadas |
| Sandbox | Sem acesso direto a filesystem (exceto configurado) |
| Timeouts | Hooks têm timeout máximo |
| Permissões | Plugin declara permissões necessárias |
| Rate limiting | Máximo de chamadas por minuto |
| Audit log | Todas as ações são logadas |

---

## 21. Escalabilidade

### 21.1 Faixas de Tamanho de Projeto

| Faixa | Arquivos | Estratégia |
|---|---|---|
| Pequeno | <100 | Tudo em memória, sem background |
| Médio | 100-1.000 | SQLite + cache em memória |
| Grande | 1.000-10.000 | Background indexing + lazy loading |
| Massivo | 10.000-100.000 | Sharding + mmap + incremental |

### 21.2 Estratégias por Componente

#### Context Engine

| Faixa | Estratégia |
|---|---|
| <100 arquivos | Selecionar todos, sem scoring |
| 100-1K | Scoring simplificado, top-20 |
| 1K-10K | Scoring completo, top-10, lazy load |
| 10K-100K | Índice em disco, busca por diretório |

#### Project Indexer

| Faixa | Estratégia |
|---|---|
| <100 | Indexar tudo em memória |
| 100-1K | Indexar em background, SQLite |
| 1K-10K | Indexar incremental, sharding |
| 10K-100K | mmap, indexação sob demanda |

#### Semantic Search

| Faixa | Estratégia |
|---|---|
| <100 | BM25 puro, sem embeddings |
| 100-1K | Embeddings em memória |
| 1K-10K | Embeddings em disco, batch |
| 10K-100K | Quantização, sharding, cache |

#### Memory

| Faixa | Estratégia |
|---|---|
| <100 | Tudo em memória |
| 100-1K | SQLite, sem consolidação |
| 1K-10K | SQLite + consolidação periódica |
| 10K-100K | TTL agressivo, compressão |

### 21.3 Auto-Detection

```rust
fn select_strategy(project: &ProjectInfo) -> Strategy {
    let file_count = project.file_count;
    
    match file_count {
        0..100 => Strategy::Lite,
        100..1000 => Strategy::Normal,
        1000..10000 => Strategy::Large,
        _ => Strategy::Massive,
    }
}
```

### 21.4 Limites Configuráveis

```toml
[scalability]
max_indexed_files = 50000
max_context_files = 10
max_context_tokens = 24000
max_memory_entries = 10000
max_concurrent_tasks = 4
background_indexing = true
embedding_batch_size = 64
cache_max_size_mb = 512
```

---

## 22. Robustez e Modo Headless

### 22.1 Princípio

O Agent Engine é um **serviço independente** que pode operar:
- Com UI (WPF/WinUI 3)
- Sem UI (CLI)
- Como daemon (serviço Windows)
- Em container

A UI é apenas um cliente que se conecta via gRPC/IPC.

### 22.2 Arquitetura Cliente-Servidor

```
┌─────────────┐     gRPC      ┌─────────────────────────────┐
│  UI (WPF)   │ ←───────────→ │                             │
└─────────────┘                │     Agent Engine            │
                               │     (Servidor)              │
┌─────────────┐     gRPC      │                             │
│  CLI        │ ←───────────→ │  ┌─────────────────────┐   │
└─────────────┘                │  │   Control Plane     │   │
                               │  ├─────────────────────┤   │
┌─────────────┐     gRPC      │  │   Data Plane        │   │
│  Daemon     │ ←───────────→ │  ├─────────────────────┤   │
└─────────────┘                │  │   Service Plane     │   │
                               │  ├─────────────────────┤   │
┌─────────────┐     gRPC      │  │   Foundation Plane  │   │
│  Container  │ ←───────────→ │  └─────────────────────┘   │
└─────────────┘                │                             │
                               └─────────────────────────────┘
```

### 22.3 Modo Headless

```rust
// O Agent Engine pode ser iniciado sem nenhuma UI
let engine = AgentEngine::new(config);
engine.start_headless().await?;

// Operações disponíveis em modo headless:
// - Criar plano
// - Executar tarefas
// - Build + test
// - Git operations
// - Tudo exceto interação visual

// CLI como cliente:
llamadev plan "Criar ERP"
llamadev execute --plan plan_id
llamadev build
llamadev status
```

### 22.4 Tolerância a Falhas

| Falha | Comportamento |
|---|---|
| UI desconecta | Engine continua rodando |
| UI reconecta | Retoma de onde parou |
| llama.cpp cai | Pausa execuções, reconecta |
| DB corrompida | Reconstrói de eventos |
| Disco cheio | Para writes, reporta |
| RAM insuficiente | Evict cache, reporta |
| Plugin crasha | Descarrega plugin, continua |

### 22.5 Graceful Degradation

```
Sem UI:
    → Executa todas as funcionalidades
    → Output via CLI ou log

Sem DB:
    → Opera com cache em memória
    → Reconstrói quando DB voltar

Sem Internet:
    → Funciona 100% (modelo local)
    → Git push/pop não funciona

Sem Git:
    → Patches sem versionamento
    → Backup manual

Sem plugins:
    → Validação básica apenas
    → Sem lint customizado
```

### 22.6 Estado Persistente

O Agent Engine persiste:
- Sessões ativas
- Histórico de tarefas
- Memória do projeto
- Índice do projeto
- Cache de embeddings
- Configurações
- Logs

Tudo em SQLite com WAL mode para concorrência.

---

## 23. Auditoria Crítica

### 23.1 Acoplamentos Desnecessários

| Verificação | Status | Notas |
|---|---|---|
| Planner depende de Executor? | ✅ OK | Apenas via Event Bus |
| Scheduler depende de UI? | ✅ OK | UI é cliente externo |
| Recovery depende de Patch Engine? | ⚠️ Risco | Necessário para rollback, mas pode ser via trait |
| Validator depende de Build Engine? | ⚠️ Risco | Necessário para build, mas pode ser via trait |
| Todos dependem de Event Bus? | ✅ OK | Ponto central aceitável |
| Todos dependem de Config Manager? | ✅ OK | Infraestrutura base |
| Memory depende de DB? | ✅ OK | Necessário para persistência |

**Recomendação**: Todos os acoplamentos são via traits. O Recovery Engine e Validator dependem de outros módulos via traits injetadas, não de implementações. Isso é aceitável.

### 23.2 Gargalos

| Gargalo | Severidade | Mitigação |
|---|---|---|
| Event Bus throughput | Alta | Batch processing, backpressure |
| LLM response time | Alta | Streaming, timeouts, cache |
| SQLite write contention | Média | WAL mode, batch writes |
| Memory pressure com muitos plugins | Média | Limite de plugins, isolate |
| Background indexing CPU | Média | Throttling, prioridade |
| Prompt building lento | Baixa | Cache de prompts |

### 23.3 Problemas de Concorrência

| Problema | Risco | Mitigação |
|---|---|---|
| Race condition no Scheduler | Alto | Mutex por tarefa, não global |
| Deadlock entre Recovery e Executor | Alto | Timelocks, hierarchy de locks |
| Concorrência no Event Bus | Média | Channel mpsc, sem shared state |
| Concurrent patches no mesmo arquivo | Alto | Serialização por arquivo |
| DB write contention | Média | WAL, batch writes |

### 23.4 Consumo de Memória

| Componente | RAM estimada | Otimização |
|---|---|---|
| Agent Engine core | ~50MB | — |
| Context Engine cache | ~100MB | LRU eviction |
| Semantic Search index | ~200MB | Quantização, mmap |
| Memory Manager | ~50MB | TTL, consolidação |
| Event Bus buffer | ~20MB | Buffer circular |
| Plugins | ~10MB/plugin | Isolamento, limite |
| **Total estimado** | **~500MB** | — |

Para projetos massivos (100K+ arquivos):
- Context Engine: ~500MB (lazy load)
- Semantic Search: ~1GB (sharding)
- **Total**: ~2GB (aceitável)

### 23.5 Possíveis Deadlocks

| Cenário | Risco | Mitigação |
|---|---|---|
| Recovery → Patch → Validation → Recovery | Alto | Timeout em cada etapa, cycle detection |
| Scheduler → Executor → Event Bus → Scheduler | Médio | Async handlers, não blocking |
| Memory → DB → Cache → Memory | Baixo | Hierarquia de locks |

**Regra**: Nenhum módulo pode bloquear aguardando resultado de outro módulo. Tudo deve ser async com timeout.

### 23.6 Pontos Únicos de Falha

| Ponto | Risco | Mitigação |
|---|---|---|
| Event Bus | Crítico | Restart automático, persistência |
| SQLite | Crítico | WAL, backup periódico |
| Llama Connector | Alto | Retry, fallback, modelo alternativo |
| Config Manager | Médio | Defaults seguros |
| Plugin Manager | Baixo | Desabilitar plugins com erro |

### 23.7 Melhorias Arquiteturais Sugeridas

1. **Circuit Breaker no Llama Connector**: Se modelo cai 3x, pausar por 30s
2. **Rate Limiting global**: Máximo de N requisições/minute ao LLM
3. **Dead Letter Queue**: Eventos não processados vão para DLQ
4. **Metrics export**: Métricas via Prometheus/OpenTelemetry
5. **Tracing distribuído**: Seguir request do UI ao LLM e volta
6. **Health checks**: Endpoint de health para monitoring
7. **Graceful shutdown**: Salvar estado antes de encerrar
8. **Configuration validation**: Validar config no startup, falhar cedo
9. **Feature flags**: Habilitar/desabilitar features sem deploy
10. **Canary deployments**: Testar novos plugins em produção

### 23.8 Resumo da Auditoria

| Categoria | Itens Verificados | Problemas Encontrados | Soluções Propostas |
|---|---|---|---|
| Acoplamentos | 7 | 2 menores | Traits injetadas |
| Gargalos | 6 | 6 | Todos mitigações definidas |
| Concorrência | 5 | 5 | Todos com estratégia |
| Memória | 7 componentes | 2 riscos | Eviction, limits |
| Deadlocks | 3 cenários | 3 riscos | Timeouts, hierarchy |
| Single points | 5 | 3 | Todos com mitigação |
| Melhorias | 10 | — | Backlog de melhorias |

**Veredicto**: A arquitetura está sólida. Os riscos identificados são gerenciáveis com as mitigações propostas. Nenhum problema crítico bloqueia a implementação.

---

## 24. Conclusão

### 24.1 Resumo do Agent Engine

O Agent Engine do LlamaDev é um sistema de orquestração robusto e escalável, composto por 15 módulos independentes comunicando-se via Event Bus.

### 24.2 Diferenciais vs Aider

1. **Controle determinístico**: Engine decide, LLM executa
2. **Recovery automático**: Ciclos de correção sem intervenção
3. **Pipeline de validação**: 5 etapas de qualidade
4. **Plugin system**: Extensível sem modificar core
5. **Modo headless**: Funciona sem UI
6. **Escalabilidade**: Adaptativo por tamanho de projeto
7. **Observabilidade**: Eventos + métricas + tracing

### 24.3 Próximos Passos

1. Implementar Event Bus (fundação)
2. Implementar módulos core (Executor, Context, Patch)
3. Implementar Recovery Engine
4. Implementar Scheduler
5. Implementar Planner
6. Integrar todos os módulos
7. Testes de carga e estresse
8. Otimização de performance
