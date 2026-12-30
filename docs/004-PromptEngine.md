# LlamaDev — Prompt Engine

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Implementado  
**Módulo:** Prompt Engine  
**Responsável:** Software Architect

---

## Sumário

1. Objetivo
2. Responsabilidades
3. Entradas
4. Saídas
5. Fluxo de Montagem do Prompt
6. Estrutura Padrão de um Prompt
7. Informações Obrigatórias
8. Informações que Nunca Devem ser Enviadas
9. Como Reduzir o Número de Tokens
10. Como Reutilizar Contexto Anterior
11. Como Separar Instruções do Usuário do Contexto do Projeto
12. Como Lidar com Projetos Grandes
13. Como Lidar com Modelos com Pouco Contexto
14. Boas Práticas
15. Possíveis Melhorias Futuras
16. Template Padrão do LlamaDev

---

## 1. Objetivo

### 1.1 Definição

O Prompt Engine é o módulo responsável por **montar todas as requisições enviadas ao LLM**, transformando contexto bruto em prompts estruturados, compactos e previsíveis.

### 1.2 Princípio Fundamental

**Todo prompt deve ser idempotente e determinístico.** Dada a mesma entrada, o Prompt Engine deve gerar exatamente a mesma saída. Isso permite:
- Debug previsível
- Cache eficiente
- Testes confiáveis
- Comparação de resultados

### 1.3 Conquistas

| Conquista | Descrição |
|---|---|
| Pequenos | Menos tokens que prompts manuais |
| Previsíveis | Mesma entrada = mesmo prompt |
| Reutilizáveis | Componentes compartilhados entre modos |
| Adaptativos | Ajustam-se ao tamanho do modelo |
| Auditáveis | Cada decisão de montagem é rastreável |

---

## 2. Responsabilidades

### 2.1 Responsabilidades Principais

| ID | Responsabilidade | Prioridade |
|---|---|---|
| R1 | Montar system prompt por modo | P0 |
| R2 | Formatar contexto do projeto (arquivos, trechos) | P0 |
| R3 | Formatar histórico de conversa | P0 |
| R4 | Incluir memória relevante | P1 |
| R5 | Estimar tokens antes de enviar | P0 |
| R6 | Comprimir prompt se exceder budget | P0 |
| R7 | Garantir que resposta cabe no budget restante | P0 |
| R8 | Inserir instruções de formato de patch | P0 |
| R9 | Adaptar prompt ao modo de operação | P1 |
| R10 | Validar integridade do prompt final | P1 |

### 2.2 Responsabilidades que NÃO são do Prompt Engine

| Responsabilidade | Módulo Responsável |
|---|---|
| Selecionar arquivos relevantes | Context Engine |
| Enviar ao LLM | Executor |
| Montar system prompt (template) | Config Manager (templates) |
| Estimar tokens (implementação) | Token Counter (utility) |
| Comprimir contexto | Context Engine |

---

## 3. Entradas

### 3.1 Entradas Primárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `Context` | Struct | Arquivos selecionados, diffs, memória |
| `Session` | Struct | Histórico de mensagens da sessão |
| `Task` | Struct | Tarefa atual com descrição |
| `PromptMode` | Enum | Modo: chat, plan, fix, code, review |

### 3.2 Entradas Secundárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `ModelCapabilities` | Struct | Context length, features suportadas |
| `ProjectMetadata` | Struct | Linguagens, framework, convenções |
| `UserPreferences` | Struct | Estilo de resposta, formato preferido |
| `PatchFormat` | Struct | Formato de patch esperado pelo modelo |

### 3.3 Entradas Derivadas

| Entrada | Origem | Descrição |
|---|---|---|
| `TokenBudget` | Calculator | Budget total e distribuição |
| `SystemPromptTemplate` | Config | Template base por modo |
| `ConversationSummary` | Memory | Resumo de sessões anteriores |

---

## 4. Saídas

### 4.1 Saída Primária

