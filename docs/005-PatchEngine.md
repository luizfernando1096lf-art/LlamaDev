# LlamaDev — Patch Engine

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Implementado  
**Módulo:** Patch Engine  
**Responsável:** Software Architect

---

## Sumário

1. Objetivo
2. Princípios
3. Responsabilidades
4. Entradas
5. Saídas
6. Fluxo Completo de Aplicação de um Patch
7. Como Validar um Patch antes da Aplicação
8. Como Tratar Conflitos
9. Como Criar Backups Temporários
10. Como Desfazer Alterações (Undo)
11. Como Recuperar após Falha
12. Como Lidar com Múltiplos Arquivos
13. Como Registrar Alterações
14. Critérios para Aceitar ou Rejeitar um Patch
15. Possíveis Falhas e Estratégias de Recuperação
16. Melhorias Futuras

---

## 1. Objetivo

### 1.1 Definição

O Patch Engine é o módulo responsável por **aplicar alterações nos arquivos do projeto de forma segura, atômica e reversível**. Ele é a ponte entre a resposta do LLM e o código fonte real.

### 1.2 Princípio Fundamental

**Um patch é uma transação bancária: ou aplica completamente, ou não aplica nada.** Nunca existe estado intermediário. O arquivo nunca fica corrompido parcialmente.

### 1.3 Garantias

| Garantia | Descrição |
|---|---|
| Atomicidade | Patch aplica tudo ou nada |
| Isolamento | Um patch não afeta outros patches simultâneos |
| Durabilidade | Backup sempre criado antes de modificar |
| Reversibilidade | Toda alteração pode ser desfeita |
| Integridade | Arquivo validado pós-aplicação |

---

## 2. Princípios

### 2.1 Princípios Fundamentais

| # | Princípio | Descrição |
|---|---|---|
| P1 | Nunca modificar sem validação | Toda alteração passa por validação antes de escrever |
| P2 | Nunca perder conteúdo do usuário | Backup obrigatório antes de qualquer escrita |
| P3 | Toda alteração é reversível | Undo sempre disponível |
| P4 | Atômidade total | Patch aplica completamente ou não aplica |
| P5 | Integridade verificada | Arquivo validado após aplicação |
| P6 | Auditoria completa | Toda operação é logada |
| P7 | Fail-safe | Falha em qualquer etapa causa rollback |
| P8 | Idempotência | Reaplicar o mesmo patch produz o mesmo resultado |

### 2.2 Regras Não Negociáveis

| Regra | Consequência de Violação |
|---|---|
| Sempre criar backup antes de escrever | Perda irrecuperável de código |
| Sempre validar AST após aplicação | Arquivo corrompido silenciosamente |
| Nunca aplicar patch parcial | Estado inconsistente |
| Nunca ignorar conflito | Perda de código do usuário |
| Sempre registrar operação | Impossível de debugar |

---

## 3. Responsabilidades

### 3.1 Responsabilidades Principais

| ID | Responsabilidade | Prioridade |
|---|---|---|
| R1 | Parsear patches de respostas do LLM | P0 |
| R2 | Validar patches antes de aplicar | P0 |
| R3 | Criar backups antes de modificar | P0 |
| R4 | Aplicar patches de forma atômica | P0 |
| R5 | Verificar integridade pós-aplicação | P0 |
| R6 | Reverter patches (undo) | P0 |
| R7 | Gerar diffs para visualização | P1 |
| R8 | Registrar todas as operações | P1 |
| R9 | Lidar com múltiplos patches | P1 |
| R10 | Detectar e tratar conflitos | P1 |

### 3.2 Responsabilidades que NÃO são do Patch Engine

| Responsabilidade | Módulo Responsável |
|---|---|
| Gerar o código | Executor (via LLM) |
| Validar compilação | Validator |
| Validar lint | Validator |
| Criar commits Git | Git Engine |
| Montar prompt com formato de patch | Prompt Engine |
| Decidir quando aplicar | Agent Engine |

---

## 4. Entradas

### 4.1 Entradas Primárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `RawResponse` | String | Resposta completa do LLM |
| `TargetFiles` | Vec | Arquivos alvo do patch |

### 4.2 Entradas Secundárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `PatchFormat` | Enum | Formato esperado: SEARCH/REPLACE, unified, full |
| `ValidationRules` | Struct | Regras de validação (AST, lint) |
| `BackupPolicy` | Enum | Políticas de backup: always, before_change, none |

### 4.3 Entradas Derivadas

| Entrada | Origem | Descrição |
|---|---|---|
| `CurrentFileContent` | Filesystem | Conteúdo atual do arquivo |
| `FileAST` | Tree-sitter | AST do arquivo atual |
| `PatchHistory` | Memory | Histórico de patches aplicados |

---

## 5. Saídas

### 5.1 Saída Primária

