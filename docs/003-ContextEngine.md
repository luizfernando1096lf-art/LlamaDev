# LlamaDev — Context Engine

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Implementado  
**Módulo:** Context Engine  
**Responsável:** Software Architect

---

## Sumário

1. Objetivos do Context Engine
2. Responsabilidades
3. Entradas
4. Saídas
5. Fluxo Completo de Seleção de Contexto
6. Como Identificar Arquivos Relevantes
7. Como Evitar Enviar Arquivos Desnecessários
8. Como Reutilizar Contexto entre Requisições
9. Estratégias de Cache
10. Critérios para Atualização do Cache
11. Estratégias para Projetos Pequenos
12. Estratégias para Projetos Grandes
13. Limites Máximos de Contexto
14. Possíveis Gargalos
15. Estratégias de Otimização
16. Eventos Produzidos
17. Eventos Consumidos
18. Análise Crítica e Melhorias Futuras

---

## 1. Objetivos do Context Engine

### 1.1 Objetivo Primário

O Context Engine é responsável por **selecionar o menor conjunto possível de informação** que maximize a qualidade da resposta do LLM. Ele é o filtro entre o projeto inteiro e o que efetivamente entra no prompt.

### 1.2 Princípio Fundamental

**Enviar menos é melhor que enviar tudo.** Um contexto pequeno e preciso produz respostas melhores que um contexto grande e ruidoso. O LLM gasta parte de sua "atenção" processando informação irrelevante; reduzir essa irrelevância melhora o resultado.

### 1.3 Metas Quantitativas

| Meta | Métrica | Alvo |
|---|---|---|
| Redução de tokens | Tokens enviados / Tokens totais do projeto | <5% |
| Precisão de seleção | Arquivos relevantes selecionados / Arquivos relevantes totais | >90% |
| Latência de seleção | Tempo para montar contexto | <500ms para projetos <10K arquivos |
| Cache hit rate | Reutilizações / Total de requisições | >70% em sessões típicas |
| Zero relevantes perdidos | Arquivos críticos não selecionados | 0 (absoluto) |

### 1.4 Conquistas vs Aider

| Aspecto | Aider | LlamaDev Context Engine |
|---|---|---|
| Seleção | Arquivo inteiro ou nada | Trecho relevante via AST |
| Cache | Nenhum | Multi-nível (memória, disco, LLM) |
| Scoring | Nenhum | 6 fatores ponderados |
| Budget | Estático | Adaptativo por modelo |
| Projetos grandes | Degrada | Estratégias específicas |

---

## 2. Responsabilidades

### 2.1 Responsabilidades Principais

| ID | Responsabilidade | Prioridade |
|---|---|---|
| R1 | Selecionar arquivos relevantes para cada tarefa | P0 |
| R2 | Extrair trechos relevantes dentro de arquivos grandes | P0 |
| R3 | Respeitar budget de tokens do modelo | P0 |
| R4 | Coletar diffs recentes da sessão | P1 |
| R5 | Recuperar memória contextual relevante | P1 |
| R6 | Manter cache de contexto por sessão | P1 |
| R7 | Invalidar cache quando arquivos mudam | P1 |
| R8 | Adaptar estratégia por tamanho de projeto | P2 |
| R9 | Fornecer métricas de uso de contexto | P2 |
| R10 | Suportar busca semântica via embeddings | P2 |

### 2.2 Responsabilidades que NÃO são do Context Engine

| Responsabilidade | Módulo Responsável |
|---|---|
| Montar o prompt final | Prompt Builder |
| Enviar ao LLM | Executor |
| Parsear resposta do LLM | Patch Engine |
| Manter índice do projeto | Project Indexer |
| Gerar embeddings | Semantic Search |
| Armazenar memória | Memory Manager |
| Decidir quando consultar LLM | Agent Engine |

---

## 3. Entradas

### 3.1 Entradas Primárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `Task` | Struct | Tarefa a ser executada com descrição em linguagem natural |
| `Session` | Struct | Sessão atual com histórico de mensagens |
| `Project` | Struct | Metadados do projeto (linguagens, estrutura, config) |
| `PromptMode` | Enum | Modo: chat, plan, fix, code, review |

### 3.2 Entradas Secundárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `ModifiedFiles` | Vec | Arquivos modificados na sessão atual |
| `UserMessage` | String | Mensagem do usuário com menções explícitas |
| `ModelCapabilities` | Struct | Context length máximo do modelo |
| `ContextConfig` | Struct | Configurações de limits e prioridades |

### 3.3 Entradas Derivadas (calculadas internamente)

| Entrada | Origem | Descrição |
|---|---|---|
| `ProjectIndex` | Project Indexer | Índice de símbolos e dependências |
| `SemanticIndex` | Semantic Search | Embeddings vetoriais |
| `MemoryEntries` | Memory Manager | Memórias do projeto |
| `RecentDiffs` | Git Engine | Diffs da sessão |

---

## 4. Saídas

### 4.1 Saída Primária