```rust
struct Prompt {
    // System prompt (instruções fixas)
    system: String,
    
    // Mensagens de contexto (arquivos, diffs, memória)
    context_messages: Vec<ContextMessage>,
    
    // Histórico de conversa
    history: Vec<ConversationMessage>,
    
    // Mensagem do usuário (atual)
    user_message: String,
    
    // Total de tokens estimados
    estimated_tokens: TokenCount,
    
    // Budget restante para resposta
    response_budget: TokenCount,
    
    // Metadata da montagem
    metadata: PromptMetadata,
}

struct PromptMetadata {
    mode: PromptMode,
    files_included: usize,
    sections_included: usize,
    history_turns: usize,
    memory_entries: usize,
    compression_applied: bool,
    build_time_ms: u64,
}
```

### 4.2 Saídas Secundárias

| Saída | Tipo | Descrição |
|---|---|---|
| `TokenReport` | Struct | Detalhamento de tokens por componente |
| `PromptDebug` | Struct | Log de decisões de montagem |
| `CompressionLog` | Struct | O que foi comprimido e por quê |

---

## 5. Fluxo de Montagem do Prompt

### 5.1 Visão Geral

```
┌─────────────────────────────────────────────────────────────────┐
│              FLUXO DE MONTAGEM DO PROMPT                         │
│                                                                  │
│  Input: Context + Session + Task + Mode                          │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Carregar Template   │  Selecionar template base     │
│  │ (Load Template)              │  do modo atual                │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Montar System       │  Preencher template com:      │
│  │ Prompt                       │  - Regras de formato          │
│  │ (Build System Prompt)        │  - Instruções de patch        │
│  │                              │  - Restrições                 │
│  │                              │  - Convenções do projeto      │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 3: Formatar Contexto   │  Para cada arquivo:           │
│  │ (Format Context)             │  - Header com path            │
│  │                              │  - Trecho relevante           │
│  │                              │  - Metadata (linguagem, etc)  │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 4: Formatar Diffs      │  Diffs da sessão:            │
│  │ (Format Diffs)               │  - Últimos 3-5 diffs         │
│  │                              │  - Resumo se muitos           │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 5: Incluir Memória     │  Memória relevante:          │
│  │ (Include Memory)             │  - Decisões do projeto        │
│  │                              │  - Padrões de código          │
│  │                              │  - Preferências do usuário    │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 6: Formatar Histórico  │  Últimas N mensagens:        │
│  │ (Format History)             │  - Mensagens relevantes       │
│  │                              │  - Resumo de antigas          │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 7: Montar User Message │  Mensagem do usuário:        │
│  │ (Build User Message)         │  - Texto original             │
│  │                              │  - Instruções adicionais      │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 8: Estimar Tokens      │  Contar tokens:              │
│  │ (Estimate Tokens)            │  - System prompt              │
│  │                              │  - Contexto                   │
│  │                              │  - Histórico                  │
│  │                              │  - User message               │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 9: Validar Budget      │  Verificar:                  │
│  │ (Validate Budget)            │  - Total ≤ context_length     │
│  │                              │  - Response reserve ≥ mínimo  │
│  │                              │  - Se não: comprimir          │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 10: Comprimir          │  Se exceder budget:          │
│  │ (Compress if needed)         │  - Remover menos relevante   │
│  │                              │  - Resumir histórico antigo   │
│  │                              │  - Truncar arquivos grandes   │
│  │                              │  - Re-estimar tokens         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  Output: Prompt pronto para Executor                            │
└─────────────────────────────────────────────────────────────────┘
```

### 5.2 Detalhamento de Cada Passo

#### Passo 1: Carregar Template

O Prompt Engine mantém templates base por modo:

| Modo | Template | Uso |
|---|---|---|
| `chat` | chat_system.md | Conversa geral |
| `plan` | plan_system.md | Planejamento de tarefas |
| `fix` | fix_system.md | Correção de erros |
| `code` | code_system.md | Geração de código |
| `review` | review_system.md | Revisão de código |

O template é carregado do Config Manager e cacheado.

#### Passo 2: Montar System Prompt

O system prompt é composto por camadas:

```
[Camada 1: Identidade]
Você é LlamaDev, um assistente de desenvolvimento de software.

[Camada 2: Modo]
Modo atual: {mode}
{mode_specific_instructions}

[Camada 3: Regras de Formato]
{format_rules}

[Camada 4: Restrições]
{restrictions}

[Camada 5: Convenções do Projeto]
{project_conventions}
```

#### Passo 3: Formatar Contexto