```rust
struct PatchResult {
    // Status geral da operação
    status: PatchStatus,
    
    // Patches que foram aplicados com sucesso
    applied: Vec<AppliedPatch>,
    
    // Patches que falharam
    failed: Vec<FailedPatch>,
    
    // Patches que foram ignorados (conflito)
    skipped: Vec<SkippedPatch>,
    
    // ID do backup criado (para undo)
    backup_id: Option<BackupId>,
    
    // Métricas da operação
    metrics: PatchMetrics,
}

enum PatchStatus {
    FullyApplied,      // Todos os patches aplicados
    PartiallyApplied,  // Alguns patches aplicados
    Failed,            // Nenhum patch aplicado
    Conflicts,         // Conflitos detectados
    ValidationFailed,  // Validação pós-aplicação falhou
}

struct AppliedPatch {
    patch_id: PatchId,
    file_path: FilePath,
    diff: Diff,
    applied_at: Timestamp,
    lines_changed: u32,
}

struct FailedPatch {
    patch_id: PatchId,
    file_path: FilePath,
    error: PatchError,
    original_content: Option<String>,
}

struct PatchMetrics {
    patches_parsed: u32,
    patches_validated: u32,
    patches_applied: u32,
    patches_failed: u32,
    total_lines_changed: u32,
    build_time_ms: u64,
    validation_time_ms: u64,
}
```

### 5.2 Saídas Secundárias

| Saída | Tipo | Descrição |
|---|---|---|
| `Diff` | Struct | Diff visual para exibição |
| `PatchLog` | Struct | Log detalhado da operação |
| `BackupInfo` | Struct | Informações do backup criado |

---

## 6. Fluxo Completo de Aplicação de um Patch

### 6.1 Visão Geral

```
┌─────────────────────────────────────────────────────────────────┐
│              FLUXO COMPLETO DE APLICAÇÃO DE PATCH                │
│                                                                  │
│  Input: RawResponse (resposta do LLM)                           │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Parse               │  Extrair blocos de patch      │
│  │ (Extract Patches)            │  da resposta                  │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Normalizar          │  Unificar formato             │
│  │ (Normalize)                  │  Limpar metadados             │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 3: Validar Sintaxe     │  Verificar estrutura          │
│  │ (Validate Structure)         │  do patch                     │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│           ┌─────┴─────┐                                        │
│           ▼           ▼                                        │
│      Válido     Inválido                                       │
│           │           │                                         │
│           │           ▼                                         │
│           │      Retornar erro                                  │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────────────────┐                               │
│  │ Passo 4: Verificar Arquivo   │  Ler conteúdo atual          │
│  │ (Read Current)               │  do arquivo alvo              │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 5: Verificar Conflito  │  Comparar SEARCH com atual   │
│  │ (Check Conflict)             │  Se divergir: conflito       │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│           ┌─────┴─────┐                                        │
│           ▼           ▼                                        │
│      Sem conflito  Conflito                                     │
│           │           │                                         │
│           │           ▼                                         │
│           │      Marcar skip                                    │
│           │      ou resolver                                    │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────────────────┐                               │
│  │ Passo 6: Criar Backup        │  Snapshot do arquivo         │
│  │ (Create Backup)              │  antes de modificar          │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 7: Aplicar Patch       │  Substituir SEARCH por       │
│  │ (Apply Patch)                │  REPLACE no conteúdo         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 8: Escrever Arquivo    │  Salvar novo conteúdo        │
│  │ (Write File)                 │  no disco                     │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 9: Validar AST         │  Tree-sitter parse check     │
│  │ (Validate AST)               │  Se falhar: rollback         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│           ┌─────┴─────┐                                        │
│           ▼           ▼                                        │
│      AST OK      AST Falhou                                     │
│           │           │                                         │
│           │           ▼                                         │
│           │      Rollback                                        │
│           │      Restaurar backup                                │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────────────────┐                               │
│  │ Passo 10: Registrar          │  Log da operação             │
│  │ (Log Operation)              │  Salvar no histórico         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  Output: PatchResult                                            │
└─────────────────────────────────────────────────────────────────┘
```

### 6.2 Detalhamento de Cada Passo

#### Passo 1: Parse

O Patch Engine extrai blocos de patch da resposta do LLM.

**Formatos Suportados:**

| Formato | Exemplo | Prioridade |
|---|---|---|
| SEARCH/REPLACE | ```patch ... ``` | Principal |
| Unified diff | --- a/file, +++ b/file | Alternativo |
| Full file | Arquivo inteiro entre markers | Fallback |

**Regras de Parse:**
1. Buscar blocos de código com lang="patch"
2. Se não encontrar, buscar markers SEARCH/REPLACE
3. Se não encontrar, buscar unified diff
4. Se não encontrar, tentar interpretar como full file
5. Se nada funcionar: reportar erro de parse

#### Passo 2: Normalizar

Cada patch extraído é normalizado:

```
patch_normalizado = {
    file_path: extrair_path(patch),
    search: limpar_whitespace(patch.search),
    replace: patch.replace,
    line_number: patch.line_number,
    format: patch.format,
}
```

**Normalizações:**
- Remover trailing whitespace do SEARCH
- Preservar indentação do REPLACE
- Normalizar line endings (CRLF → LF)
- Remover metadados extras do LLM

#### Passo 3: Validar Sintaxe