```rust
struct Context {
    // Arquivos selecionados com trechos relevantes
    files: Vec<FileContext>,
    
    // Diffs recentes incluídos
    diffs: Vec<DiffContext>,
    
    // Memória contextual incluída
    memory: Vec<MemoryContext>,
    
    // Total de tokens estimados
    total_tokens: TokenCount,
    
    // Budget restante para resposta do LLM
    response_budget: TokenCount,
    
    // Metadados da seleção
    metadata: ContextMetadata,
}

struct FileContext {
    path: FilePath,
    language: Language,
    sections: Vec<FileSection>,    // Trechos relevantes, NÃO o arquivo inteiro
    relevance_score: f64,           // Score de relevância
    source: SelectionSource,        // Como foi selecionado
    token_count: TokenCount,        // Tokens deste arquivo
}

struct FileSection {
    start_line: u32,
    end_line: u32,
    content: String,
    reason: SectionReason,          // Por que este trecho foi incluído
    ast_node: Option<AstNodeInfo>,  // Nó AST que define o trecho
}
```

### 4.2 Saídas Secundárias

| Saída | Tipo | Descrição |
|---|---|---|
| `ContextMetrics` | Struct | Métricas da seleção (tokens, tempo, cache hits) |
| `SelectionReport` | Struct | Relatório de por que cada arquivo foi incluído |
| `BudgetReport` | Struct | Como o budget foi distribuído |

---

## 5. Fluxo Completo de Seleção de Contexto

### 5.1 Visão Geral

```
┌─────────────────────────────────────────────────────────────────┐
│                FLUXO DE SELEÇÃO DE CONTEXTO                      │
│                                                                  │
│  Input: Task + Session + Project                                 │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Extrair Intenção    │  Analisar mensagem do usuário │
│  │ (Intent Extraction)          │  Identificar:                 │
│  │                              │  - Arquivos mencionados       │
│  │                              │  - Símbolos referenciados     │
│  │                              │  - Tipo de operação           │
│  │                              │  - Entidades mencionadas      │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Busca Inicial       │  Múltiplas buscas paralelas:  │
│  │ (Initial Retrieval)          │  - Menção explícita           │
│  │                              │  - Referência de símbolo      │
│  │                              │  - Busca semântica            │
│  │                              │  - Arquivos modificados       │
│  │                              │  - Dependências               │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 3: Scoring             │  Pontuar cada arquivo         │
│  │ (Relevance Scoring)          │  Combinar scores de           │
│  │                              │  múltiplas fontes             │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 4: Seleção Top-N       │  Ordenar por score            │
│  │ (Top-N Selection)            │  Selecionar top-N             │
│  │                              │  Respeitar budget              │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 5: Extração de Trechos │  Para cada arquivo selecionado:│
│  │ (Section Extraction)         │  - Se <500 tokens: inteiro    │
│  │                              │  - Se >500 tokens: trecho     │
│  │                              │  - Usar AST para extrair      │
│  │                              │    definição + contexto       │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 6: Montagem            │  Compor contexto final:       │
│  │ (Context Assembly)           │  - Arquivos + trechos         │
│  │                              │  - Diffs recentes             │
│  │                              │  - Memória relevante          │
│  │                              │  - Metadados                  │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 7: Validação           │  Verificar:                   │
│  │ (Budget Validation)          │  - Total de tokens ≤ budget   │
│  │                              │  - Resposta cabe              │
│  │                              │  - Se não: comprimir          │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  Output: Context pronto para Prompt Builder                     │
└─────────────────────────────────────────────────────────────────┘
```

### 5.2 Detalhamento de Cada Passo

#### Passo 1: Extração de Intenção

O Context Engine analisa a mensagem do usuário para extrair:

| Tipo de Intenção | Exemplo | Ação |
|---|---|---|
| Arquivo mencionado | "edite src/main.rs" | Selecionar arquivo diretamente |
| Símbolo referenciado | "a função calculate_total" | Buscar definição do símbolo |
| Conceito abstrato | "corrige o bug de login" | Busca semântica |
| Operação genérica | "adicione uma feature" | Contexto amplo do módulo |
| Referência contextual | "naquele arquivo que mexemos" | Histórico da sessão |

**Algoritmo de Extração:**

```
1. Regex de paths: /[a-zA-Z0-9_\-\/]+\.[a-z]+/
2. NER de símbolos: nomes de funções, classes, variáveis
3. Análise de intenção: classificar tipo de operação
4. Resolução de referências: "aquele arquivo" → último arquivo mencionado
```

#### Passo 2: Busca Inicial

Cada fonte de busca gera uma lista de candidatos:

```
Fonte 1: Menção Explícita
├── Input: "edite src/auth/login.rs"
├── Output: [src/auth/login.rs] (score: 10.0)

Fonte 2: Referência de Símbolo
├── Input: "a função validate_token"
├── Busca no Project Index
├── Output: [src/auth/token.rs] (score: 8.0)

Fonte 3: Busca Semântica
├── Input: "corrige o bug de autenticação"
├── Embedding query → vector search
├── Output: [src/auth/login.rs: 0.92, src/auth/middleware.rs: 0.85, ...]

Fonte 4: Arquivos Modificados
├── Input: sessão atual
├── Output: [src/main.rs, src/config.rs] (score: 4.0 cada)

Fonte 5: Dependências
├── Input: src/auth/login.rs
├── Busca imports/dependências
├── Output: [src/auth/token.rs, src/db/users.rs] (score: 3.0 cada)
```

