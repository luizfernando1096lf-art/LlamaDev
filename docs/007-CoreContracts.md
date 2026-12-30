# LlamaDev — Core Contracts

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Implementado  
**Responsável:** Software Architect

---

## Sumário

1. Objetivo
2. Princípios de Comunicação
3. Mapa de Módulos
4. Contrato: Workspace
5. Contrato: Context Engine
6. Contrato: Prompt Engine
7. Contrato: Llama Connector
8. Contrato: Patch Engine
9. Contrato: Build Runner
10. Fluxo Completo
11. Regras de Comunicação
12. Invariantes Globais
13. Diagrama de Dependências
14. Revisão e Simplificações

---

## 1. Objetivo

### 1.1 Definição

Este documento especifica os **contratos de comunicação** entre os módulos centrais do LlamaDev. Cada contrato define o que um módulo recebe, o que entrega, com quem fala e com quem nunca deve falar.

### 1.2 Princípio Fundamental

**Módulos se comunicam por contrato, não por implementação.** Um módulo conhece apenas a interface do outro — nunca sua estrutura interna, algoritmos ou dependências.

### 1.3 Garantias dos Contratos

| Garantia | Descrição |
|---|---|
| Completude | Todo dado trafegado é documentado |
| Unicidade | Cada dado tem um único produtor e consumidores claros |
| Imutabilidade | Contratos não mudam sem versão |
| Testabilidade | Cada contrato pode ser testado isoladamente |
| Substitutibilidade | Implementação pode mudar sem alterar contrato |

---

## 2. Princípios de Comunicação

### 2.1 Regras Fundamentais

| # | Regra | Justificativa |
|---|---|---|
| C1 | Comunicação síncrona ou assíncrona, nunca ambos | Previsibilidade |
| C2 | Dados fluem para baixo na cadeia | Hierarquia clara |
| C3 | Nenhum módulo sobe na cadeia sem evento | Controle de fluxo |
| C4 | Contratos são imutáveis após definidos | Estabilidade |
| C5 | Cada dado tem um único produtor | Consistência |
| C6 | Módulos não compartilham estado | Isolamento |
| C7 | Erros são propagados, nunca escondidos | Transparência |
| C8 | Timeout é obrigatório em toda chamada | Tolerância a falhas |

### 2.2 Direção do Fluxo

```
Usuário
   │
   ▼ (input)
Workspace ──── Context Engine ──── Prompt Engine ──── Llama Connector
   │                  │                   │                    │
   │                  ▼                   ▼                    ▼
   │              (contexto)          (prompt)            (resposta)
   │                  │                   │                    │
   │                  └───────────────────┴────────────────────┘
   │                                      │
   ▼                                      ▼
Patch Engine ◄─────────────────────── Resposta do LLM
   │
   ▼
Build Runner
   │
   ▼ (output)
Usuário
```

### 2.3 Regra de Ouro

**Nenhum módulo pode pular etapas na cadeia.**

Exemplo errado:
```
Context Engine → Llama Connector (pula Prompt Engine)
```

Exemplo correto:
```
Context Engine → Prompt Engine → Llama Connector
```

---

## 3. Mapa de Módulos

### 3.1 Módulos Centrais

| Módulo | Camada | Função |
|---|---|---|
| Workspace | Infraestrutura | Acesso ao sistema de arquivos |
| Context Engine | Lógica | Seleção de contexto relevante |
| Prompt Engine | Lógica | Montagem de prompts |
| Llama Connector | Infraestrutura | Comunicação com o modelo |
| Patch Engine | Lógica | Aplicação de patches |
| Build Runner | Infraestrutura | Execução de builds |

### 3.2 Hierarquia de Dependência

```
Infraestrutura (base)
├── Workspace
├── Llama Connector
└── Build Runner

Lógica (meio)
├── Context Engine
├── Prompt Engine
└── Patch Engine

Orquestração (topo)
└── Agent Engine (não documentado neste contrato)
```

### 3.3 Regra de Camada