```
validar_sintaxe(patch):
    1. Verificar se file_path não está vazio
    2. Verificar se search não está vazio
    3. Verificar se replace é diferente de search
    4. Verificar se search contém conteúdo significativo
    5. Verificar se formato é suportado
    
    se qualquer verificação falhar:
        return Erro(InvalidPatch)
```

#### Passo 4: Verificar Arquivo

```
ler_arquivo(file_path):
    1. Verificar se arquivo existe
    2. Ler conteúdo completo
    3. Verificar se é legível
    4. Parsear AST (para validação futura)
    
    se arquivo não existe:
        se patch é full file:
            Criar arquivo novo
        senão:
            return Erro(FileNotFound)
```

#### Passo 5: Verificar Conflito

```
verificar_conflito(patch, conteudo_atual):
    1. Buscar search no conteudo_atual
    2. Se encontrado: sem conflito
    3. Se não encontrado:
        a. Buscar com tolerância de whitespace
        b. Buscar com tolerância de line ending
        c. Se ainda não: conflito
    
    se conflito:
        return Conflito {
            patch_id,
            expected: patch.search,
            actual: trecho_encontrado,
            suggestion: "O arquivo foi modificado externamente"
        }
```

#### Passo 6: Criar Backup

```
criar_backup(file_path, conteudo_atual):
    1. Gerar backup_id único
    2. Salvar em: .llamadev/backups/{backup_id}/{file_path}
    3. Salvar metadata: timestamp, file_path, hash
    4. Retornar backup_id
    
    backup_policy:
        always → sempre criar
        before_change → criar se conteúdo mudou
        none → não criar (perigoso)
```

#### Passo 7: Aplicar Patch

```
aplicar_patch(patch, conteudo_atual):
    match patch.format:
        SEARCH/REPLACE:
            1. Localizar patch.search em conteudo_atual
            2. Se encontrado na posição exata:
                novo_conteudo = conteudo_atual[:pos] + patch.replace + conteudo_atual[pos+len(search):]
            3. Se não encontrado: conflito
        
        Unified diff:
            1. Aplicar diff unificado
            2. Verificar resultado
        
        Full file:
            1. novo_conteudo = patch.replace
    
    return novo_conteudo
```

#### Passo 8: Escrever Arquivo

```
escrever_arquivo(file_path, novo_conteudo):
    1. Verificar se diretório existe
    2. Verificar permissões de escrita
    3. Escrever em arquivo temporário primeiro
    4. Renomear temporário para original (atômico no Windows via MoveFileEx)
    5. Verificar se escrita foi bem-sucedida
    
    atomicidade:
        tempfile = file_path + ".tmp"
        write(tempfile, novo_conteudo)
        rename(tempfile, file_path)  // Atômico no NTFS
```

#### Passo 9: Validar AST

```
validar_ast(file_path, novo_conteudo):
    1. Parsear com Tree-sitter
    2. Se parse OK: sucesso
    3. Se parse falhou:
        a. Identificar linha do erro
        b. Restaurar backup
        c. Reportar erro detalhado
        d. return Erro(ASTValidationFailed)
```

#### Passo 10: Registrar

```
registrar_operacao(patch_result):
    1. Salvar em SQLite:
       - patch_id
       - file_path
       - backup_id
       - diff
       - timestamp
       - status
    2. Publicar evento PatchApplied ou PatchFailed
    3. Atualizar cache de contexto
```

---

## 7. Como Validar um Patch antes da Aplicação

### 7.1 Validação em Camadas

```
┌─────────────────────────────────────────────────┐
│           PIPELINE DE VALIDAÇÃO                   │
│                                                  │
│  Camada 1: Validação de Formato                 │
│  ├── Patch tem file_path?                       │
│  ├── Patch tem search/replace?                  │
│  ├── Formato é suportado?                       │
│  └── Metadados são válidos?                     │
│                                                  │
│  Camada 2: Validação de Conteúdo                │
│  ├── Arquivo alvo existe?                       │
│  ├── Search está no arquivo?                    │
│  ├── Search é único (não múltiplas ocorrências)?│
│  └── Replace é diferente de search?             │
│                                                  │
│  Camada 3: Validação de Integridade             │
│  ├── Replace produz código válido?              │
│  ├── AST parse OK após aplicação?               │
│  ├── Não introduz erros novos?                  │
│  └── Preserva funcionalidade existente?         │
│                                                  │
│  Camada 4: Validação de Segurança               │
│  ├── Não deleta arquivo importante?             │
│  ├── Não modifica arquivo fora do projeto?      │
│  ├── Não introduz código malicioso?             │
│  └── Não sobrescreve config do sistema?         │
└─────────────────────────────────────────────────┘
```

### 7.2 Regras de Validação por Camada

| Camada | Regra | Ação se falhar |
|---|---|---|
| Formato | file_path vazio | Rejeitar patch |
| Formato | search vazio | Rejeitar patch |
| Formato | formato desconhecido | Tentar fallback |
| Conteúdo | arquivo não existe | Criar se full file, senão rejeitar |
| Conteúdo | search não encontrado | Marcar conflito |
| Conteúdo | search múltiplas ocorrências | Aplicar todas ou pedir esclarecimento |
| Conteúdo | replace = search | Ignorar patch (sem mudança) |
| Integridade | AST falhou | Rollback |
| Integridade | erros novos | Rollback |
| Segurança | arquivo crítico | Pedir confirmação |
| Segurança | path fora do projeto | Rejeitar |