#### Passo 3: Scoring

```
score_total = Σ(fonte_score × peso)

Pesos padrão:
├── Menção explícita:     10.0
├── Símbolo referenciado:  8.0
├── Semântico (normalizado): 6.0 × similarity
├── Modificado recentemente: 4.0
├── Importado:             3.0
└── Mesmo diretório:      1.0
```

#### Passo 4: Seleção Top-N

```
1. Ordenar arquivos por score_total (decrescente)
2. Inicializar budget_restante = model_context_length - system_prompt - response_reserve
3. Para cada arquivo (ordenado por score):
   a. Estimar tokens do arquivo (ou trecho)
   b. Se budget_restante >= tokens_arquivo:
      - Incluir arquivo
      - budget_restante -= tokens_arquivo
   c. Se budget_restante < tokens_arquivo:
      - Tentar incluir trecho relevante (se possível)
      - Se não: parar
4. Retornar lista selecionada
```

#### Passo 5: Extração de Trechos

Para arquivos que excedem o threshold de tokens:

```
se arquivo.tokens > THRESHOLD (ex: 500 tokens):
    1. Parsear AST do arquivo
    2. Identificar nó AST mais relevante para a query
    3. Extrair:
       - Definição do nó (função, classe, método)
       - Assinatura completa
       - Docstrings/comentários relacionados
       - Dependências internas (imports usados pelo nó)
    4. Se ainda exceder: truncar preservando assinatura
senão:
    1. Incluir arquivo inteiro
```

#### Passo 6: Montagem

```
Context = {
    files: [
        FileContext { path, language, sections, score, tokens },
        ...
    ],
    diffs: [
        DiffContext { path, diff_text, recency },
        ...
    ],
    memory: [
        MemoryContext { key, value, relevance },
        ...
    ],
    total_tokens: sum(all tokens),
    response_budget: model_max - total_tokens - reserve,
    metadata: {
        selection_time_ms,
        cache_hits,
        files_considered,
        files_selected,
    }
}
```

#### Passo 7: Validação

```
se total_tokens > budget:
    1. Ordenar files por relevance_score (crescente)
    2. Remover least relevant até caber
    3. Se ainda não caber:
       a. Truncar arquivos grandes
       b. Remover diffs antigos
       c. Remover memória menos relevante
    4. Log de aviso

se response_budget < MIN_RESPONSE_TOKENS:
    1. Reduzir context agressivamente
    2. Alertar que resposta pode ser incompleta
```

---

## 6. Como Identificar Arquivos Relevantes

### 6.1 Critérios de Relevância

| Critério | Peso | Como medir | Quando usar |
|---|---|---|---|
| Menção explícita | 10.0 | Regex de path na mensagem | Sempre |
| Símbolo referenciado | 8.0 | Busca no Project Index | Quando símbolo é mencionado |
| Similaridade semântica | 0-6.0 | Cosine similarity do embedding | Para queries abstratas |
| Modificado na sessão | 4.0 | ModifiedFiles da sessão | Sempre |
| Importado por selecionado | 3.0 | Grafo de dependências | Após primeira seleção |
| Mesmo diretório | 1.0 | Path analysis | Para contexto de módulo |
| Definição de tipo usado | 5.0 | Busca de tipos | Quando tipo é mencionado |
| Teste do arquivo | 2.0 | Convenção de naming | Quando teste é relevante |
| Config do módulo | 2.0 | Busca de arquivos config | Quando config é mencionada |

### 6.2 Árvore de Decisão

```
Mensagem do Usuário
        │
        ▼
┌───────────────────┐
│ Contém path       │──Sim──→ Score = 10.0, selecionar direto
│ explícito?        │
└───────┬───────────┘
        │ Não
        ▼
┌───────────────────┐
│ Contém nome de    │──Sim──→ Buscar definição, Score = 8.0
│ símbolo?          │
└───────┬───────────┘
        │ Não
        ▼
┌───────────────────┐
│ Query abstrata?   │──Sim──→ Busca semântica, Score = 0-6.0
│ (bug, feature...) │
└───────┬───────────┘
        │ Não
        ▼
┌───────────────────┐
│ Operação genérica │──Sim──→ Contexto amplo, Score = 3.0
│ (adicione, crie)  │        (módulo inteiro)
└───────────────────┘
```

### 6.3 Deduplicação

Após coletar candidatos de todas as fontes:

```
1. Para cada arquivo candidato:
   a. Agregar scores de todas as fontes
   b. score_final = max(scores) × 0.7 + mean(scores) × 0.3
2. Deduplicar por path
3. Ordenar por score_final
```

---

## 7. Como Evitar Enviar Arquivos Desnecessários

### 7.1 Filtros de Exclusão