Módulos de **Lógica** dependem de módulos de **Infraestrutura**.

Módulos de **Infraestrutura** NÃO dependem de módulos de **Lógica**.

```
Lógica → Infraestrutura: OK
Infraestrutura → Lógica: PROIBIDO
```

---

## 4. Contrato: Workspace

### 4.1 Responsabilidade

Fornecer acesso seguro, controlado e auditado ao sistema de arquivos do projeto. É o único módulo que lê e escreve arquivos.

### 4.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `ProjectPath` | Caminho | Agent Engine | Abertura de projeto |
| `FilePath` | Caminho | Qualquer módulo | Leitura de arquivo |
| `FileContent` | Conteúdo | Patch Engine | Escrita de arquivo |
| `GlobPattern` | Padrão | Context Engine | Busca de arquivos |
| `SearchQuery` | Texto | Context Engine | Busca por conteúdo |
| `OperationType` | Enum | Qualquer módulo | Tipo de operação |

### 4.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `FileContent` | Conteúdo | Context Engine, Patch Engine | Após leitura |
| `FileMetadata` | Metadados | Context Engine | Após leitura |
| `FileList` | Lista | Context Engine | Após busca |
| `OperationResult` | Resultado | Qualquer módulo | Após operação |
| `Diff` | Mudança | Patch Engine | Após escrita |
| `FileChangedEvent` | Evento | Context Engine | Após detecção de mudança |

### 4.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Context Engine | Leitura, busca |
| Patch Engine | Escrita, backup, restauração |
| Build Runner | Leitura (apenas para paths de build) |
| Agent Engine | Abertura, configuração |

### 4.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Prompt Engine | Nunca lê arquivos |
| Llama Connector | Nunca acessa filesystem |
| Qualquer módulo de "Lógica" | Não depende de lógica de negócio |

### 4.6 Contrato Formal

```
WORKSPACE expõe:

ler_arquivo(path) → FileContent | Erro
escrever_arquivo(path, content) → OperationResult | Erro
criar_arquivo(path, content) → OperationResult | Erro
excluir_arquivo(path) → OperationResult | Erro
renomear_arquivo(old, new) → OperationResult | Erro
buscar_arquivos(pattern) → FileList | Erro
buscar_conteudo(query) → FileList | Erro
obter_metadata(path) → FileMetadata | Erro
validar_path(path) → bool
```

---

## 5. Contrato: Context Engine

### 5.1 Responsabilidade

Selecionar o menor conjunto de informação relevante para a tarefa atual. Nunca monta prompts — apenas fornece contexto.

### 5.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `Task` | Tarefa | Agent Engine | Início de operação |
| `UserMessage` | Texto | Agent Engine | Mensagem do usuário |
| `SessionContext` | Sessão | Agent Engine | Estado atual |
| `FileContent` | Conteúdo | Workspace | Leitura de arquivo |
| `FileMetadata` | Metadados | Workspace | Informações do arquivo |
| `MemoryEntries` | Memórias | Memory Engine | Contexto anterior |
| `ProjectIndex` | Índice | Project Indexer | Símbolos e dependências |

### 5.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `Context` | Contexto completo | Prompt Engine | Após seleção |
| `FileContext[]` | Arquivos | Prompt Engine | Arquivos selecionados |
| `DiffContext[]` | Diffs | Prompt Engine | Diffs recentes |
| `MemoryContext[]` | Memória | Prompt Engine | Memórias relevantes |
| `SelectionReport` | Relatório | Agent Engine | Metadados da seleção |

### 5.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Workspace | Leitura de arquivos, metadados |
| Memory Engine | Recuperação de memória |
| Project Indexer | Busca de símbolos |
| Semantic Search | Busca semântica |

### 5.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Prompt Engine | Não monta prompts |
| Llama Connector | Não conversa com o modelo |
| Patch Engine | Não aplica patches |
| Build Runner | Não compila código |

### 5.6 Contrato Formal