Cada arquivo é formatado como:

```
=== {file_path} ({language}) ===
Relevância: {score}/10
{section_content}
=== FIM {file_path} ===
```

**Regras de formatação:**
- Headers claros com path e linguagem
- Separação visual entre arquivos
- Indentação preservada
- Truncamento visível quando aplicado

#### Passo 4: Formatar Diffs

```
=== Mudanças Recentes ===
Arquivo: {path}
{diff_content}
--- Fim da mudança ---
```

**Regras:**
- Incluir últimos 3-5 diffs
- Se mais de 5: resumir os mais antigos
- Formato unificado (não side-by-side)

#### Passo 5: Incluir Memória

```
=== Memória do Projeto ===
{memory_entry_1}
{memory_entry_2}
--- Fim da memória ---
```

**Regras:**
- Máximo 3 entradas
- Apenas memórias com score > 0.7
- Formato compacto (uma linha por entry)

#### Passo 6: Formatar Histórico

```
[Histórico da Conversa]
Usuário: {message_1}
Assistente: {message_2}
Usuário: {message_3}
...
```

**Regras:**
- Últimas 5-10 mensagens
- Mensagens antigas → resumo de 1 linha
- Mensagens muito longas → truncar com "..."
- Nunca incluir system messages do histórico

#### Passo 7: Montar User Message

A mensagem do usuário é enviada como está, com instruções adicionais quando necessário:

```
{user_message}

{additional_instructions_if_needed}
```

#### Passo 8: Estimar Tokens

```
total = system_tokens + context_tokens + history_tokens + user_tokens
response_budget = model_context_length - total
```

#### Passo 9: Validar Budget

```
se response_budget < MIN_RESPONSE_TOKENS:
    comprimir()
se total > model_context_length:
    comprimir_ate_caber()
```

#### Passo 10: Comprimir

```
comprimir():
    1. Remover diffs mais antigos
    2. Resumir mensagens antigas do histórico
    3. Reduzir arquivos de menor score
    4. Truncar arquivos grandes
    5. Re-estimar tokens
    6. Repetir se necessário
```

---

## 6. Estrutura Padrão de um Prompt

### 6.1 Anatomia Completa

```
┌─────────────────────────────────────────────────────────────┐
│                    SYSTEM PROMPT                              │
│                                                              │
│  [Identidade]                                               │
│  [Modo + Instruções do Modo]                                │
│  [Regras de Formato]                                        │
│  [Instruções de Patch]                                      │
│  [Restrições]                                               │
│  [Convenções do Projeto]                                    │
│                                                              │
├─────────────────────────────────────────────────────────────┤
│                    CONTEXT MESSAGES                          │
│                                                              │
│  [Arquivo 1: path + trecho]                                 │
│  [Arquivo 2: path + trecho]                                 │
│  [Arquivo N: path + trecho]                                 │
│  [Diffs recentes]                                           │
│  [Memória do projeto]                                       │
│                                                              │
├─────────────────────────────────────────────────────────────┤
│                    CONVERSATION HISTORY                      │
│                                                              │
│  [Mensagem -2: resumo]                                      │
│  [Mensagem -1: completa]                                    │
│  [Mensagem atual: completa]                                 │
│                                                              │
├─────────────────────────────────────────────────────────────┤
│                    USER MESSAGE                              │
│                                                              │
│  [Mensagem do usuário]                                      │
│  [Instruções adicionais (se houver)]                        │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### 6.2 Ordem de Prioridade

A ordem dos elementos importa para o modelo:

1. **System prompt** — Mais importante, definido primeiro
2. **Arquivos relevantes** — Código a ser modificado
3. **Diffs recentes** — Contexto do que já mudou
4. **Memória** — Decisões passadas
5. **Histórico** — Conversa anterior
6. **User message** — Instrução atual

### 6.3 Separação Visual

Cada seção deve ser claramente delimitada para o modelo:

```
### SYSTEM ###
[instruções]

### CODE ###
[arquivos]

### HISTORY ###
[conversa]