| Filtro | Regra | Exemplo |
|---|---|---|
| Linguagem desconhecida | Não indexar | Arquivos binários |
| Arquivo muito grande | Truncar ou excluir | >10.000 linhas |
| Lock files | Sempre excluir | Cargo.lock, package-lock.json |
| Build artifacts | Sempre excluir | target/, dist/, node_modules/ |
| Dotfiles | Excluir por padrão | .git/, .env |
| Gerados | Excluir | *.generated.rs, *.pb.go |
| Test fixtures | Excluir se não relevante | testdata/ |
| Documentação | Excluir se não relevante | docs/, README.md |

### 7.2 Filtros por Modo

| Modo | Incluir | Excluir |
|---|---|---|
| Chat | Arquivos mencionados + modificados | Testes, docs |
| Plan | Estrutura do projeto + arquivos relevantes | Implementação detalhada |
| Fix | Arquivo com erro + arquivos relacionados | Tudo mais |
| Code | Arquivos do módulo + dependências | Testes (a menos que peça) |
| Review | Arquivos modificados + seus vizinhos | Tudo mais |

### 7.3 Thresholds de Tamanho

| Limiar | Ação |
|---|---|
| <200 tokens | Incluir inteiro sempre |
| 200-500 tokens | Incluir inteiro se score > 5.0 |
| 500-1000 tokens | Extrair trecho relevante |
| 1000-2000 tokens | Extrair trecho + definições |
| >2000 tokens | Apenas definição + assinatura |

### 7.4 Regra de Ouro

**Nunca enviar um arquivo inteiro se um trecho de 50 linhas produz o mesmo resultado.**

---

## 8. Como Reutilizar Contexto entre Requisições

### 8.1 Reutilização dentro da Sessão

```
Requisição 1: "Crie uma função calculate_total"
├── Seleciona: src/utils/math.rs (novo), src/types/order.rs
├── Context usado: [math.rs: 100 tokens, order.rs: 200 tokens]
└── Cache: hash(prompt + files) → context

Requisição 2: "Adicione validação de entrada"
├── Verifica: arquivos da req 1 ainda são relevantes?
├── Sim: reutilizar math.rs (já no cache)
├── Adicionar: src/validation/input.rs (novo)
└── Cache: atualizado com novo arquivo

Requisição 3: "Crie os testes"
├── Verificar: req 1 e 2 context masih relevante?
├── Adicionar: tests/math_test.rs (novo)
├── Manter: math.rs (código a testar)
└── Cache: atualizado
```

### 8.2 Estratégias de Reutilização

| Estratégia | Quando | Como |
|---|---|---|
| Carry-forward | Próxima requisição na sessão | Manter arquivos da req anterior |
| Sliding window | Sessão longa | Manter últimos N arquivos |
| Relevance decay | Requisições distantes | Reduzir score de arquivos antigos |
| Explicit pinning | Usuário pede | Manter arquivo independentemente |

### 8.3 Carry-Forward

```
carry_forward(requisição_anterior, requisição_nova):
    1. Obter arquivos da requisição anterior
    2. Para cada arquivo:
       a. Se arquivo ainda existe e não mudou: manter com score × 0.8
       b. Se arquivo mudou: re-avaliar score
       c. Se arquivo não existe mais: descartar
    3. Combinar com novos candidatos
    4. Re-ordenar e re-selecionar
```

### 8.4 Sliding Window

```
sliding_window(historico, window_size=5):
    1. Pegar últimas 5 requisições
    2. Coletar todos os arquivos usados
    3. Para cada arquivo:
       a. Contar frequência de uso
       b. score = frequência × recência
    4. Arquivos com score > threshold → sempre incluir
```

---

## 9. Estratégias de Cache

### 9.1 Níveis de Cache

```
┌─────────────────────────────────────────────────────┐
│                  CACHE HIERARCHY                     │
│                                                      │
│  Nível 1: In-Memory (L1)                             │
│  ┌───────────────────────────────────────────────┐  │
│  │  Velocidade: ~1μs                             │  │
│  │  Capacidade: ~100MB                           │  │
│  │  TTL: Sessão                                  │  │
│  │  Conteúdo:                                     │  │
│  │  - Contextos montados (hash → Context)        │  │
│  │  - ASTs parseados (path → AST)                │  │
│  │  - Scores de relevância (path → score)        │  │
│  │  - Trechos extraídos (path+query → section)   │  │
│  └───────────────────────────────────────────────┘  │
│                                                      │
│  Nível 2: SQLite (L2)                               │
│  ┌───────────────────────────────────────────────┐  │
│  │  Velocidade: ~1ms                             │  │
│  │  Capacidade: ~1GB                             │  │
│  │  TTL: Indefinido                              │  │
│  │  Conteúdo:                                     │  │
│  │  - Contextos anteriores                       │  │
│  │  - Estatísticas de uso                        │  │
│  │  - Metadados de arquivos                      │  │
│  │  - Índice de dependências                     │  │
│  └───────────────────────────────────────────────┘  │
│                                                      │
│  Nível 3: Embeddings Cache (L3)                     │
│  ┌───────────────────────────────────────────────┐  │
│  │  Velocidade: ~5ms                             │  │
│  │  Capacidade: ~500MB                           │  │
│  │  TTL: 24 horas                                │  │
│  │  Conteúdo:                                     │  │
│  │  - Embeddings de arquivos (path → vector)     │  │
│  │  - Embeddings de queries (query → vector)     │  │
│  │  - Similaridades pré-computadas               │  │
│  └───────────────────────────────────────────────┘  │
│                                                      │
│  Nível 4: Disk Cache (L4)                           │
│  ┌───────────────────────────────────────────────┐  │
│  │  Velocidade: ~10ms                            │  │
│  │  Capacidade: Ilimitada                        │  │
│  │  TTL: 7 dias                                  │  │
│  │  Conteúdo:                                     │  │
│  │  - Contextos serializados                     │  │
│  │  - Backup de L1 e L2                          │  │
│  └───────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────┘
```