```
CONTEXT ENGINE expõe:

selecionar_contexto(task, session) → Context | Erro
selecionar_arquivos(query, project) → FileContext[] | Erro
extrair_trecho(file, query) → FileSection | Erro
coletar_diffs(session) → DiffContext[] | Erro
invalidar_cache(file_path) → void
```

---

## 6. Contrato: Prompt Engine

### 6.1 Responsabilidade

Montar prompts completos, otimizados e validados para envio ao modelo. Nunca lê arquivos — recebe tudo pronto do Context Engine.

### 6.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `Context` | Contexto | Context Engine | Após seleção |
| `FileContext[]` | Arquivos | Context Engine | Arquivos selecionados |
| `DiffContext[]` | Diffs | Context Engine | Diffs recentes |
| `MemoryContext[]` | Memória | Context Engine | Memórias relevantes |
| `Session` | Sessão | Agent Engine | Histórico |
| `PromptMode` | Modo | Agent Engine | Tipo de operação |
| `ModelCapabilities` | Capabilities | Model Manager | Limites do modelo |

### 6.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `Prompt` | Prompt completo | Llama Connector | Após montagem |
| `TokenReport` | Relatório | Agent Engine | Uso de tokens |
| `CompressionLog` | Log | Agent Engine | O que foi comprimido |

### 6.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Memory Engine | Recuperação de memória |
| Model Manager | Consulta de capabilities |
| Token Counter | Estimativa de tokens |

### 6.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Workspace | Nunca lê arquivos |
| Llama Connector | Não envia prompts |
| Patch Engine | Não aplica patches |
| Build Runner | Não compila código |
| Context Engine | Não seleciona contexto (recebe pronto) |

### 6.6 Contrato Formal

```
PROMPT ENGINE expõe:

montar_prompt(context, session, mode) → Prompt | Erro
estimar_tokens(prompt) → TokenCount
comprimir_prompt(prompt, budget) → Prompt | Erro
validar_prompt(prompt) → ValidationResult
```

---

## 7. Contrato: Llama Connector

### 7.1 Responsabilidade

Gerenciar toda comunicação com o modelo de linguagem via API OpenAI-compatível. É o único módulo que conversa com o LLM.

### 7.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `Prompt` | Prompt completo | Prompt Engine | Para enviar ao modelo |
| `ModelConfig` | Configuração | Model Manager | Modelo a usar |
| `StreamConfig` | Configuração | Agent Engine | Parâmetros de streaming |
| `CancellationSignal` | Sinal | Agent Engine | Para cancelar geração |

### 7.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `RawResponse` | Resposta completa | Patch Engine | Após geração completa |
| `StreamChunk` | Chunk parcial | Agent Engine | Durante streaming |
| `TokenUsage` | Uso de tokens | Agent Engine | Após resposta |
| `ModelInfo` | Info do modelo | Model Manager | Após consulta |
| `ConnectionStatus` | Status | Agent Engine | Estado da conexão |

### 7.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Model Manager | Consulta de modelo, capabilities |
| Config Manager | Configuração de endpoint |

### 7.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Workspace | Nunca acessa filesystem |
| Context Engine | Não seleciona contexto |
| Prompt Engine | Não monta prompts |
| Patch Engine | Não aplica patches |
| Build Runner | Não compila código |

### 7.6 Contrato Formal

```
LLAMA CONNECTOR expõe:

enviar_prompt(prompt, config) → RawResponse | Erro
enviar_streaming(prompt, config) → Stream | Erro
cancelar_geracao(execution_id) → void
verificar_conexao() → ConnectionStatus
listar_modelos() → ModelInfo[] | Erro
obter_info_modelo(model_id) → ModelInfo | Erro
```

---

## 8. Contrato: Patch Engine

### 8.1 Responsabilidade

Extrair, validar e aplicar patches no código fonte. É o único módulo que modifica arquivos de código (via Workspace).

### 8.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `RawResponse` | Resposta do LLM | Llama Connector | Após geração |
| `FileContent` | Conteúdo atual | Workspace | Para validação |
| `FileMetadata` | Metadados | Workspace | Para validação |
| `PatchConfig` | Configuração | Agent Engine | Regras de patch |