### 7.3 Validação de Search

```
validar_search(patch, conteudo_atual):
    // Busca exata
    pos_exata = conteudo_atual.find(patch.search)
    if pos_exata is not None:
        return { found: true, position: pos_exata, match_type: "exact" }
    
    // Busca com tolerância de whitespace
    search_normalizado = normalizar_whitespace(patch.search)
    conteudo_normalizado = normalizar_whitespace(conteudo_atual)
    pos_normalizada = conteudo_normalizado.find(search_normalizado)
    if pos_normalizada is not None:
        return { found: true, position: pos_normalizada, match_type: "normalized" }
    
    // Busca por linhas significativas
    linhas_significativas = extrair_linhas_significativas(patch.search)
    linhas_encontradas = 0
    for linha in linhas_significativas:
        if linha in conteudo_atual:
            linhas_encontradas += 1
    
    if linhas_encontradas / len(linhas_significativas) > 0.8:
        return { found: true, position: None, match_type: "partial" }
    
    return { found: false }
```

### 7.4 Validação de Replace

```
validar_replace(patch, conteudo_atual):
    // Verificar se replace preserva estrutura básica
    novo_conteudo = aplicar_patch(patch, conteudo_atual)
    
    // Verificar se não perdeu imports importantes
    imports_originais = extrair_imports(conteudo_atual)
    imports_novos = extrair_imports(novo_conteudo)
    if imports_originais - imports_novos:
        return { valid: false, reason: "Perdeu imports importantes" }
    
    // Verificar se não perdeu definições públicas
    publics_originais = extrair_publics(conteudo_atual)
    publics_novos = extrair_publics(novo_conteudo)
    if publics_originais - publics_novos:
        return { valid: false, reason: "Perdeu definições públicas" }
    
    return { valid: true }
```

---

## 8. Como Tratar Conflitos

### 8.1 Definição de Conflito

Conflito ocorre quando o SEARCH do patch não corresponde ao conteúdo atual do arquivo.

### 8.2 Tipos de Conflito

| Tipo | Causa | Tratamento |
|---|---|---|
| Arquivo modificado externamente | Usuário editou entre geração e aplicação | Pedir novo patch |
| SEARCH desatualizado | LLM gerou patch para versão antiga | Re-gerar com contexto atual |
| Múltiplas ocorrências | SEARCH matcha em vários lugares | Especificar linha ou contexto |
| Arquivo deletado | Arquivo foi removido | Rejeitar patch |
| Arquivo renomeado | Arquivo foi renomeado | Buscar por conteúdo |

### 8.3 Fluxo de Tratamento

```
┌─────────────────────────────────────────────────┐
│           TRATAMENTO DE CONFLITO                  │
│                                                  │
│  Conflito detectado                              │
│       │                                          │
│       ▼                                          │
│  ┌──────────────────┐                           │
│  │ Tipo de conflito?│                           │
│  └───────┬──────────┘                           │
│          │                                       │
│    ┌─────┼─────┬──────────┐                    │
│    ▼     ▼     ▼          ▼                    │
│  Modificado Desatualizado Múltiplos Deletado    │
│    │     │     │          │                     │
│    ▼     ▼     ▼          ▼                     │
│  Retry  Retry  Specify  Reject                  │
│  w/new  w/new  location  patch                  │
│  ctx    ctx                                │
│                                                  │
└─────────────────────────────────────────────────┘
```

### 8.4 Estratégias de Resolução

#### 8.4.1 Retry com Contexto Atual

```
retry_com_contexto(patch):
    1. Ler conteúdo atual do arquivo
    2. Criar novo prompt:
       "O arquivo {path} foi modificado. 
        Conteúdo atual:
        ```
        {conteudo_atual}
        ```
        Gere um novo patch para fazer {objetivo}."
    3. Enviar ao LLM
    4. Receber novo patch
    5. Validar novo patch
    6. Aplicar se válido
```

#### 8.4.2 Especificar Localização

```
especificar_localizacao(patch, ocorrencias):
    // Se SEARCH aparece múltiplas vezes
    1. Listar todas as ocorrências
    2. Para cada ocorrência:
       - Mostrar linhas ao redor
       - Pedir ao usuário para escolher
    3. Ou: usar contexto adicional para desambiguar
```

#### 8.4.3 Rejeitar Patch

```
rejeitar_patch(patch, motivo):
    1. Registrar motivo da rejeição
    2. Notificar Agent Engine
    3. Agent Engine decide:
       a. Re-gerar patch
       b. Pedir干预 do usuário
       c. Abortar operação
```

### 8.5 Prevenção de Conflitos

| Medida | Descrição |
|---|---|
| Lock de arquivo | Bloquear arquivo durante operação |
| Verificação prévia | Comparar hash antes de aplicar |
| Contexto atualizado | Enviar conteúdo atual ao LLM |
| Operações atômicas | Escrever via temporário + rename |