### 9.2 Chave de Cache

```
cache_key = hash(
    task_description +
    session_id +
    project_hash +
    model_id +
    prompt_mode
)
```

### 9.3 Política de Cache

| Evento | Ação |
|---|---|
| Cache hit L1 | Retornar imediatamente |
| Cache hit L2 | Carregar para L1, retornar |
| Cache hit L3 | Usar embedding, pular geração |
| Cache hit L4 | Carregar para L2, para L1, retornar |
| Cache miss | Computar, salvar em todos os níveis |

### 9.4 Compressão de Cache

Para economizar espaço:

1. **Deduplicação de conteúdo**: Arquivos idênticos → uma entrada
2. **Referências em vez de cópias**: Salvar path + hash, não conteúdo
3. **Compactação delta**: Para arquivos que mudam pouco, salvar só diff
4. **Quantização de embeddings**: 32-bit → 8-bit (75% redução)

---

## 10. Critérios para Atualização do Cache

### 10.1 Invalidation Automática

| Evento | Cache afetado | Ação |
|---|---|---|
| Arquivo modificado | L1, L2, L3 | Invalidar entrada daquele arquivo |
| Arquivo deletado | L1, L2, L3, L4 | Remover todas as entradas |
| Arquivo renomeado | L1, L2, L3, L4 | Remover antigo, criar novo |
| Config mudou | L1, L2 | Reconstruir contextos |
| Modelo trocado | L1 | Invalidar tudo (budget mudou) |
| Sessão encerrada | L1 | Limpar tudo |
| Novo projeto aberto | L1, L2 | Limpar e reconstruir |
| Plugin instalado | L1 | Invalidar (validações mudaram) |
| Indexador reconstruído | L1, L3 | Invalidar scores e embeddings |

### 10.2 Invalidação Seletiva

```
invalidar arquivo_modificado(path):
    // L1: Remover entradas que usam este arquivo
    for entry in l1_cache:
        if entry.files.contains(path):
            l1_cache.remove(entry.key)
    
    // L2: Atualizar flag de modificação
    l2_cache.mark_stale(path)
    
    // L3: Regenerar embedding
    l3_cache.regenerate(path)
    
    // L4: Manter (será invalidado naturalmente)
```

### 10.3 Invalidação por Tempo

| TTL | Componente | Justificativa |
|---|---|---|
| Sessão | Contextos L1 | Muda a cada interação |
| 1 hora | Scores de relevância | Projetos mudam devagar |
| 24 horas | Embeddings | Mudam muito raramente |
| 7 dias | Disk cache | Backup, não crítico |

### 10.4 Invalidação por Estresse

```
se memory_pressure > 80%:
    1. Evict L4 inteiro
    2. Evict L3 entries antigas
    3. Evict L2 entries não usadas há >1h
    4. Manter L1 (crítico para performance)

se disk_pressure > 90%:
    1. Limpar L4
    2. Comprimir L2
    3. Reduzir TTL de L3
```

---

## 11. Estratégias para Projetos Pequenos

### 11.1 Definição

**Projeto pequeno**: <100 arquivos, <50.000 linhas de código total.

### 11.2 Estratégia: In-Memory Everything

```
┌─────────────────────────────────────────────────┐
│         MODO LITE (<100 arquivos)                │
│                                                  │
│  1. Indexar todos os arquivos em memória         │
│  2. Parsear todos os ASTs no startup             │
│  3. Busca por keyword em vez de semântica        │
│  4. Cache agressivo (tudo é reutilizável)        │
│  5. Sem background indexing                      │
│  6. Seleção simplificada:                       │
│     - Se query menciona arquivo → selecionar    │
│     - Se não → selecionar top-5 por keyword     │
│     - Sem scoring complexo                      │
│                                                  │
│  Latência de seleção: <50ms                     │
│  Memória: ~20MB                                 │
└─────────────────────────────────────────────────┘
```

### 11.3 Otimizações

| Otimização | Efeito |
|---|---|
| Carregar tudo no startup | Zero latência de I/O |
| Sem background threads | Simplificar execução |
| Keyword search em vez de semântica | Sem modelo de embedding |
| Cache perpétuo | Reutilizar sempre |
| Seleção gulosa | Top-N sem otimização |

### 11.4 Thresholds

```toml
[context.small_project]
max_files = 100
use_semantic_search = false
use_background_indexing = false
cache_strategy = "aggressive"
selection_strategy = "greedy"
```

---

## 12. Estratégias para Projetos Grandes

### 12.1 Definição