### 8.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `PatchResult` | Resultado | Agent Engine | Após aplicação |
| `AppliedPatch[]` | Patches OK | Agent Engine | Patches aplicados |
| `FailedPatch[]` | Patches falha | Agent Engine | Patches que falharam |
| `Diff` | Mudança | Agent Engine | Para visualização |
| `BackupId` | ID do backup | Agent Engine | Para undo |

### 8.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Workspace | Leitura, escrita, backup, restauração |
| Tree-sitter | Validação de AST |

### 8.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Context Engine | Não seleciona contexto |
| Prompt Engine | Não monta prompts |
| Llama Connector | Não conversa com o modelo |
| Build Runner | Não compila código |

### 8.6 Contrato Formal

```
PATCH ENGINE expõe:

parsear_patches(raw_response) → Patch[] | Erro
validar_patches(patches, files) → ValidatedPatch[] | Erro
aplicar_patches(patches) → PatchResult | Erro
reverter_patch(patch_id) → RevertResult | Erro
reverter_todos(session_id) → RevertResult | Erro
gerar_diff(result) → Diff
```

---

## 9. Contrato: Build Runner

### 9.1 Responsabilidade

Executar compilações, testes e其他 ferramentas de build. Nunca modifica código — apenas compila e reporta erros.

### 9.2 O que Recebe

| Dado | Tipo | De quem | Quando |
|---|---|---|---|
| `ProjectPath` | Caminho | Agent Engine | Projeto a compilar |
| `BuildConfig` | Configuração | Agent Engine | Comando de build |
| `FileContent` | Código | Workspace | Para compilação |

### 9.3 O que Entrega

| Dado | Tipo | Para quem | Quando |
|---|---|---|---|
| `BuildResult` | Resultado | Agent Engine | Após build |
| `BuildError[]` | Erros | Recovery Engine | Erros de compilação |
| `TestResult` | Testes | Agent Engine | Resultado de testes |
| `BuildOutput` | Output completo | Agent Engine | Log de build |

### 9.4 Com quem Pode Chamar

| Módulo | Operação |
|---|---|
| Workspace | Leitura (apenas para verificar paths) |
| Terminal Runner | Execução de comandos |

### 9.5 Com quem NUNCA Deve Conhecer

| Módulo | Justificativa |
|---|---|
| Context Engine | Não seleciona contexto |
| Prompt Engine | Não monta prompts |
| Llama Connector | Não conversa com o modelo |
| Patch Engine | Não aplica patches |

### 9.6 Contrato Formal

```
BUILD RUNNER expõe:

detectar_build_system(project) → BuildSystem | None
executar_build(project, config) → BuildResult | Erro
executar_testes(project, config) → TestResult | Erro
executar_comando(command) → CommandResult | Erro
cancelar_build() → void
```

---

## 10. Fluxo Completo

### 10.1 Fluxo Principal