### TASK ###
[mensagem]
```

---

## 7. Informações Obrigatórias

### 7.1 Sempre Presentes

| Informação | Onde | Justificativa |
|---|---|---|
| Identidade do assistente | System prompt | O modelo precisa saber quem é |
| Modo de operação | System prompt | Define comportamento esperado |
| Regras de formato de patch | System prompt | Garante patches aplicáveis |
| Arquivo alvo | Context | O modelo precisa saber onde editar |
| Trecho relevante | Context | O modelo precisa ver o código atual |
| Mensagem do usuário | User message | A instrução a ser executada |

### 7.2 Condicionais

| Informação | Quando incluir | Onde |
|---|---|---|
| Diffs recentes | Sempre que houver | Context |
| Memória do projeto | Se relevante para a tarefa | Context |
| Instruções de build | Se build for necessário | System prompt |
| Convenções do projeto | Se projeto tem convenções | System prompt |
| Erros de compilação | Se build falhou | Context |
| Testes que falharam | Se testes falharam | Context |

---

## 8. Informações que Nunca Devem ser Enviadas

### 8.1 Bloqueadas por Design

| Informação | Razão |
|---|---|
| Chaves de API | Segurança |
| Senhas | Segurança |
| Tokens de acesso | Segurança |
| Strings de conexão | Segurança |
| Variáveis de ambiente sensíveis | Segurança |
| Conteúdo de .env | Segurança |
| Conteúdo de keyfiles | Segurança |

### 8.2 Bloqueadas por Economia

| Informação | Razão |
|---|---|
| Arquivos binários | O modelo não os processa |
| Lock files (Cargo.lock, etc.) | Não relevantes para código |
| node_modules/ | Dependências, não código |
| target/ | Build artifacts |
| .git/ | Metadados Git |
| Arquivos >10.000 linhas (inteiros) | Excedem budget |
| Documentação extensa | Resumir, não enviar inteira |
| Test fixtures grandes | Não relevantes para código |
| Logs de build | Ruidosos |

### 8.3 Bloqueadas por Qualidade

| Informação | Razão |
|---|---|
| Código não relacionado | Confunde o modelo |
| Comentários óbvios | Poluição visual |
| Código duplicado | Informação redundante |
| Imports não utilizados | Ruído |
| Código morto (comentado) | Confunde |

### 8.4 Regra Geral

**Se uma informação não ajuda o modelo a produzir melhor código, não inclua.**

---

## 9. Como Reduzir o Número de Tokens

### 9.1 Estratégias de Redução

| Estratégia | Descrição | Economia |
|---|---|---|
| Extração de trecho | Enviar apenas trecho relevante | 60-80% |
| Resumo de histórico | Mensagens antigas viram 1 linha | 40-60% |
| Deduplicação | Não enviar trechos idênticos | 10-30% |
| Formatação compacta | Usar menos caracteres | 5-15% |
| Prompt templates fixos | Templates pré-compilados | 20-30% |
| Cache de system prompt | Reutilizar system prompt | 100% (reutilização) |

### 9.2 Extração de Trecho

```
Antes (arquivo inteiro):
├── 500 linhas = ~4.000 tokens

Depois (trecho relevante):
├── Definição da função: 20 linhas
├── Assinatura: 3 linhas
├── Imports relevantes: 5 linhas
└── Total: ~120 tokens

Economia: 97%
```

### 9.3 Resumo de Histórico

```
Antes (5 mensagens completas):
├── Mensagem 1: 200 tokens
├── Mensagem 2: 300 tokens
├── Mensagem 3: 150 tokens
├── Mensagem 4: 250 tokens
├── Mensagem 5: 180 tokens
└── Total: 1.080 tokens

Depois (resumo + 2 recentes):
├── Resumo: "Usuário pediu para criar função de login. Criada em auth.rs"
├── Mensagem 4: 250 tokens
├── Mensagem 5: 180 tokens
└── Total: ~430 tokens

Economia: 60%
```

### 9.4 Formatação Compacta

```
Antes:
"Por favor, edite o arquivo src/main.rs e adicione uma função 
chamada calculate_total que receba dois parâmetros do tipo i32 
e retorne a soma deles."

Depois:
"Edite src/main.rs: adicione fn calculate_total(a: i32, b: i32) -> i32"

Economia: 65%
```

### 9.5 Prompt Templates Fixos

Os templates são carregados uma vez e reutilizados:

```
Template (carregado 1x):
"You are LlamaDev..."