---

## 9. Como Criar Backups Temporários

### 9.1 Estrutura de Backup

```
.llamadev/
├── backups/
│   ├── {session_id}/
│   │   ├── manifest.json          # Lista de backups
│   │   ├── {backup_id_1}/
│   │   │   ├── src/main.rs        # Cópia do arquivo
│   │   │   └── metadata.json      # Timestamp, hash, etc.
│   │   ├── {backup_id_2}/
│   │   │   ├── src/auth/login.rs
│   │   │   └── metadata.json
│   │   └── ...
```

### 9.2 Manifesto

```json
{
  "session_id": "abc123",
  "created_at": "2026-07-21T10:30:00Z",
  "backups": [
    {
      "backup_id": "bk_001",
      "file_path": "src/main.rs",
      "created_at": "2026-07-21T10:30:05Z",
      "original_hash": "sha256:abc...",
      "size_bytes": 1234,
      "patch_id": "patch_001"
    }
  ]
}
```

### 9.3 Política de Backup

| Política | Quando criar | Quando limpar |
|---|---|---|
| `always` | Sempre antes de modificar | Ao encerrar sessão |
| `before_change` | Apenas se conteúdo mudou | Ao encerrar sessão |
| `critical_files` | Apenas para arquivos críticos | Manual |
| `none` | Nunca (perigoso) | N/A |

### 9.4 Backup Atômico

```
criar_backup_atomico(file_path):
    1. Ler conteúdo atual
    2. Gerar hash do conteúdo
    3. Criar diretório de backup se não existe
    4. Escrever conteúdo em backup/{id}/{file_path}
    5. Escrever metadata.json
    6. Atualizar manifest.json
    7. Verificar integridade do backup
    
    atomicidade:
        Ler conteúdo atomicamente (se possível)
        Escrever em diretório temporário primeiro
        Renomear para destino final
```

### 9.5 Limpeza de Backups

```
limpar_backups(session_id):
    1. Verificar se sessão está ativa
    2. Se sessão encerrou:
       a. Manter backups por 24 horas
       b. Depois: comprimir
       c. Depois de 7 dias: deletar
    3. Se disco cheio:
       a. Deletar backups mais antigos primeiro
       b. Manter pelo menos 1 backup por arquivo
```

---

## 10. Como Desfazer Alterações (Undo)

### 10.1 Tipos de Undo

| Tipo | Escopo | Granularidade |
|---|---|---|
| Undo último patch | 1 patch | 1 arquivo |
| Undo sessão inteira | Todos os patches | Múltiplos arquivos |
| Undo específico | Patch por ID | 1 arquivo |

### 10.2 Fluxo de Undo

```
┌─────────────────────────────────────────────────┐
│              FLUXO DE UNDO                        │
│                                                  │
│  undo(patch_id ou session_id)                    │
│       │                                          │
│       ▼                                          │
│  ┌──────────────────┐                           │
│  │ Buscar backup    │                           │
│  │ correspondente   │                           │
│  └───────┬──────────┘                           │
│          │                                       │
│          ▼                                       │
│  ┌──────────────────┐                           │
│  │ Restaurar        │                           │
│  │ conteúdo original│                           │
│  └───────┬──────────┘                           │
│          │                                       │
│          ▼                                       │
│  ┌──────────────────┐                           │
│  │ Validar AST      │                           │
│  │ pós-restauração  │                           │
│  └───────┬──────────┘                           │
│          │                                       │
│          ▼                                       │
│  ┌──────────────────┐                           │
│  │ Registrar undo   │                           │
│  │ no histórico     │                           │
│  └───────┬──────────┘                           │
│          │                                       │
│          ▼                                       │
│  Output: UndoResult                             │
└─────────────────────────────────────────────────┘
```

### 10.3 Undo Específico

```
undo_patch(patch_id):
    1. Buscar patch no histórico
    2. Buscar backup correspondente
    3. Ler conteúdo do backup
    4. Verificar se arquivo atual ainda tem o patch aplicado
    5. Restaurar conteúdo do backup
    6. Validar AST
    7. Registrar undo
    8. Invalidar cache
```

### 10.4 Undo de Sessão

```
undo_session(session_id):
    1. Buscar todos os patches da sessão (ordem inversa)
    2. Para cada patch:
       a. Buscar backup
       b. Restaurar
       c. Validar
    3. Registrar undo em lote
    4. Invalidar cache
```

### 10.5 Undo Múltiplo (Stack)

```
undo_stack:
    [patch_3, patch_2, patch_1]  // Orem de aplicação
    
undo():
    patch = undo_stack.pop()  // patch_3
    restaurar(patch.backup_id)
    
undo():
    patch = undo_stack.pop()  // patch_2
    restaurar(patch.backup_id)
```

### 10.6 Limitações do Undo

| Limitação | Descrição | Mitigação |
|---|---|---|
| Backup não existe | Backup foi deletado | Manter backups por tempo mínimo |
| Arquivo modificado após patch | Undo poderia perder mudanças | Verificar hash antes de undo |
| Undo parcial | Apenas alguns patches desfeitos | Alertar usuário |
| Múltiplos autores | Outro usuário editou | Verificar conflito |