```
┌─────────────────────────────────────────────────────────────────┐
│                    FLUXO COMPLETO                                │
│                                                                  │
│  USUÁRIO                                                        │
│    │                                                            │
│    │ "Corrija o bug em auth/login.rs"                           │
│    │                                                            │
│    ▼                                                            │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ WORKSPACE                                                 │   │
│    │                                                          │   │
│    │ 1. Validar projeto aberto                                │   │
│    │ 2. Validar path do arquivo                               │   │
│    │ 3. Ler conteúdo do arquivo                               │   │
│    │ 4. Retornar FileContent + FileMetadata                   │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           ▼                                      │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ CONTEXT ENGINE                                             │   │
│    │                                                          │   │
│    │ 1. Receber: Task + UserMessage + FileContent             │   │
│    │ 2. Analisar intenção: "corrigir bug em login.rs"         │   │
│    │ 3. Buscar arquivos relacionados:                         │   │
│    │    - auth/login.rs (principal)                           │   │
│    │    - auth/token.rs (dependência)                         │   │
│    │    - auth/middleware.rs (relacionado)                     │   │
│    │ 4. Extrair trechos relevantes                            │   │
│    │ 5. Coletar diffs da sessão                               │   │
│    │ 6. Recuperar memória: "login usa JWT"                    │   │
│    │ 7. Montar Context                                        │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           │ Context {                            │
│                           │   files: [...],                     │
│                           │   diffs: [...],                     │
│                           │   memory: [...]                     │
│                           │ }                                   │
│                           ▼                                      │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ PROMPT ENGINE                                              │   │
│    │                                                          │   │
│    │ 1. Receber: Context + Session + PromptMode               │   │
│    │ 2. Carregar template: fix_system.md                      │   │
│    │ 3. Montar system prompt                                  │   │
│    │ 4. Formatar arquivos do contexto                         │   │
│    │ 5. Formatar diffs recentes                               │   │
│    │ 6. Incluir memória                                       │   │
│    │ 7. Formatar histórico                                    │   │
│    │ 8. Adicionar mensagem do usuário                         │   │
│    │ 9. Estimar tokens                                        │   │
│    │ 10. Validar budget                                       │   │
│    │ 11. Comprimir se necessário                              │   │
│    │ 12. Retornar Prompt                                      │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           │ Prompt {                             │
│                           │   system: "...",                    │
│                           │   context: [...],                   │
│                           │   history: [...],                   │
│                           │   user_message: "...",              │
│                           │   tokens: 2500                      │
│                           │ }                                   │
│                           ▼                                      │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ LLAMA CONNECTOR                                            │   │
│    │                                                          │   │
│    │ 1. Receber: Prompt + ModelConfig                         │   │
│    │ 2. Verificar conexão com llama.cpp                       │   │
│    │ 3. Montar request HTTP                                   │   │
│    │ 4. Enviar POST /v1/chat/completions                      │   │
│    │ 5. Receber stream de chunks                              │   │
│    │ 6. Acumular tokens                                       │   │
│    │ 7. Verificar timeout                                     │   │
│    │ 8. Verificar cancelamento                                │   │
│    │ 9. Parsear resposta completa                             │   │
│    │ 10. Retornar RawResponse                                 │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           │ RawResponse {                        │
│                           │   content: "```patch\n...",         │
│                           │   tokens_used: 850,                 │
│                           │   model: "qwen-coder-7b"            │
│                           │ }                                   │
│                           ▼                                      │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ PATCH ENGINE                                               │   │
│    │                                                          │   │
│    │ 1. Receber: RawResponse                                  │   │
│    │ 2. Parsear blocos de patch                               │   │
│    │ 3. Extrair: file_path, search, replace                   │   │
│    │ 4. Ler conteúdo atual via Workspace                      │   │
│    │ 5. Verificar search encontrado                           │   │
│    │ 6. Criar backup via Workspace                            │   │
│    │ 7. Aplicar patch via Workspace                           │   │
│    │ 8. Validar AST via Tree-sitter                           │   │
│    │ 9. Se AST OK: sucesso                                    │   │
│    │ 10. Se AST falhou: rollback via Workspace                │   │
│    │ 11. Retornar PatchResult                                 │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           │ PatchResult {                        │
│                           │   status: FullyApplied,             │
│                           │   applied: [AppliedPatch {...}],    │
│                           │   backup_id: "bk_001"               │
│                           │ }                                   │
│                           ▼                                      │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ BUILD RUNNER                                               │   │
│    │                                                          │   │
│    │ 1. Receber: ProjectPath + BuildConfig                    │   │
│    │ 2. Detectar build system (cargo, tsc, etc.)              │   │
│    │ 3. Executar comando de build                             │   │
│    │ 4. Capturar stdout/stderr                                │   │
│    │ 5. Parsear erros                                         │   │
│    │ 6. Se sucesso: retornar BuildResult { success: true }    │   │
│    │ 7. Se falha: retornar BuildResult { errors: [...] }      │   │
│    └──────────────────────┬─────────────────────────────────┘   │
│                           │                                      │
│                           │ BuildResult {                        │
│                           │   success: true,                    │
│                           │   duration_ms: 12000,               │
│                           │   errors: []                        │
│                           │ }                                   │
│                           ▼                                      │
│  USUÁRIO                                                        │
│    │                                                            │
│    │ "Patch aplicado com sucesso. Build OK."                   │
│    │                                                            │
└─────────────────────────────────────────────────────────────────┘
```

### 10.2 Fluxo de Erro (Build Falhou)

```
BUILD RUNNER
    │
    │ BuildResult { success: false, errors: [...] }
    │
    ▼