**Projeto grande**: >1.000 arquivos, >500.000 linhas de código.

### 12.2 Estratégia: Lazy + Background + Sharding

```
┌─────────────────────────────────────────────────┐
│         MODO LARGE (>1000 arquivos)              │
│                                                  │
│  1. Indexação incremental (só arquivos mudados)  │
│  2. Background indexing (não bloquear UI)        │
│  3. Lazy loading de ASTs (sob demanda)           │
│  4. Sharding de embeddings (por diretório)       │
│  5. Busca hierárquica:                          │
│     a. Primeiro: identificar diretório correto  │
│     b. Depois: buscar dentro do diretório       │
│     c. Por último: refinar com semântica        │
│  6. Seleção gulosa com pruning:                 │
│     a. Limitar candidatos por diretório         │
│     b. Pruning antecipado de baixa relevância   │
│     c. Batch de processamento                   │
│                                                  │
│  Latência de seleção: <500ms                    │
│  Memória: ~200MB (com mmap)                     │
└─────────────────────────────────────────────────┘
```

### 12.3 Hierarquia de Busca

```
Query: "corrige o bug de autenticação"

Nível 1: Identificar diretório
├── Busca por "autenticação" nos nomes de diretório
├── Resultado: src/auth/
└── Confidence: 0.9

Nível 2: Buscar dentro do diretório
├── Listar arquivos em src/auth/
├── Buscar por "bug" e "autenticação"
├── Resultado: [login.rs: 0.92, middleware.rs: 0.85, token.rs: 0.78]
└── Confidence: alta

Nível 3: Refinar com semântica
├── Gerar embedding da query
├── Buscar embeddings de src/auth/
├── Combinar com Nível 2
└── Resultado final: [login.rs, middleware.rs]
```

### 12.4 Sharding de Embeddings

```
shards/
├── src/
│   ├── auth.embeddings      (100 vetores)
│   ├── db.embeddings        (50 vetores)
│   └── api.embeddings       (80 vetores)
├── tests/
│   └── unit.embeddings      (200 vetores)
└── lib/
    └── core.embeddings      (150 vetores)

Busca: só carregar shard do diretório relevante
```

### 12.5 Seleção com Pruning

```
se num_arquivos > 1000:
    1. Fase 1: Identificar módulos relevantes
       - Usar estrutura do projeto
       - Score por módulo, não por arquivo
       - Selecionar top-5 módulos
    
    2. Fase 2: Dentro dos módulos, selecionar arquivos
       - Busca semântica restrita aos módulos
       - Score por arquivo
       - Selecionar top-3 por módulo
    
    3. Fase 3: Refinar
       - Extrair trechos relevantes
       - Aplicar budget
       - Montar contexto final
```

### 12.6 Thresholds

```toml
[context.large_project]
max_files = 10000
use_semantic_search = true
use_background_indexing = true
cache_strategy = "balanced"
selection_strategy = "hierarchical"
embedding_shard_size = 200
lazy_load_ast = true
max_candidatos_por_diretorio = 10
```

---

## 13. Limites Máximos de Contexto

### 13.1 Limites por Modelo

| Modelo | Context Length | System Prompt | Response Reserve | Budget para Arquivos |
|---|---|---|---|---|
| Qwen Coder 7B | 32K tokens | 800 | 2.048 | ~29K |
| DeepSeek Coder 16B | 32K tokens | 800 | 2.048 | ~29K |
| Llama 3 8B | 8K tokens | 600 | 1.024 | ~6K |
| Codestral 7B | 32K tokens | 800 | 2.048 | ~29K |
| Kimi | 128K tokens | 1.000 | 4.096 | ~123K |
| Modelo custom | Configurável | Config | Config | Calculado |

### 13.2 Limites por Componente

| Componente | Limite | Ação ao exceder |
|---|---|---|
| Arquivo inteiro | 500 tokens | Extrair trecho |
| Trecho extraído | 300 tokens | Truncar |
| Diffs incluídos | 1.000 tokens | Resumir diffs antigos |
| Memória | 500 tokens | Selecionar top-3 |
| Histórico | 2.000 tokens | Resumir mensagens antigas |
| System prompt | 800 tokens | Fixo, não comprimir |

### 13.3 Budget Calculator

```
budget_total = model.context_length

budget_sys = SYSTEM_PROMPT_TOKENS (fixo: 800)

budget_response = max(
    MIN_RESPONSE_TOKENS (512),
    model.context_length × 0.15
)

budget_context = budget_total - budget_sys - budget_response

Distribuição do budget_context:
├── Arquivos: 70%
├── Histórico: 15%
├── Diffs: 10%
└── Memória: 5%
```

### 13.4 Fallback

```
se budget_context < 2000 tokens:
    1. Modo compacto:
       - Apenas arquivo mencionado diretamente
       - Sem diffs
       - Sem memória
       - Histórico mínimo (1 mensagem)
    2. Alertar usuário que contexto está limitado
    3. Sugerir modelo com maior contexto
```

---

## 14. Possíveis Gargalos

### 14.1 Análise de Gargalos