Prompt final (composto):
"{template}\n\n{context}\n\n{user_message}"
```

Em vez de reconstruir o template a cada requisição.

---

## 10. Como Reutilizar Contexto Anterior

### 10.1 Carry-Forward

Na próxima requisição da mesma sessão:

```
Requisição 1:
├── System prompt: ~800 tokens
├── Arquivos: [math.rs: 100, types.rs: 200]
├── Histórico: []
└── User: "Crie calculate_total"
→ Total: ~1.150 tokens

Requisição 2:
├── System prompt: ~800 tokens (REUTILIZADO)
├── Arquivos: [math.rs: 100, types.rs: 200, validation.rs: 150] (ACRESCENTADO)
├── Histórico: ["Crie calculate_total" → "Criada"] (ADICIONADO)
└── User: "Adicione validação"
→ Total: ~1.350 tokens
```

### 10.2 Estratégias de Reutilização

| Estratégia | O que reutilizar | Como |
|---|---|---|
| System prompt | Template base | Cache de template compilado |
| Arquivos anteriores | Arquivos da req anterior | Carry-forward com decay |
| Resumo de conversa | Mensagens anteriores | Resumo incremental |
| Diffs anteriores | Diffs já processados | Manter últimos 3 |

### 10.3 Decay de Relevância

```
reutilizar arquivo_da_req_anterior:
    score_anterior × 0.8 (decay)
    
    se score_anterior era 8.0:
        novo_score = 8.0 × 0.8 = 6.4
        
    se arquivo não existe mais:
        descartar
        
    se arquivo foi modificado:
        re-avaliar score do zero
```

### 10.4 Cache de Prompt

```
chave = hash(system_prompt + context_hash + user_message_hash)

se cache_hit:
    retornar prompt_cacheado
senão:
    montar prompt
    salvar em cache
    retornar
```

---

## 11. Como Separar Instruções do Usuário do Contexto do Projeto

### 11.1 Princípio

**O modelo deve distinguir claramente entre:**
1. O que o usuário está pedindo (instrução)
2. O que o projeto contém (contexto)
3. O que o modelo deve fazer (regras)

### 11.2 Separação por Camadas

```
┌─────────────────────────────────────────────┐
│ CAMADA 1: REGRAS (nunca mudam)              │
│ - Identidade                                │
│ - Formato de patch                          │
│ - Restrições de segurança                   │
├─────────────────────────────────────────────┤
│ CAMADA 2: CONTEXTO (muda por projeto)       │
│ - Arquivos do projeto                       │
│ - Diffs recentes                            │
│ - Memória do projeto                        │
├─────────────────────────────────────────────┤
│ CAMADA 3: HISTÓRICO (muda por sessão)       │
│ - Mensagens anteriores                      │
│ - Resumo de sessão                          │
├─────────────────────────────────────────────┤
│ CAMADA 4: INSTRUÇÃO (muda por requisição)   │
│ - Mensagem do usuário                       │
│ - Instruções adicionais                     │
└─────────────────────────────────────────────┘
```

### 11.3 Headers Claros

Cada camada deve ter header visual:

```
### REGRAS ###
[instruções fixas]

### CONTEXTO ###
[arquivos do projeto]

### HISTÓRICO ###
[conversa anterior]

### TAREFA ###
[mensagem do usuário]
```

### 11.4 Nunca Misturar

| Errado | Correto |
|---|---|
| "Edite src/main.rs para adicionar validação" (tudo junto) | Context: src/main.rs / Tarefa: "adicione validação" |
| Instruções no meio do contexto | Instruções no system prompt |
| Contexto no user message | Contexto em messages separadas |

---

## 12. Como Lidar com Projetos Grandes

### 12.1 Desafio

Projetos grandes têm milhares de arquivos, mas o budget de tokens é finito.

### 12.2 Estratégias

| Estratégia | Descrição | Quando usar |
|---|---|---|
| Seleção restrita | Máximo N arquivos | Sempre |
| Extração de trecho | Apenas definição relevante | Arquivos >500 tokens |
| Resumo de módulo | "Módulo X faz Y" em 1 linha | Módulos não selecionados |
| Referência por path | "Ver src/auth/login.rs" | Quando contexto não cabe |
| Modo compacto | Formato ultra-enxuto | Budget apertado |

### 12.3 Modo Compacto

```
Modo normal:
=== src/auth/login.rs (Rust) ===
Relevância: 8.5/10
[code with 100 lines]
=== FIM ===