AGENT ENGINE
    │
    │ "Build falhou. Erros: [error in auth/login.rs:42]"
    │
    ▼
CONTEXT ENGINE
    │
    │ Seleciona: auth/login.rs + erros de build
    │
    ▼
PROMPT ENGINE
    │
    │ Monta prompt com contexto de erro
    │
    ▼
LLAMA CONNECTOR
    │
    │ Envia para modelo
    │
    ▼
PATCH ENGINE
    │
    │ Aplica correção
    │
    ▼
BUILD RUNNER
    │
    │ Build OK
    │
    ▼
USUÁRIO
    │
    │ "Correção aplicada. Build OK."
```

### 10.3 Fluxo de Undo

```
USUÁRIO
    │
    │ "Desfaça o último patch"
    │
    ▼
PATCH ENGINE
    │
    │ 1. Buscar backup_id do último patch
    │ 2. Ler backup via Workspace
    │ 3. Restaurar via Workspace
    │ 4. Validar AST
    │
    ▼
USUÁRIO
    │
    │ "Patch desfeito."
```

---

## 11. Regras de Comunicação

### 11.1 Regras Absolutas

| # | Regra | Exceção |
|---|---|---|
| R1 | Apenas Workspace acessa filesystem | Nenhuma |
| R2 | Apenas Llama Connector conversa com LLM | Nenhuma |
| R3 | Apenas Patch Engine modifica código | Nenhuma |
| R4 | Context Engine nunca cria prompts | Nenhuma |
| R5 | Prompt Engine nunca lê arquivos | Nenhuma |
| R6 | Build Runner nunca modifica código | Nenhuma |
| R7 | Nenhum módulo pula etapas na cadeia | Nenhuma |
| R8 | Todo módulo valida seu input | Nenhuma |
| R9 | Todo erro é propagado | Nenhuma |
| R10 | Timeout é obrigatório | Nenhuma |

### 11.2 Regras de Dados

| # | Regra | Justificativa |
|---|---|---|
| D1 | Dados são imutáveis após produção | Consistência |
| D2 | Cada dado tem um único produtor | Rastreabilidade |
| D3 | Dados são validados no receptor | Defesa em profundidade |
| D4 | Dados grandes usam referência, não cópia | Performance |
| D5 | Metadados acompanham dados | Contexto |

### 11.3 Regras de Erro

| # | Regra | Justificativa |
|---|---|---|
| E1 | Erros são propagados, nunca engolidos | Transparência |
| E2 | Erros têm contexto (módulo, operação, input) | Debugabilidade |
| E3 | Erros fatais param a cadeia | Segurança |
| E4 | Erros recuperáveis permitem retry | Resiliência |
| E5 | Erros de I/O têm timeout | Tolerância a falhas |

### 11.4 Regras de Performance

| # | Regra | Justificativa |
|---|---|---|
| P1 | Leituras usam cache | Performance |
| P2 | Escritas são atômicas | Consistência |
| P3 | Operações grandes usam streaming | Memória |
| P4 | Operações longas têm timeout | UX |
| P5 | Background tasks não bloqueiam UI | Responsividade |

---

## 12. Invariantes Globais

### 12.1 Invariantes de Estado

| # | Invariante | Verificação |
|---|---|---|
| I1 | Workspace é o único writer de arquivos | Auditoria |
| I2 | Llama Connector é o único communicating com LLM | Auditoria |
| I3 | Patch Engine sempre cria backup antes de escrever | Verificação |
| I4 | Nenhum arquivo é modificado sem AST validation | Verificação |
| I5 | Todo prompt tem response budget > 0 | Validação |

### 12.1 Invariantes de Comunicação

| # | Invariante | Verificação |
|---|---|---|
| I6 | Nenhum módulo chama módulo proibido | Auditoria estática |
| I7 | Toda chamada tem timeout | Validação |
| I8 | Todo resultado é validado no receptor | Defesa |
| I9 | Nenhum dado é perdido entre módulos | Rastreabilidade |
| I10 | Cada operação é idempotente quando possível | Testabilidade |

### 12.2 Invariantes de Dados

| # | Invariante | Verificação |
|---|---|---|
| I11 | FileContent é UTF-8 válido | Validação |
| I12 | FilePath é caminho válido | Validação |
| I13 | TokenCount ≥ 0 | Validação |
| I14 | Patch search está no arquivo | Validação |
| I15 | Backup existe antes de rollback | Verificação |

---

## 13. Diagrama de Dependências

### 13.1 Dependências Permitidas

```
┌─────────────────────────────────────────────────────────────────┐
│                    DEPENDÊNCIAS PERMITIDAS                        │
│                                                                  │
│  Context Engine ───────→ Workspace (leitura)                    │
│  Context Engine ───────→ Memory Engine (leitura)                │
│  Context Engine ───────→ Project Indexer (leitura)              │
│  Context Engine ───────→ Semantic Search (busca)                │
│                                                                  │
│  Prompt Engine ────────→ Memory Engine (leitura)                │
│  Prompt Engine ────────→ Model Manager (capabilities)           │
│  Prompt Engine ────────→ Token Counter (estimativa)             │
│                                                                  │
│  Llama Connector ──────→ Model Manager (info)                   │
│  Llama Connector ──────→ Config Manager (endpoint)              │
│                                                                  │
│  Patch Engine ─────────→ Workspace (leitura/escrita)            │
│  Patch Engine ─────────→ Tree-sitter (validação)                │
│                                                                  │
│  Build Runner ─────────→ Workspace (leitura)                    │
│  Build Runner ─────────→ Terminal Runner (execução)             │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 13.2 Dependências Proibidas