| Gargalo | Severidade | Causa | Sintoma | Mitigação |
|---|---|---|---|---|
| Lenta montagem de contexto | Alta | Muitos arquivos candidatos | Latência >1s | Pruning agressivo, cache |
| AST parsing lento | Média | Arquivos grandes | CPU spike | Lazy parsing, timeout |
| Embedding generation | Média | Modelo de embedding lento | Latência >2s | Cache, batch, modelo leve |
| Cache miss frequente | Média | Invalidation excessiva | Performance degrada | TTL maior, invalidação seletiva |
| Memory pressure | Baixa | Muitos contextos em cache | OOM | Eviction policy |
| SQLite contention | Baixa | Muitas writes simultâneas | Lentidão | WAL mode, batch writes |

### 14.2 Profiling

O Context Engine deve expor métricas para profiling:

| Métrica | Descrição | Target |
|---|---|---|
| `context_build_time_ms` | Tempo total para montar contexto | <500ms |
| `file_selection_time_ms` | Tempo para selecionar arquivos | <200ms |
| `section_extraction_time_ms` | Tempo para extrair trechos | <100ms |
| `cache_hit_rate` | Taxa de acerto do cache | >70% |
| `tokens_per_context` | Média de tokens por contexto | <15K |
| `files_per_context` | Média de arquivos por contexto | <8 |
| `relevance_precision` | % de arquivos relevantes selecionados | >90% |
| `relevance_recall` | % de arquivos relevantes totais encontrados | >85% |

---

## 15. Estratégias de Otimização

### 15.1 Otimizações de Algoritmo

| Otimização | Descrição | Ganho |
|---|---|---|
| Pre-filtering | Filtrar antes de scoring | 50% menos candidatos |
| Score caching | Cache de scores por arquivo | 30% menos computação |
| Lazy AST | Parsear AST só quando necessário | 40% menos I/O |
| Incremental scoring | Atualizar score, não recalcular | 20% menos CPU |
| Batch embedding | Gerar embeddings em batch | 3x mais rápido |

### 15.2 Otimizações de Memória

| Otimização | Descrição | Ganho |
|---|---|---|
| Mmap para embeddings | Usar memória mapeada | 50% menos RAM |
| Streaming de contexto | Montar contexto em stream | Menos pico de memória |
| Deduplicação | Compartilhar trechos idênticos | 20% menos memória |
| Compressão | LZW/Zstd para trechos | 30% menos espaço |

### 15.3 Otimizações de I/O

| Otimização | Descrição | Ganho |
|---|---|---|
| Batch file reading | Ler múltiplos arquivos de uma vez | 2x mais rápido |
| Prefetch | Carregar arquivos previstos | Zero latência |
| Async I/O | Não bloquear durante leitura | Responsividade |
| File locking | Evitar leitura concorrente | Consistência |

### 15.4 Otimizações de Seleção

| Otimização | Descrição | Ganho |
|---|---|---|
| Two-pass selection | Primeiro pass: rápido. Segundo: preciso | Menos trabalho |
| Adaptive N | Ajustar N baseado em complexidade | Melhor uso de budget |
| Context shrinking | Reduzir contexto progressivamente | Sempre cabe |
| Priority queuing | Processar candidatos de maior score primeiro | Early stopping |

---

## 16. Eventos Produzidos

### 16.1 Eventos de Contexto

| Evento | Payload | Quando |
|---|---|---|
| `ContextBuildStarted` | task_id, query | Início da montagem |
| `ContextBuildCompleted` | context_id, files_count, tokens | Montagem concluída |
| `ContextBuildFailed` | task_id, error | Falha na montagem |
| `ContextFilesSelected` | file_paths, scores | Arquivos selecionados |
| `ContextTruncated` | original_tokens, final_tokens | Contexto truncado |
| `ContextBudgetExhausted` | budget, used | Budget esgotado |

### 16.2 Eventos de Cache

| Evento | Payload | Quando |
|---|---|---|
| `ContextCacheHit` | cache_key, level | Cache acertou |
| `ContextCacheMiss` | cache_key | Cache errou |
| `ContextCacheInvalidated` | file_path | Cache invalidado |
| `ContextCacheEvicted` | entries_count, bytes | Cache limpo |

### 16.3 Eventos de Seleção

| Evento | Payload | Quando |
|---|---|---|
| `FileRelevanceScored` | file_path, score, sources | Arquivo pontuado |
| `SectionExtracted` | file_path, section, reason | Trecho extraído |
| `SelectionPruned` | pruned_files, reason | Seleção reduzida |

### 16.4 Eventos de Métricas

| Evento | Payload | Quando |
|---|---|---|
| `ContextMetricsCollected` | metrics | Periodicamente |
| `RelevanceReportGenerated` | report | Ao final da sessão |

---

## 17. Eventos Consumidos

### 17.1 Eventos de Entrada

| Evento | Ação do Context Engine |
|---|---|
| `TaskScheduled` | Iniciar construção de contexto |
| `PatchApplied` | Invalidar cache do arquivo |
| `FileModified` | Invalidar cache, re-avaliar |
| `ModelChanged` | Recalcular budget |
| `ConfigChanged` | Atualizar parâmetros |
| `SessionCreated` | Inicializar cache da sessão |
| `SessionResumed` | Carregar cache da sessão |