Modo compacto:
[src/auth/login.rs: fn login(user: &str, pass: &str) -> Result<Token> { ... }]
```

### 12.4 Referência por Path

Quando o contexto não cabe:

```
O projeto possui os seguintes arquivos relevantes:
- src/auth/login.rs (autenticação)
- src/auth/middleware.rs (middleware de auth)
- src/db/users.rs (modelo de usuário)

Foco em: src/auth/login.rs
```

Em vez de enviar os arquivos, apenas referenciar.

### 12.5 Hierarquia de Detalhe

| Nível | Descrição | Tokens |
|---|---|---|
| Referência | Apenas path + descrição | ~20 |
| Assinatura | Path + definição da função | ~50 |
| Trecho | Path + função completa | ~150 |
| Seção | Path + múltiplas funções | ~500 |
| Arquivo | Path + arquivo inteiro | ~2.000+ |

O Prompt Engine seleciona o nível baseado no budget disponível.

---

## 13. Como Lidar com Modelos com Pouco Contexto

### 13.1 Classificação de Modelos

| Categoria | Context Length | Estratégia |
|---|---|---|
| Pequeno | <8K tokens | Ultra-compacto |
| Médio | 8K-32K tokens | Compacto |
| Grande | 32K-128K tokens | Normal |
| Muito grande | >128K tokens | Ample |

### 13.2 Estratégias por Categoria

#### Modelos Pequenos (<8K)

```
Budget total: 8.000 tokens
├── System prompt: 400 tokens (reduzido)
├── Contexto: 2.000 tokens (máximo 2 arquivos pequenos)
├── Histórico: 500 tokens (1-2 mensagens)
├── User message: 200 tokens
└── Resposta: 4.900 tokens

Estratégias:
├── System prompt mínimo (só regras essenciais)
├── Máximo 2 arquivos selecionados
├── Apenas trecho mais relevante
├── Histórico: resumo de 1 linha
├── Sem diffs
├── Sem memória
└── Formato ultra-compacto
```

#### Modelos Médios (8K-32K)

```
Budget total: 32.000 tokens
├── System prompt: 600 tokens
├── Contexto: 10.000 tokens (máximo 5 arquivos)
├── Histórico: 2.000 tokens (3-5 mensagens)
├── Diffs: 1.000 tokens
├── User message: 300 tokens
└── Resposta: 18.100 tokens

Estratégias:
├── System prompt completo
├── 3-5 arquivos com trechos
├── Histórico com resumo
├── Últimos 2-3 diffs
└── Formato normal
```

#### Modelos Grandes (32K-128K)

```
Budget total: 128.000 tokens
├── System prompt: 800 tokens
├── Contexto: 40.000 tokens (máximo 15 arquivos)
├── Histórico: 8.000 tokens (10+ mensagens)
├── Diffs: 5.000 tokens
├── Memória: 2.000 tokens
├── User message: 500 tokens
└── Resposta: 71.700 tokens

Estratégias:
├── System prompt completo com todas as seções
├── Múltiplos arquivos com trechos
├── Histórico completo
├── Diffs completos
├── Memória relevante
└── Formato normal
```

### 13.3 Auto-Adaptação

```
adaptar_ao_modelo(model_context_length):
    if model_context_length < 8000:
        modo = UltraCompact
    else if model_context_length < 32000:
        modo = Compact
    else if model_context_length < 128000:
        modo = Normal
    else:
        modo = Ample
    
    aplicar_limites(modo)