```
┌─────────────────────────────────────────────────────────────────┐
│                    DEPENDÊNCIAS PROIBIDAS                        │
│                                                                  │
│  Context Engine ───────╳ Prompt Engine                          │
│  Context Engine ───────╳ Llama Connector                        │
│  Context Engine ───────╳ Patch Engine                           │
│  Context Engine ───────╳ Build Runner                           │
│                                                                  │
│  Prompt Engine ────────╳ Context Engine                         │
│  Prompt Engine ────────╳ Llama Connector                        │
│  Prompt Engine ────────╳ Patch Engine                           │
│  Prompt Engine ────────╳ Build Runner                           │
│  Prompt Engine ────────╳ Workspace                              │
│                                                                  │
│  Llama Connector ──────╳ Context Engine                         │
│  Llama Connector ──────╳ Prompt Engine                          │
│  Llama Connector ──────╳ Patch Engine                           │
│  Llama Connector ──────╳ Build Runner                           │
│  Llama Connector ──────╳ Workspace                              │
│                                                                  │
│  Patch Engine ─────────╳ Context Engine                         │
│  Patch Engine ─────────╳ Prompt Engine                          │
│  Patch Engine ─────────╳ Llama Connector                        │
│  Patch Engine ─────────╳ Build Runner                           │
│                                                                  │
│  Build Runner ─────────╳ Context Engine                         │
│  Build Runner ─────────╳ Prompt Engine                          │
│  Build Runner ─────────╳ Llama Connector                        │
│  Build Runner ─────────╳ Patch Engine                           │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 13.3 Matriz de Comunicação

| De \ Para | Workspace | Context | Prompt | Llama | Patch | Build |
|---|---|---|---|---|---|---|
| **Workspace** | — | — | — | — | R/W | R |
| **Context** | R | — | — | — | — | — |
| **Prompt** | — | — | — | — | — | — |
| **Llama** | — | — | — | — | — | — |
| **Patch** | R/W | — | — | — | — | — |
| **Build** | R | — | — | — | — | — |

**Legenda:** R = Leitura, W = Escrita, — = Sem comunicação direta

---

## 14. Revisão e Simplificações

### 14.1 Acoplamentos Identificados

| Acoplamento | Módulos | Tipo | Avaliação |
|---|---|---|---|
| Context → Workspace | Leitura | Necessário | ✅ Aceitável |
| Patch → Workspace | Leitura/Escrita | Necessário | ✅ Aceitável |
| Build → Workspace | Leitura | Necessário | ✅ Aceitável |
| Context → Memory | Leitura | Necessário | ✅ Aceitável |
| Prompt → Memory | Leitura | Necessário | ✅ Aceitável |
| Llama → Model Manager | Leitura | Necessário | ✅ Aceitável |

### 14.2 Acoplamentos Desnecessários (Nenhum Encontrado)

Todos os acoplamentos existentes são necessários e justificáveis. Não há acoplamentos circulares ou desnecessários.

### 14.3 Possíveis Simplificações

#### S1: Unificar Cache

**Situação atual:** Cada módulo tem seu cache.

**Proposta:** Cache compartilhado via Workspace.

**Trade-off:**
- Prós: Menos memória, invalidação centralizada
- Contras: Workspace vira bottleneck, menos flexibilidade

**Recomendação:** Manter caches separados. O overhead é mínimo e o isolamento vale a pena.

#### S2: Fundir Context + Prompt

**Situação atual:** Dois módulos separados.

**Proposta:** Um único módulo "ContextBuilder".

**Trade-off:**
- Prós: Menos módulos, menos comunicação
- Contras: Viola SRP, harder to test, harder to swap

**Recomendação:** Manter separados. A separação permite trocar qualquer um independentemente.

#### S3: Build Runner como Plugin

**Situação atual:** Módulo central.

**Proposta:** Build Runner como plugin do Patch Engine.

**Trade-off:**
- Prós: Menos módulos centrais
- Contras: Patch Engine fica mais complexo, harder to test

**Recomendação:** Manter separado. Build é operação distinta de patch.

### 14.4 Análise de Risco

| Risco | Probabilidade | Impacto | Mitigação |
|---|---|---|---|
| Contrato quebrado entre versões | Média | Alto | Versionamento de contratos |
| Bottleneck no Workspace | Baixa | Alto | Cache agressivo, async I/O |
| Timeout no Llama Connector | Alta | Médio | Retry, fallback |
| Rollback falha no Patch Engine | Baixa | Crítico | Backup redundante |
| Build system não suportado | Média | Médio | Plugin system |

### 14.5 Verificação Final

| Verificação | Status |
|---|---|
| Todos os módulos têm contratos definidos | ✅ |
| Nenhum módulo pula etapas na cadeia | ✅ |
| Nenhuma dependência proibida existe | ✅ |
| Todo erro é propagado | ✅ |
| Todo timeout é definido | ✅ |
| Backup é obrigatório antes de escrita | ✅ |
| AST validation é obrigatória pós-patch | ✅ |
| Nenhum módulo compartilha estado | ✅ |
| Contratos são versionados | ✅ Pendente |
| Testes de contrato são possíveis | ✅ |

### 14.6 Conclusão

A arquitetura de contratos está **consistente e bem definida**. Os 6 módulos centrais têm responsabilidades claras, comunicação unidirecional e sem acoplamentos circulares.

**Pontos fortes:**
- Separação clara de responsabilidades
- Regras de comunicação absolutas
- Invariantes globais definidos
- Matriz de comunicação completa

**Áreas de melhoria:**
- Versionamento de contratos (pendente)
- Contratos formais com tipos (pendente)
- Testes de compatibilidade entre versões (pendente)

---

**Fim do documento 007-CoreContracts.md**