### 17.2 Eventos de Dados

| Evento | Ação do Context Engine |
|---|---|
| `ProjectIndexed` | Atualizar ProjectIndex |
| `SemanticIndexUpdated` | Atualizar SemanticIndex |
| `MemorySaved` | Disponibilizar para seleção |
| `GitDiffComputed` | Coletar diffs recentes |

### 17.3 Eventos de Sistema

| Evento | Ação do Context Engine |
|---|---|
| `CacheEvictionTriggered` | Liberar memória |
| `ShutdownRequested` | Salvar estado, limpar |

---

## 18. Análise Crítica e Melhorias Futuras

### 18.1 Limitações da Arquitetura Atual

| Limitação | Descrição | Impacto |
|---|---|---|
| Scoring estático | Pesos fixos, não aprende | Pode selecionar arquivos errados |
| Sem feedback loop | Não sabe se contexto foi útil | Não melhora com uso |
| Budget rígido | Distribuição fixa por componente | Pode desperdiçar budget |
| Sem context streaming | Contexto inteiro antes de enviar | Latência de TTFB |
| Sem priorização por urgência | Todos os arquivos igualmente importantes | Pode priorizar errado |

### 18.2 Melhorias Futuras Planejadas

#### MF-01: Aprendizado de Relevância

**Conceito**: O Context Engine aprende quais seleções foram úteis baseado em:
- Se o LLM referenciou o arquivo na resposta
- Se o patch foi aplicado com sucesso
- Se o usuário aceitou ou rejeitou o resultado

**Implementação futura**:
- Armazenar outcome de cada seleção
- Ajustar pesos de scoring baseado em outcomes
- Modelo de ranking aprendido (Learning to Rank)

#### MF-02: Context Streaming

**Conceito**: Enviar contexto gradualmente enquanto o modelo processa, em vez de tudo de uma vez.

**Implementação futura**:
- Enviar system prompt + primeiro batch de arquivos
- Enviar arquivos adicionais enquanto modelo processa
- Reduzir TTFB significativamente

#### MF-03: Context Prediction

**Conceito**: Prever quais arquivos serão necessários antes do usuário pedir.

**Implementação futura**:
- Analisar padrão de uso do usuário
- Pré-carregar arquivos prováveis
- Reduzir latência percéptiva

#### MF-04: Multi-Model Context

**Conceito**: Adaptar contexto baseado no modelo específico.

**Implementação futura**:
- Cada modelo tem seu perfil de contexto
- Modelos pequenos → contexto mais enxuto
- Modelos grandes → contexto mais completo

#### MF-05: Context Compression via LLM

**Conceito**: Usar o próprio LLM para resumir contexto antes de enviar.

**Implementação futura**:
- Requisição prévia: "Resuma estes arquivos em 500 tokens"
- Contexto comprimido entra na requisição principal
- Trade-off: 1 request extra vs menos tokens

#### MF-06: Graph-Based Context

**Conceito**: Usar grafo de dependências para selecionar contexto em cadeia.

**Implementação futura**:
- Construir grafo completo de dependências
- Caminhar no grafo a partir de arquivos mencionados
- Incluir vizinhos relevantes no grafo

#### MF-07: Collaborative Filtering

**Conceito**: Aprender com outros usuários do LlamaDev.

**Implementação futura**:
- Coletar dados anônimos de seleção
- "Usuários que selecionaram X também selecionaram Y"
- Recomendações baseadas em uso coletivo

### 18.3 Riscos Identificados

| Risco | Probabilidade | Impacto | Mitigação |
|---|---|---|---|
| Scoring ruim selectiona arquivos errados | Média | Alto | Feedback loop + validação |
| Cache invalidation excessiva | Média | Médio | TTL + invalidação seletiva |
| Embeddings de baixa qualidade | Média | Alto | Hybrid search + BM25 fallback |
| Memory pressure com muitos cache entries | Baixa | Médio | Eviction policy + limits |
| Latência alta em projetos massivos | Alta | Médio | Hierarchical search + pruning |

### 18.4 Métricas de Sucesso

| Métrica | Target (MVP) | Target (v1.0) | Target (v2.0) |
|---|---|---|---|
| Reduction ratio | <10% dos tokens | <5% dos tokens | <3% dos tokens |
| Relevance precision | >80% | >90% | >95% |
| Relevance recall | >75% | >85% | >90% |
| Cache hit rate | >50% | >70% | >85% |
| Selection latency | <1s | <500ms | <200ms |
| Zero critical misses | 0 | 0 | 0 |

### 18.5 Conclusão

O Context Engine é o módulo mais crítico para economia de tokens. Sua arquitetura atual é sólida para MVP, com claro caminho de evolução. As melhorias futuras (Learning to Rank, Context Streaming, Graph-Based Selection) podem elevar significativamente a qualidade da seleção.

A prioridade imediata deve ser:
1. Implementar scoring baseado em regras (MVP)
2. Adicionar cache multi-nível
3. Implementar extração de trechos via AST
4. Em seguida, iterar com base em dados reais de uso

---

**Fim do documento 003-ContextEngine.md**