---

## 11. Como Recuperar após Falha

### 11.1 Tipos de Falha

| Tipo | Causa | Recuperação |
|---|---|---|
| Falha de parse | LLM gerou patch inválido | Pedir novo patch |
| Falha de aplicação | SEARCH não encontrado | Re-gerar com contexto atual |
| Falha de escrita | Disco cheio, permissão | Retry, reportar |
| Falha de AST | Patch corrompeu código | Rollback automático |
| Falha de validação | Lint/build falhou | Rollback + retry |
| Falha parcial | Alguns patches OK, outros não | Rollback dos falhos |

### 11.2 Fluxo de Recuperação

```
┌─────────────────────────────────────────────────┐
│           RECUPERAÇÃO APÓS FALHA                  │
│                                                  │
│  Falha detectada                                │
│       │                                          │
│       ▼                                          │
│  ┌──────────────────┐                           │
│  │ Tipo de falha?   │                           │
│  └───────┬──────────┘                           │
│          │                                       │
│    ┌─────┼─────┬──────────┬──────────┐         │
│    ▼     ▼     ▼          ▼          ▼         │
│  Parse  Apply  Write     AST       Valid       │
│    │     │     │          │          │          │
│    ▼     ▼     ▼          ▼          ▼          │
│  Retry  Retry  Retry+    Rollback   Rollback   │
│  patch  ctx    report    + retry    + retry    │
│                                                  │
│  Em todas as falhas:                            │
│  1. Registrar erro detalhadamente               │
│  2. Notificar Agent Engine                      │
│  3. Agent Engine decide próximo passo           │
│                                                  │
└─────────────────────────────────────────────────┘
```

### 11.3 Rollback

```
rollback(patch_result):
    // Se backup existe
    if patch_result.backup_id is not None:
        backup = carregar_backup(patch_result.backup_id)
        
        for patch in patch_result.applied:
            restaurar_arquivo(patch.file_path, backup[patch.file_path])
            validar_ast(patch.file_path)
        
        registrar_rollback(patch_result)
        return RollbackResult { success: true }
    
    // Se backup não existe
    else:
        // Não há como desfazer
        reportar_erro_irrecuperavel(patch_result)
        return RollbackResult { success: false, reason: "No backup" }
```

### 11.4 Retry com Contexto

```
retry_com_contexto(patch_falhou, erro):
    1. Ler conteúdo atual do arquivo
    2. Criar prompt de correção:
       "O patch anterior falhou.
        Erro: {erro}
        Conteúdo atual do arquivo:
        ```
        {conteudo_atual}
        ```
        Gere um novo patch correto."
    3. Enviar ao LLM
    4. Receber novo patch
    5. Validar e aplicar
    6. Se falhar novamente: reportar para humano
```

### 11.5 Recuperação Parcial

```
recuperacao_parcial(patch_result):
    // Alguns patches aplicaram, outros falharam
    
    // 1. Manter patches que aplicaram com sucesso
    patches_ok = patch_result.applied
    
    // 2. Reverter patches que falharam (já foram rollback)
    patches_falharam = patch_result.failed
    
    // 3. Reportar estado parcial
    return PartialRecovery {
        success: patches_ok,
        failed: patches_falharam,
        needs_human_intervention: len(patches_falharam) > 0
    }
```

---

## 12. Como Lidar com Múltiplos Arquivos

### 12.1 Desafio

O LLM pode gerar patches para múltiplos arquivos em uma única resposta.

### 12.2 Estratégias

| Estratégia | Descrição | Quando usar |
|---|---|---|
| Sequencial | Um arquivo por vez | Padrão, seguro |
| Paralelo | Múltiplos arquivos simultâneos | Performance |
| Transação | Todos ou nenhum | Atomicidade forte |

### 12.3 Aplicação Sequencial

```
aplicar_sequencial(patches):
    results = []
    backup_id = criar_backup_grupo(patches)
    
    for patch in patches:
        result = aplicar_patch(patch)
        results.append(result)
        
        if result.status == Failed:
            // Rollback de todos os patches anteriores
            rollback_grupo(backup_id, results)
            return GrupoResult { status: Failed }
    
    return GrupoResult { status: FullyApplied, results }
```

### 12.4 Aplicação em Transação

```
aplicar_transacao(patches):
    // Fase 1: Preparar (validar tudo)
    preparados = []
    for patch in patches:
        valido = validar_patch(patch)
        if not valido:
            abortar_transacao(preparados)
            return TransacaoResult { status: ValidationFailed }
        preparados.append(patch)
    
    // Fase 2: Backup (backup de todos)
    backup_id = criar_backup_grupo(preparados)
    
    // Fase 3: Aplicar (aplicar tudo)
    aplicados = []
    for patch in preparados:
        result = aplicar_patch(patch)
        aplicados.append(result)
    
    // Fase 4: Validar (validar tudo)
    for resultado in aplicados:
        valido = validar_ast(resultado.file_path)
        if not valido:
            rollback_grupo(backup_id, aplicados)
            return TransacaoResult { status: ValidationFailed }
    
    return TransaçãoResult { status: FullyApplied }
```