```

---

## 14. Boas Práticas

### 14.1 Regras de Ouro

| # | Regra | Justificativa |
|---|---|---|
| 1 | System prompt primeiro | Modelo dá mais peso ao início |
| 2 | Arquivo alvo logo após system | Contexto mais importante |
| 3 | User message por último | Instrução fresca na mente |
| 4 | Nunca duplicar informação | desperdício de tokens |
| 5 | Headers claros | Modelo distingue seções |
| 6 | Formato consistente | Modelo aprende o padrão |
| 7 | Budget sempre validado | Nunca exceder contexto |
| 8 | Cache agressivo | Reutilizar tudo que puder |
| 9 | Comprimir antes de enviar | Melhor que truncar depois |
| 10 | Logar decisões | Debug e melhoria contínua |

### 14.2 Anti-Padrões

| Anti-Padrão | Problema | Solução |
|---|---|---|
| Enviar arquivo inteiro | desperdício de tokens | Extração de trecho |
| System prompt muito longo | Modelo ignora regras | Manter conciso |
| Muitos arquivos | Modelo confuso | Limitar a 5-10 |
| Histórico sem resumo | tokens desperdiçados | Resumir antigas |
| Instruções vagas | Resposta ruim | Ser específico |
| Misturar contexto com instrução | Modelo confuso | Separar claramente |
| Não validar budget | Erro de contexto | Sempre validar |
| Enviar binários | Inútil | Filtrar antes |

### 14.3 Checklist de Qualidade

```
Antes de enviar prompt, verificar:
□ System prompt < 1.000 tokens
□ Total de tokens < model_context_length
□ Response budget > 512 tokens
□ Arquivo alvo está presente
□ Trecho é relevante para a tarefa
□ Não há informação duplicada
□ Headers estão claros
□ User message é clara e específica
□ Não há dados sensíveis
□ Formato de patch está instruído
```

### 14.4 Métricas de Qualidade

| Métrica | Target | Como medir |
|---|---|---|
| Tokens por prompt | <15.000 | Contar tokens |
| Arquivos por prompt | <8 | Contar arquivos |
| Taxa de acerto do patch | >80% | Patches aplicáveis |
| Tempo de montagem | <200ms | Cronômetro |
| Cache hit rate | >70% | Hits / total |

---

## 15. Possíveis Melhorias Futuras

### 15.1 MF-01: Prompt Learning

**Conceito**: A Prompt Engine aprende quais prompts produzem melhores resultados.

**Implementação**:
- Armazenar outcome de cada prompt (patch aceito/rejeitado)
- Ajustar template baseado em sucesso
- Testes A/B de templates

### 15.2 MF-02: Dynamic Template Selection

**Conceito**: Selecionar template baseado no tipo de tarefa.

**Implementação**:
- Classificar tarefa (bug fix, feature, refactor)
- Template otimizado por tipo
- Routing automático

### 15.3 MF-03: Context Compression via LLM

**Conceito**: Usar o LLM para resumir contexto antes de enviar.

**Implementação**:
- Requisição prévia: "Resuma estes arquivos"
- Contexto comprimido entra na requisição principal
- Trade-off: 1 request extra vs menos tokens

### 15.4 MF-04: Few-Shot Injection

**Conceito**: Inserir exemplos de código relevantes no prompt.

**Implementação**:
- Buscar exemplos similares no projeto
- Incluir 1-2 exemplos no contexto
- Melhora qualidade para padrões específicos

### 15.5 MF-05: Prompt Versioning

**Conceito**: Versionar templates para reprodução.

**Implementação**:
- Cada prompt tem versão
- Log de versão usada em cada requisição
- Rollback de templates problemáticos

### 15.6 MF-06: Multi-Language Optimization

**Conceito**: Otimizar formato por linguagem do projeto.

**Implementação**:
- Rust: incluir tipos no contexto
- Python: incluir type hints
- JavaScript: incluir JSDoc
- Adaptação automática

### 15.7 MF-07: Prompt Analytics

**Conceito**: Dashboard de métricas de prompts.

**Implementação**:
- Média de tokens por prompt
- Distribuição de tamanhos
- Taxa de sucesso por template
- Identificação de prompts problemáticos

---

## 16. Template Padrão do LlamaDev

### 16.1 Template: Chat Mode

```
### REGRAS ###
Você é LlamaDev, um assistente de desenvolvimento de software especializado em criar, editar e depurar código.

FORMATO DE RESPOSTA:
- Quando editar código, use EXATAMENTE este formato:
  ```patch
  --- a/{file_path}
  +++ b/{file_path}
  @@ -{start},{count} +{start},{count} @@
  -{linha_removida}
  +{linha_adicionada}
  ```