### 12.5 Ordem de Aplicação

```
ordem_aplicacao(patches):
    // Ordenar por:
    1. Arquivos menos modificados primeiro
    2. Arquivos com menos dependências primeiro
    3. Arquivos maiores por último
    
    // Justificativa:
    // - Aplicar arquivos pequenos primeiro permite
    //   rollback mais fácil se algo falhar
    // - Arquivos com mais dependências devem ser
    //   validados com mais cuidado
```

### 12.6 Rollback em Grupo

```
rollback_grupo(backup_id, resultados):
    // Restaurar todos os arquivos do backup
    backup = carregar_backup(backup_id)
    
    for resultado in resultados:
        if resultado.status == Applied:
            restaurar_arquivo(resultado.file_path, backup)
            validar_ast(resultado.file_path)
    
    registrar_rollback_grupo(backup_id, resultados)
```

---

## 13. Como Registrar Alterações

### 13.1 O que Registrar

| Campo | Descrição |
|---|---|
| patch_id | ID único do patch |
| session_id | Sessão que originou |
| file_path | Arquivo modificado |
| backup_id | Backup criado |
| diff | Mudança aplicada |
| status | Sucesso/falha |
| timestamp | Data/hora |
| error_message | Se falhou |
| duration_ms | Tempo de operação |
| lines_changed | Linhas adicionadas/removidas |
| model_id | Modelo que gerou |

### 13.2 Onde Registrar

| Destino | Dados | Propósito |
|---|---|---|
| SQLite | Todos os campos | Persistência |
| Log file | Resumo | Debug |
| Event Bus | Evento | Notificação |
| Memória | Histórico | Undo |

### 13.3 Schema de Registro

```sql
CREATE TABLE patch_history (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    file_path TEXT NOT NULL,
    backup_id TEXT,
    diff_text TEXT,
    status TEXT NOT NULL,
    error_message TEXT,
    created_at DATETIME NOT NULL,
    duration_ms INTEGER,
    lines_added INTEGER,
    lines_removed INTEGER,
    model_id TEXT,
    FOREIGN KEY (session_id) REFERENCES sessions(id)
);
```

### 13.4 Eventos de Registro

| Evento | Quando | Payload |
|---|---|---|
| `PatchParsed` | Após parse | patch_id, format, file_count |
| `PatchValidated` | Após validação | patch_id, valid, errors |
| `PatchBackupCreated` | Após backup | backup_id, file_path |
| `PatchApplied` | Após aplicação | patch_id, diff, duration |
| `PatchFailed` | Após falha | patch_id, error |
| `PatchRolledBack` | Após rollback | patch_id, reason |
| `PatchReverted` | Após undo | patch_id, undo_type |

---

## 14. Critérios para Aceitar ou Rejeitar um Patch

### 14.1 Critérios de Aceitação

| Critério | Obrigatório | Descrição |
|---|---|---|
| Formato válido | Sim | Patch tem estrutura correta |
| Arquivo existe | Sim | Arquivo alvo existe |
| Search encontrado | Sim | SEARCH matcha no arquivo |
| AST válido | Sim | Código resultante compila |
| Sem perda de funcionalidade | Sim | Imports e definições preservados |
| Intencionalidade clara | Não | Mudança faz sentido |

### 14.2 Critérios de Rejeição

| Critério | Ação |
|---|---|
| Formato inválido | Rejeitar imediatamente |
| Arquivo não existe (e não é full file) | Rejeitar |
| Search não encontrado | Marcar conflito |
| AST falhou após aplicação | Rollback + rejeitar |
| Perdeu imports importantes | Rollback + rejeitar |
| Perdeu definições públicas | Rollback + rejeitar |
| Modificou arquivo não-alvo | Rollback + rejeitar |
| Introduziu erros novos | Rollback + retry |

### 14.3 Árvore de Decisão

```
Patch recebido
    │
    ▼
┌──────────────────┐
│ Formato válido?  │──Não──→ REJEITAR
└───────┬──────────┘
        │ Sim
        ▼
┌──────────────────┐
│ Arquivo existe?  │──Não──→ REJEITAR (ou criar se full file)
└───────┬──────────┘
        │ Sim
        ▼
┌──────────────────┐
│ Search encontrado│──Não──→ CONFLITO
└───────┬──────────┘
        │ Sim
        ▼
┌──────────────────┐
│ Criar backup     │
└───────┬──────────┘
        │
        ▼
┌──────────────────┐
│ Aplicar patch    │
└───────┬──────────┘
        │
        ▼
┌──────────────────┐
│ Validar AST      │──Falhou──→ ROLLBACK + RETRY
└───────┬──────────┘
        │ OK
        ▼
┌──────────────────┐
│ Validar conteúdo │──Falhou──→ ROLLBACK + RETRY
└───────┬──────────┘
        │ OK
        ▼
    ACEITO
```

---

## 15. Possíveis Falhas e Estratégias de Recuperação

### 15.1 Matriz de Falhas

| Falha | Severidade | Recuperação | Max Retries |
|---|---|---|---|
| Parse inválido | Baixa | Pedir novo patch | 2 |
| SEARCH não encontrado | Média | Retry com contexto atual | 3 |
| Múltiplos SEARCH | Baixa | Desambiguar ou aplicar todos | 1 |
| Disco cheio | Alta | Reportar para usuário | 0 |
| Permissão negada | Alta | Reportar para usuário | 0 |
| AST falhou | Alta | Rollback + retry | 2 |
| Backup falhou | Crítica | Abortar operação | 0 |
| Rollback falhou | Crítica | Reportar para humano | 0 |
| Arquivo corrompido | Crítica | Restaurar do Git | 0 |
| Concurrent modification | Média | Re-validar e retry | 2 |

### 15.2 Fluxo de Recuperação por Severidade

#### Falha Baixa

```
falha_baixa(erro):
    1. Registrar erro
    2. Retornar erro para Agent Engine
    3. Agent Engine decide retry ou ignorar
    4. Não causar perda de dados
```

#### Falha Média

```
falha_media(erro):
    1. Registrar erro detalhado
    2. Verificar se backup existe
    3. Se backup existe: rollback automático
    4. Criar prompt de correção
    5. Retry (até max_retries)
    6. Se falhar novamente: reportar
```

#### Falha Alta

```
falha_alta(erro):
    1. Registrar erro CRÍTICO
    2. Rollback imediato
    3. Verificar integridade do backup
    4. Se backup OK: arquivo restaurado
    5. Se backup NÃO OK: reportar para humano
    6. NÃO tentar retry automaticamente
```

#### Falha Crítica

```
falha_critica(erro):
    1. Log CRÍTICO
    2. NÃO tentar rollback (pode piorar)
    3. Reportar imediatamente para humano
    4. Sugerir recuperação manual:
       - git checkout -- {file}
       - Restaurar de backup manual
    5. Pausar operações subsequentes
```

### 15.3 Métricas de Falha

| Métrica | Target | Ação se abaixo |
|---|---|---|
| Taxa de sucesso | >95% | Investigar padrões |
| Taxa de conflito | <5% | Melhorar contexto |
| Taxa de AST failure | <2% | Melhorar validação |
| Taxa de rollback | <3% | Melhorar patch quality |
| Tempo médio de recovery | <5s | Otimizar processos |

---

## 16. Melhorias Futuras

### 16.1 MF-01: Patch Learning

**Conceito**: A Patch Engine aprende padrões de patches bem-sucedidos.

**Implementação**:
- Analisar patches aceitos vs rejeitados
- Identificar padrões de sucesso
- Usar padrões para validar patches futuros
- Ajustar pesos de validação

### 16.2 MF-02: Conflict Resolution Assistido

**Conceito**: LLM auxilia na resolução de conflitos.

**Implementação**:
- Quando conflito detectado, enviar ao LLM:
  "O arquivo mudou. Conteúdo atual: {x}. Patch original: {y}. Resolva."
- LLM gera novo patch compatível
- Aplicar novo patch

### 16.3 MF-03: Patch Merging

**Conceito**: Combinar múltiplos patches de forma inteligente.

**Implementação**:
- Detectar patches que se sobrepõem
- Merge de patches compatíveis
- Rejeitar patches conflitantes
- Aplicar em transação

### 16.4 MF-04: Predictive Rollback

**Conceito**: Prever se patch vai falhar antes de aplicar.

**Implementação**:
- Analisar histórico de patches similares
- Estimar probabilidade de sucesso
- Se probabilidade baixa: pedir revisão
- Se probabilidade alta: aplicar diretamente

### 16.5 MF-05: Incremental AST Validation

**Conceito**: Validar AST incrementalmente durante aplicação.

**Implementation**:
- Parsear AST após cada SEARCH/REPLACE
- Detectar erro específico na linha
- Corrigir automaticamente se possível
- Rollback se não for possível

### 16.6 MF-06: Patch Templates

**Conceito**: Templates pré-definidos para padrões comuns.

**Implementação**:
- "Adicionar função": template com estrutura padrão
- "Remover função": template com cleanup
- "Renomear": template com busca e substituição
- "Refactor": template com movimentação

### 16.7 MF-07: Visual Diff Preview

**Conceito**: Mostrar diff antes de aplicar.

**Implementação**:
- Gerar diff visual
- Mostrar para usuário
- Pedir confirmação
- Aplicar se aprovado

### 16.8 MF-08: Patch Dependency Graph

**Conceito**: Grafo de dependências entre patches.

**Implementação**:
- Cada patch declara dependências
- Aplicar patches em ordem topológica
- Rollback em ordem reversa
- Detectar dependências circulares

---

## 17. Checklist de Qualidade

```
Antes de aceitar patch:
□ Formato é válido (SEARCH/REPLACE ou unified)
□ Arquivo alvo existe
□ SEARCH encontrado no arquivo
□ Backup criado com sucesso
□ Replace é diferente de search
□ AST válido após aplicação
□ Imports preservados
□ Definições públicas preservadas
□ Nenhum erro novo introduzido
□ Operação registrada no histórico
□ Evento publicado no Event Bus
```

---

**Fim do documento 005-PatchEngine.md**