- Pode incluir múltiplos blocos de patch em uma resposta
- Nunca inclua código fora de blocos de patch quando estiver editando

REGRAS:
- Sempre mantenha o código existente funcionando
- Preserve imports e dependências
- Siga o estilo de código do projeto
- Não remova funcionalidade existente a menos que pedido
- Explique mudanças significativas antes do patch

### CONTEXTO ###
{arquivos_selecionados}

### HISTÓRICO ###
{historico_da_conversa}

### TAREFA ###
{mensagem_do_usuario}
```

### 16.2 Template: Plan Mode

```
### REGRAS ###
Você é LlamaDev, um planejador de desenvolvimento de software.

FORMATO DE RESPOSTA:
- Estruture seu plano em seções claras:
  1. Objetivo
  2. Etapas (numeradas)
  3. Dependências entre etapas
  4. Estimativas
  5. Riscos

REGRAS:
- Decomponha tarefas grandes em subtarefas atômicas
- Cada subtarefa deve ser implementável em <500 linhas
- Identifique dependências entre etapas
- Seja realista em estimativas
- Considere testes e documentação

### CONTEXTO ###
{arquivos_e_estrutura_do_projeto}

### TAREFA ###
{objetivo_do_usuario}
```

### 16.3 Template: Fix Mode

```
### REGRAS ###
Você é LlamaDev, um especialista em correção de bugs.

FORMATO DE RESPOSTA:
1. Primeiro, explique o bug (1-2 linhas)
2. Depois, forneça o patch correto usando o formato:
   ```patch
   --- a/{file_path}
   +++ b/{file_path}
   @@ -{start},{count} +{start},{count} @@
   -{linha_com_bug}
   +{linha_corrigida}
   ```

REGRAS:
- Identifique a causa raiz antes de corrigir
- Preserve a funcionalidade original
- Não introduza novos bugs
- Considere edge cases
- Adicione testes se apropriado

### CONTEXTO ###
{arquivo_com_bug}
{arquivos_relacionados}

### ERRO ###
{mensagem_de_erro_ou_comportamento_incorreto}

### TAREFA ###
{descrição_do_bug}
```

### 16.4 Template: Code Mode

```
### REGRAS ###
Você é LlamaDev, um gerador de código.

FORMATO DE RESPOSTA:
- Código novo: forneça o código completo entre ```{language} e ```
- Edições: use formato de patch

REGRAS:
- Siga convenções do projeto
- Inclua tratamento de erros
- Adicione tipos quando disponível
- Escreva código limpo e legível
- Considere performance

### CONTEXTO ###
{arquivos_do_modulo}
{arquivos_de_dependencias}

### TAREFA ###
{descricao_do_que_criar}
```

### 16.5 Template: Review Mode

```
### REGRAS ###
Você é LlamaDev, um revisor de código.

FORMATO DE RESPOSTA:
1. Resumo da revisão (1-2 linhas)
2. Problemas encontrados (lista)
3. Sugestões de melhoria (lista)
4. Patch corretivo (se aplicável)

REGRAS:
- Seja construtivo, não destrutivo
- Foque em: segurança, performance, legibilidade
- Considere manutenibilidade
- Verifique edge cases
- Valide lógica de negócio

### CONTEXTO ###
{arquivos_a_revisar}

### TAREFA ###
{escopo_da_revisao}
```

### 16.6 Instruções de Patch (Comum a Todos os Modos)

```
INSTRUÇÕES DE PATCH:
- Use SEARCH/REPLACE para edições
- SEARCH deve conter exatamente o código atual
- REPLACE deve conter o código novo
- PRESERVE indentação e espaçamento
- NÃO inclua linhas não modificadas no REPLACE
- Se o arquivo é novo, use REPLACE com conteúdo completo
- Se o arquivo é deletado, use SEARCH com conteúdo e REPLACE vazio
```

### 16.7 Restrições de Segurança (Comum a Todos os Modos)

```
RESTRIÇÕES:
- NÃO execute comandos de shell
- NÃO acesse arquivos fora do projeto
- NÃO envie dados sensíveis
- NÃO modifique arquivos de configuração do sistema
- NÃO delete arquivos sem explicitly pedido
- NÃO sobrecreva arquivos sem validação
```

---

**Fim do documento 004-PromptEngine.md**
