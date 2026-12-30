# LlamaDev — Workspace

**Versão:** 1.0.0  
**Data:** 2026-07-24  
**Status:** Implementado  
**Módulo:** Workspace  
**Responsável:** Software Architect

---

## Sumário

1. Objetivo
2. Princípios
3. Responsabilidades
4. Entradas
5. Saídas
6. Como Abrir um Projeto
7. Como Localizar Arquivos
8. Como Ler Arquivos
9. Como Salvar Arquivos
10. Como Criar Arquivos
11. Como Excluir Arquivos
12. Como Renomear Arquivos
13. Como Detectar Alterações Feitas Fora do LlamaDev
14. Quais Diretórios Devem ser Ignorados por Padrão
15. Como Tratar Arquivos Grandes
16. Como Tratar Arquivos Binários
17. Estratégias para Desempenho
18. Possíveis Falhas e Recuperação
19. Melhorias Futuras

---

## 1. Objetivo

### 1.1 Definição

O Workspace é a **única porta de entrada** para todo acesso ao sistema de arquivos do projeto. Nenhum outro módulo do LlamaDev lê, escreve, cria ou exclui arquivos diretamente — todos passam pelo Workspace.

### 1.2 Princípio Fundamental

**O Workspace é o gateway de I/O do projeto.** Ele centraliza, controla e audita todas as operações de arquivo, garantindo consistência, segurança e previsibilidade.

### 1.3 Por que Centralizar

| Problema sem centralização | Solução com Workspace |
|---|---|
| Módulos leem arquivos inconsistentemente | Leitura única e padronizada |
| Escrita concorrente causa corrupção | Lock de arquivo por operação |
|难以 rastrear quem modificou quê | Auditoria centralizada |
| Operações fora do LlamaDev causam surpresas | File watcher com notificação |
| Arquivos binários causam erros | Detecção e filtragem automática |
| Projetos grandes causam OOM | Lazy loading e streaming |

---

## 2. Princípios

### 2.1 Princípios Fundamentais

| # | Princípio | Descrição |
|---|---|---|
| P1 | Gateway único | Todo acesso ao FS passa pelo Workspace |
| P2 | Nunca sobrescrever sem confirmação | Escritas requerem validação |
| P3 | Nunca ler diretórios ignorados | Respeitar .gitignore e config |
| P4 | Operações previsíveis | Mesma operação = mesmo resultado |
| P5 | Consistência garantida | Leitura após escrita retorna novo valor |
| P6 | Auditoria completa | Toda operação é logada |
| P7 | Tolerância a falhas | Falha em uma operação não derruba o sistema |
| P8 | Performance consciente | Lazy I/O, cache, streaming |

### 2.2 Regras Não Negociáveis

| Regra | Consequência de Violação |
|---|---|
| Sempre usar Workspace para ler | Ler versão desatualizada |
| Sempre usar Workspace para escrever | Perda de dados |
| Sempre validar path antes de operar | Acesso a arquivo errado |
| Sempre criar backup antes de escrever | Perda irrecuperável |
| Sempre registrar operação | Impossível de audit |

---

## 3. Responsabilidades

### 3.1 Responsabilidades Principais

| ID | Responsabilidade | Prioridade |
|---|---|---|
| R1 | Abrir e gerenciar projeto | P0 |
| R2 | Localizar arquivos por padrão | P0 |
| R3 | Ler arquivos com cache | P0 |
| R4 | Salvar arquivos com backup | P0 |
| R5 | Criar arquivos e diretórios | P0 |
| R6 | Excluir arquivos com confirmação | P0 |
| R7 | Renomear arquivos atomicamente | P1 |
| R8 | Detectar alterações externas | P1 |
| R9 | Filtrar diretórios ignorados | P0 |
| R10 | Tratar arquivos grandes | P1 |
| R11 | Detectar e isolar binários | P1 |
| R12 | Fornecer cache de leitura | P1 |
| R13 | Gerenciar locks de arquivo | P1 |
| R14 | Fornecer métricas de I/O | P2 |

### 3.2 Responsabilidades que NÃO são do Workspace

| Responsabilidade | Módulo Responsável |
|---|---|
| Decidir quais arquivos são relevantes | Context Engine |
| Parsear conteúdo de arquivos | Tree-sitter (via módulos específicos) |
| Criar patches | Patch Engine |
| Versionar com Git | Git Engine |
| Indexar projeto | Project Indexer |
| Monitorar builds | Build Engine |

---

## 4. Entradas

### 4.1 Entradas Primárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `ProjectPath` | PathBuf | Caminho raiz do projeto |
| `FilePath` | PathBuf | Caminho do arquivo alvo |
| `FileContent` | String/Bytes | Conteúdo para escrita |
| `OperationType` | Enum | Tipo de operação |

### 4.2 Entradas Secundárias

| Entrada | Tipo | Descrição |
|---|---|---|
| `GlobPattern` | String | Padrão para busca de arquivos |
| `SearchQuery` | String | Busca por conteúdo |
| `FileFilter` | Struct | Filtros de exclusão/inclusão |
| `LockMode` | Enum | Modo de lock: shared, exclusive |

### 4.3 Configurações

| Config | Tipo | Default | Descrição |
|---|---|---|---|
| `ignored_directories` | Vec | .git, node_modules, etc. | Diretórios a ignorar |
| `ignored_patterns` | Vec | (configurável) | Padrões extras |
| `max_file_size` | u64 | 10MB | Tamanho máximo para leitura |
| `cache_enabled` | bool | true | Habilitar cache |
| `cache_ttl` | Duration | 5min | TTL do cache |
| `backup_enabled` | bool | true | Habilitar backup |
| `backup_directory` | Path | .llamadev/backups | Diretório de backups |

---

## 5. Saídas

### 5.1 Saídas Primárias

| Saída | Tipo | Descrição |
|---|---|---|
| `FileContent` | String | Conteúdo lido |
| `FileMetadata` | Struct | Metadados do arquivo |
| `FileList` | Vec | Lista de arquivos encontrados |
| `OperationResult` | Struct | Resultado da operação |
| `Diff` | Struct | Mudança detectada |

### 5.2 Metadados de Arquivo

```rust
struct FileMetadata {
    path: PathBuf,
    size: u64,
    mime_type: String,
    is_binary: bool,
    last_modified: DateTime,
    hash: String,           // SHA-256 do conteúdo
    encoding: String,       // UTF-8, ASCII, etc.
    line_count: u32,
    language: Option<String>, // Rust, Python, etc.
}
```

### 5.3 Resultado de Operação

```rust
struct OperationResult {
    success: bool,
    operation: OperationType,
    file_path: PathBuf,
    backup_id: Option<BackupId>,
    duration_ms: u64,
    error: Option<WorkspaceError>,
}
```

---

## 6. Como Abrir um Projeto

### 6.1 Processo de Abertura

```
┌─────────────────────────────────────────────────────────────────┐
│              PROCESSO DE ABERTURA DE PROJETO                     │
│                                                                  │
│  Input: ProjectPath                                              │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Validar Path        │  Verificar se path existe     │
│  │                              │  Verificar se é diretório     │
│  │                              │  Verificar permissões         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Detectar Tipo       │  Identificar tipo de projeto  │
│  │                              │  Cargo.toml → Rust            │
│  │                              │  package.json → Node          │
│  │                              │  *.csproj → .NET              │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 3: Carregar Config     │  Ler .llamadev/config.toml   │
│  │                              │  Merge com defaults           │
│  │                              │  Aplicar .gitignore           │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 4: Inicializar Cache   │  Criar cache em memória       │
│  │                              │  Carregar cache existente     │
│  │                              │  Se não existe: criar novo    │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 5: Configurar Watcher  │  Iniciar file watcher         │
│  │                              │  Registrar callbacks          │
│  │                              │  Filtrar diretórios ignorados │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 6: Indexar Estrutura   │  Mapear árvore de diretórios  │
│  │                              │  Contar arquivos              │
│  │                              │  Classificar por linguagem    │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  Output: Workspace aberto e pronto                              │
└─────────────────────────────────────────────────────────────────┘
```

### 6.2 Validação do Projeto

```
validar_projeto(project_path):
    1. Verificar se path existe
       → Se não: erro ProjectNotFound
    
    2. Verificar se é diretório
       → Se não: erro NotADirectory
    
    3. Verificar permissões de leitura
       → Se não: erro PermissionDenied
    
    4. Verificar se não está vazio
       → Se vazio: warn EmptyProject
    
    5. Verificar se não é subdiretório de outro projeto
       → Se sim: warn NestedProject
```

### 6.3 Detecção de Tipo

| Arquivo | Tipo | Config Padrão |
|---|---|---|
| Cargo.toml | Rust | target/, *.rs |
| package.json | Node | node_modules/, dist/ |
| *.csproj | .NET | bin/, obj/, *.user |
| CMakeLists.txt | C/C++ | build/, *.o |
| pyproject.toml | Python | __pycache__/, *.pyc |
| go.mod | Go | bin/, *.test |
| Nenhum | Genérico | (config padrão) |

### 6.4 Configuração do Projeto

```toml
# .llamadev/config.toml (exemplo)

[workspace]
ignored_directories = [".git", "node_modules", "target"]
max_file_size_mb = 10
cache_enabled = true

[context]
max_files = 10
max_tokens = 24000

[build]
auto_build = true
build_command = "cargo build"
test_command = "cargo test"
```

---

## 7. Como Localizar Arquivos

### 7.1 Estratégias de Localização

| Estratégia | Descrição | Performance |
|---|---|---|
| Glob pattern | Busca por padrão de nome | Rápida |
| Content search | Busca por conteúdo | Lenta |
| Metadata search | Busca por metadados | Rápida |
| Hybrid | Combinação | Moderada |

### 7.2 Localização por Glob

```
localizar_por_glob(pattern):
    1. Validar pattern
    2. Buscar no diretório raiz
    3. Filtrar diretórios ignorados
    4. Retornar matches
    
    Exemplos:
    - "src/**/*.rs" → todos os .rs em src/
    - "*.toml" → todos os .toml na raiz
    - "tests/**" → tudo em tests/
```

### 7.3 Localização por Conteúdo

```
localizar_por_conteudo(query):
    1. Buscar em cache primeiro
    2. Se não encontrou: buscar no disco
    3. Para cada arquivo (que não está ignorado):
       a. Ler conteúdo
       b. Buscar query
       c. Se encontrou: adicionar à lista
    4. Retornar lista com posições
    
    Otimização:
    - Usar índice invertido (Project Indexer)
    - Buscar apenas em arquivos de texto
    - Limitar número de arquivos examinados
```

### 7.4 Localização por Metadados

```
localizar_por_metadata(filtros):
    1. Usar cache de metadados
    2. Filtrar por: linguagem, tamanho, data, etc.
    3. Retornar matches
    
    Filtros suportados:
    - language: "rust", "python", etc.
    - min_size, max_size
    - modified_after, modified_before
    - is_binary: true/false
```

### 7.5 Cache de Localização

```
cache_localizacao:
    - Glob patterns → resultados
    - TTL: 30 segundos
    - Invalidado quando: arquivo criado/deletado/renomeado
```

---

## 8. Como Ler Arquivos

### 8.1 Processo de Leitura

```
┌─────────────────────────────────────────────────────────────────┐
│              PROCESSO DE LEITURA DE ARQUIVO                      │
│                                                                  │
│  Input: FilePath                                                 │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Validar Path        │  Verificar path válido        │
│  │                              │  Verificar não é diretório    │
│  │                              │  Verificar não está ignorado  │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Verificar Cache     │  Buscar em L1/L2             │
│  │                              │  Se hit: retornar cache       │
│  │                              │  Se miss: continuar           │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│           ┌─────┴─────┐                                        │
│           ▼           ▼                                        │
│      Cache Hit   Cache Miss                                     │
│           │           │                                         │
│           ▼           ▼                                         │
│      Retornar   ┌──────────────────┐                           │
│      cache      │ Passo 3: Ler     │                           │
│                 │ do disco         │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 4: Detectar│                           │
│                 │ binário          │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                   ┌─────┴─────┐                                │
│                   ▼           ▼                                │
│               Binário    Texto                                 │
│                   │           │                                 │
│                   ▼           ▼                                 │
│              Retornar   ┌──────────────────┐                   │
│              metadata   │ Passo 5: Salvar  │                   │
│                         │ em cache         │                   │
│                         └───────┬──────────┘                   │
│                                 │                               │
│                                 ▼                               │
│                         Retornar conteúdo                       │
└─────────────────────────────────────────────────────────────────┘
```

### 8.2 Validação Antes de Ler

```
validar_leitura(file_path):
    1. Verificar se path é absoluto ou relativo
    2. Se relativo: resolver contra project_root
    3. Verificar se path está dentro do projeto
       → Se não: erro PathOutsideProject
    4. Verificar se arquivo existe
       → Se não: erro FileNotFound
    5. Verificar se não é diretório
       → Se sim: erro IsADirectory
    6. Verificar se não está ignorado
       → Se sim: erro FileIgnored
    7. Verificar tamanho
       → Se > max_file_size: erro FileTooLarge
    8. Verificar permissões
       → Se sem permissão: erro PermissionDenied
```

### 8.3 Cache de Leitura

```
cache_leitura:
    - Chave: file_path + last_modified
    - Valor: FileContent + FileMetadata
    - TTL: 5 minutos
    - Invalidado quando:
      - Arquivo modificado (via watcher)
      - Operação de escrita no mesmo arquivo
      - TTL expirado
    - Max entries: 1000
    - Max size: 100MB
```

### 8.4 Leitura de Arquivos Grandes

```
ler_arquivo_grande(file_path):
    1. Verificar tamanho
    2. Se > threshold (ex: 1MB):
       a. Ler em chunks
       b. Streaming para consumidor
       c. Não cache completo
    3. Se > hard_limit (ex: 10MB):
       a. Não ler inteiro
       b. Retornar apenas metadata
       c. Permitir leitura parcial
```

### 8.5 Leitura Parcial

```
ler_parcial(file_path, offset, limit):
    1. Abrir arquivo
    2. Seek para offset
    3. Ler limit bytes/linhas
    4. Retornar trecho
    5. Não atualizar cache (pois é parcial)
    
    Uso: Context Engine extraindo trecho relevante
```

---

## 9. Como Salvar Arquivos

### 9.1 Processo de Escrita

```
┌─────────────────────────────────────────────────────────────────┐
│              PROCESSO DE ESCRITA DE ARQUIVO                      │
│                                                                  │
│  Input: FilePath + FileContent                                  │
│         │                                                        │
│         ▼                                                        │
│  ┌──────────────────────────────┐                               │
│  │ Passo 1: Validar Operação    │  Verificar path válido        │
│  │                              │  Verificar conteúdo não vazio │
│  │                              │  Verificar permissões         │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 2: Obter Lock          │  Adquirir lock exclusivo      │
│  │                              │  Se lock ocupado: aguardar    │
│  │                              │  timeout ou erro               │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 3: Ler Conteúdo Atual  │  Para backup e comparação    │
│  │                              │  Calcular hash do atual       │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 4: Criar Backup        │  Snapshot do conteúdo atual  │
│  │                              │  Salvar em .llamadev/backups  │
│  │                              │  Registrar no manifest        │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│                 ▼                                                │
│  ┌──────────────────────────────┐                               │
│  │ Passo 5: Comparar            │  Calcular diff               │
│  │                              │  Se sem mudança: skip         │
│  │                              │  Se com mudança: continuar    │
│  └──────────────┬───────────────┘                               │
│                 │                                                │
│           ┌─────┴─────┐                                        │
│           ▼           ▼                                        │
│      Sem mudança  Com mudança                                   │
│           │           │                                         │
│           ▼           ▼                                         │
│      Retornar   ┌──────────────────┐                           │
│      OK         │ Passo 6: Escrever│                           │
│                 │ via temporário   │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 7: Rename  │                           │
│                 │ atômico          │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 8: Validar │                           │
│                 │ escrita          │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 9: Atualizar│                          │
│                 │ cache            │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 10: Liberar│                          │
│                 │ lock             │                           │
│                 └───────┬──────────┘                           │
│                         │                                       │
│                         ▼                                       │
│                 ┌──────────────────┐                           │
│                 │ Passo 11: Log    │                           │
│                 │ operação         │                           │
│                 └──────────────────┘                           │
│                         │                                       │
│                         ▼                                       │
│  Output: OperationResult                                       │
└─────────────────────────────────────────────────────────────────┘
```

### 9.2 Escrita Atômica

```
escrita_atomica(file_path, content):
    1. Criar arquivo temporário no mesmo diretório
       tempfile = file_path + ".llamadev.tmp"
    
    2. Escrever conteúdo no temporário
       write(tempfile, content)
    
    3. Verificar escrita
       verify(tempfile, content)
    
    4. Rename atômico (no Windows: MoveFileEx com flag)
       rename(tempfile, file_path)
    
    5. Verificar rename
       verify(file_path, content)
    
    atomicidade:
        - Se falhar no passo 2: temporário fica órfão, limpar
        - Se falhar no passo 4: original intacto, temporário órfão
        - Se falhar no passo 5: arquivo pode estar corrompido, restaurar backup
```

### 9.3 Comparação Antes de Escrever

```
comparar_escrita(file_path, new_content):
    1. Ler conteúdo atual (se existe)
    2. Se arquivo não existe:
       → Operação é criação, sempre escrever
    3. Se arquivo existe:
       a. Comparar hash: new_content.hash vs current.hash
       b. Se iguais: skip (sem mudança)
       c. Se diferentes: escrever
    4. Retornar resultado da comparação
```

### 9.4 Backup Antes de Escrever

```
backup_escrita(file_path):
    1. Verificar se backup está habilitado
    2. Se sim:
       a. Ler conteúdo atual
       b. Gerar backup_id
       c. Salvar em .llamadev/backups/{id}/{relative_path}
       d. Atualizar manifest
       e. Retornar backup_id
    3. Se não:
       a. Retornar None
```

### 9.5 Lock de Arquivo

```
lock_exclusivo(file_path):
    1. Verificar se arquivo já está locked
    2. Se sim: aguardar com timeout (default: 30s)
    3. Se timeout: erro LockTimeout
    4. Se livre: adquirir lock
    5. Registrar lock em tabela de locks
    6. Retornar lock_id

liberar_lock(file_path):
    1. Verificar se lock existe e é nosso
    2. Se sim: remover da tabela
    3. Se não: erro LockNotOwned
```

---

## 10. Como Criar Arquivos

### 10.1 Processo de Criação

```
criar_arquivo(file_path, content):
    1. Validar path
       - Path dentro do projeto?
       - Diretório pai existe?
       - Arquivo não existe já?
    
    2. Criar diretórios pai (se necessário)
       mkdir_parents(file_path.parent)
    
    3. Criar arquivo
       write(file_path, content)
    
    4. Atualizar cache
       cache.put(file_path, content)
    
    5. Notificar watcher
       watcher.notify_created(file_path)
    
    6. Registrar operação
       log("created", file_path)
```

### 10.2 Criação de Diretórios

```
criar_diretorio(dir_path):
    1. Verificar se já existe
    2. Se não existe:
       a. Criar recursivamente (mkdir -p)
       b. Registrar operação
    3. Se existe:
       a. Warn DirectoryAlreadyExists
       b. Retornar OK
```

### 10.3 Validação de Criação

| Verificação | Ação se falhar |
|---|---|
| Path dentro do projeto | Erro PathOutsideProject |
| Diretório pai não existe | Criar diretórios pai |
| Arquivo já existe | Erro FileAlreadyExists |
| Permissão negada | Erro PermissionDenied |
| Disco cheio | Erro DiskFull |

---

## 11. Como Excluir Arquivos

### 11.1 Processo de Exclusão

```
excluir_arquivo(file_path, confirmacao):
    1. Validar operação
       - Arquivo existe?
       - Não é diretório? (ou confirmacao_remover_diretorio)
       - Não está protegido?
    
    2. Verificar confirmação
       - Se required e não fornecida: erro ConfirmationRequired
       - Se auto_confirm: continuar
    
    3. Criar backup (sempre antes de excluir)
       - Backup do arquivo completo
       - Registrar no manifest
    
    4. Excluir arquivo
       delete(file_path)
    
    5. Limpar cache
       cache.remove(file_path)
    
    6. Notificar watcher
       watcher.notify_deleted(file_path)
    
    7. Registrar operação
       log("deleted", file_path, backup_id)
```

### 11.2 Proteção contra Exclusão

| Arquivo | Proteção | Ação |
|---|---|---|
| .gitignore | Crítico | Rejeitar exclusão |
| Cargo.toml / package.json | Crítico | Pedir confirmação dupla |
| Arquivos de config do projeto | Alto | Pedir confirmação |
| Arquivos de build | Médio | Pedir confirmação |
| Arquivos de teste | Médio | Pedir confirmação |
| Código fonte | Baixo | Confirmação padrão |
| Arquivos temporários | Nenhum | Exclusão livre |

### 11.3 Exclusão Segura

```
exclusao_segura(file_path):
    1. Ler e salvar em backup
    2. Sobrescrever conteúdo com zeros (opcional)
    3. Excluir arquivo
    4. Verificar exclusão
    5. Registrar operação com timestamp
    
    justificativa:
        - Backup permite recuperação
        - Sobrescrever previne recuperação por data recovery
        - Verificação confirma exclusão
```

---

## 12. Como Renomear Arquivos

### 12.1 Processo de Renomeação

```
renomear_arquivo(old_path, new_path):
    1. Validar operação
       - old_path existe?
       - new_path não existe?
       - Ambos dentro do projeto?
       - Mesmo diretório? (ou criar novo dir)
    
    2. Criar backup de old_path
    
    3. Verificar se conteúdo muda (não deve)
       - Se muda: warn UnexpectedContentChange
    
    4. Renomear atomicamente
       rename(old_path, new_path)
    
    5. Atualizar cache
       cache.move(old_path, new_path)
    
    6. Atualizar watcher
       watcher.update_watch(old_path, new_path)
    
    7. Registrar operação
       log("renamed", old_path, new_path)
```

### 12.2 Renomeação Segura

```
renomeacao_segura(old_path, new_path):
    1. Criar backup de old_path
    2. Copiar old_path para new_path
    3. Verificar cópia (hash)
    4. Excluir old_path
    5. Verificar exclusão
    6. Se tudo OK: sucesso
    7. Se falhou: restaurar backup
    
    atomicidade:
        - Se falhar no passo 4: original e cópia existem
        - Se falhar no passo 5: cópia existe, original excluído
        - Em caso de falha: verificar integridade e decidir
```

### 12.3 Atualização de Referências

```
atualizar_referencias(old_path, new_path):
    // Opcional: atualizar referências em outros arquivos
    // Exemplo: imports, referências em config
    
    1. Buscar referências a old_path em todos os arquivos
    2. Para cada referência encontrada:
       a. Criar patch para atualizar
       b. Aplicar patch
       c. Validar
    3. Registrar atualizações
```

---

## 13. Como Detectar Alterações Feitas Fora do LlamaDev

### 13.1 File Watcher

O Workspace mantém um file watcher que monitora o diretório do projeto.

```
┌─────────────────────────────────────────────────────────────────┐
│                    FILE WATCHER                                  │
│                                                                  │
│  ┌──────────────────┐                                          │
│  │ OS File Watcher  │  Windows: ReadDirectoryChangesW          │
│  │ (native)         │  Linux: inotify                          │
│  │                  │  macOS: FSEvents                         │
│  └────────┬─────────┘                                          │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────┐                                          │
│  │ Event Filter     │  Filtrar:                                │
│  │                  │  - Diretórios ignorados                  │
│  │                  │  - Arquivos ignorados                    │
│  │                  │  - Arquivos muito grandes                │
│  └────────┬─────────┘                                          │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────┐                                          │
│  │ Event Processor  │  Classificar:                            │
│  │                  │  - Created                               │
│  │                  │  - Modified                              │
│  │                  │  - Deleted                               │
│  │                  │  - Renamed                               │
│  └────────┬─────────┘                                          │
│           │                                                      │
│           ▼                                                      │
│  ┌──────────────────┐                                          │
│  │ Event Dispatcher │  Notificar módulos interessados:         │
│  │                  │  - Context Engine (invalidar cache)       │
│  │                  │  - Project Indexer (atualizar índice)     │
│  │                  │  - Semantic Search (regenerar embeddings) │
│  └──────────────────┘                                          │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 13.2 Tipos de Evento

| Evento | Descrição | Ação |
|---|---|---|
| `FileCreated` | Novo arquivo detectado | Adicionar ao índice |
| `FileModified` | Arquivo modificado | Invalidar cache, re-indexar |
| `FileDeleted` | Arquivo excluído | Remover do índice |
| `FileRenamed` | Arquivo renomeado | Atualizar referências |
| `FileMoved` | Arquivo movido | Atualizar referências |

### 13.3 Tratamento de Conflitos

```
tratar_conflito_externo(file_path, evento):
    1. Verificar se LlamaDev tem operação pendente no arquivo
    2. Se não tem: aplicar mudança externa normalmente
    3. Se tem:
       a. Comparar conteúdo LlamaDev vs externo
       b. Se idênticos: ignorar
       c. Se diferentes:
          - Log de conflito
          - Manter versão externa (usuário tem precedência)
          - Notificar módulos sobre conflito
          - Sugerir merge manual se necessário
```

### 13.4 Debounce

```
// Muitas mudanças rápidas (ex: build output)
// Agrupar em batch para evitar processamento excessivo

debounce_config:
    delay: 100ms
    max_batch_size: 100
    strategy: "last_write_wins"
```

---

## 14. Quais Diretórios Devem ser Ignorados por Padrão

### 14.1 Padrão Absoluto

Sempre ignorados:

| Diretório | Razão |
|---|---|
| `.git/` | Metadados Git |
| `.svn/` | Metadados SVN |
| `.hg/` | Metadados Mercurial |
| `.llamadev/` | Dados internos do LlamaDev |
| `.DS_Store` | macOS metadata |
| `Thumbs.db` | Windows metadata |

### 14.2 Padrão por Linguagem

| Linguagem | Diretórios Ignorados |
|---|---|
| Rust | `target/` |
| Node.js | `node_modules/`, `dist/`, `build/` |
| Python | `__pycache__/`, `.venv/`, `venv/`, `*.pyc` |
| .NET | `bin/`, `obj/`, `.vs/`, `*.user` |
| Java | `build/`, `.gradle/`, `target/` |
| Go | `bin/`, `vendor/` |
| C/C++ | `build/`, `cmake-build-*/`, `*.o` |

### 14.3 Padrão por Build System

| Build System | Diretórios Ignorados |
|---|---|
| Cargo | `target/` |
| npm/yarn | `node_modules/` |
| Maven | `target/` |
| Gradle | `build/`, `.gradle/` |
| CMake | `build/`, `CMakeFiles/` |
| MSBuild | `bin/`, `obj/`, `.vs/` |

### 14.4 Configuração Customizada

```toml
# .llamadev/config.toml

[workspace.ignores]
# Adicionar diretórios extras
extra = ["tmp/", "logs/", "coverage/"]

# Não ignorar (override)
never_ignore = ["docs/important/"]

# Padrões glob customizados
patterns = ["*.log", "*.tmp", "*.bak"]
```

### 14.5 Respeitar .gitignore

O Workspace respeita o `.gitignore` do projeto:

```
carregar_gitignore(project_path):
    1. Ler .gitignore se existe
    2. Parsear padrões
    3. Combinar com ignores do LlamaDev
    4. Prioridade: .gitignore > config > padrão
    5. Cache de gitignore parseado
```

---

## 15. Como Tratar Arquivos Grandes

### 15.1 Classificação

| Tamanho | Categoria | Ação |
|---|---|---|
| <100KB | Pequeno | Leitura completa, cache |
| 100KB-1MB | Médio | Leitura completa, cache com TTL menor |
| 1MB-10MB | Grande | Leitura parcial, sem cache completo |
| >10MB | Enorme | Metadata apenas, streaming |

### 15.2 Estratégias para Arquivos Grandes

#### Leitura Parcial

```
ler_grande(file_path):
    1. Verificar tamanho
    2. Se > 1MB:
       a. Ler apenas primeiras 1000 linhas
       b. Ler apenas metadados
       c. Oferecer leitura parcial ao consumidor
    3. Se > 10MB:
       a. Não ler automaticamente
       b. Retornar apenas metadata
       c. Permitir seek + read manual
```

#### Streaming

```
stream_grande(file_path):
    1. Abrir arquivo
    2. Criar stream de chunks
    3. Cada chunk: 64KB
    4. Consumer processa chunk por chunk
    5. Sem carregar tudo na memória
```

#### Lazy Loading

```
lazy_load(file_path):
    1. Carregar apenas metadata
    2. Conteúdo carregado sob demanda
    3. Cache de trechos acessados
    4. Eviction de trechos não acessados
```

### 15.3 Otimização para Arquivos de Código

```
// Arquivos de código raramente são grandes
// Mas se forem (ex: arquivo gerado), otimizar:

otimizar_codigo_grande(file_path):
    1. Verificar se é arquivo gerado
       - Se sim: ignorar para context
       - Se não: continuar
    2. Parsear AST
    3. Extrair apenas definições (funções, classes)
    4. Ignorar implementações longas
    5. Retornar resumo estruturado
```

---

## 16. Como Tratar Arquivos Binários

### 16.1 Detecção

```
detectar_binario(file_path):
    1. Verificar extensão
       - Extenções binárias conhecidas: .exe, .dll, .so, .png, .jpg, etc.
    2. Ler primeiros 8KB
    3. Verificar se contém bytes nulos
       - Se sim: provavelmente binário
    4. Verificar encoding
       - Se não é UTF-8/ASCII: provavelmente binário
    5. Retornar classificação
    
    classificacao:
        - Text: pode ler e processar
        - Binary: não pode processar como texto
        - Unknown: tratar como binário por segurança
```

### 16.2 Extensões Binárias Conhecidas

| Categoria | Extensões |
|---|---|
| Imagens | .png, .jpg, .jpeg, .gif, .bmp, .ico, .svg (às vezes) |
| Áudio | .mp3, .wav, .ogg, .flac |
| Vídeo | .mp4, .avi, .mkv, .mov |
| Compactados | .zip, .tar, .gz, .7z, .rar |
| Executáveis | .exe, .dll, .so, .dylib, .o |
| Documentos | .pdf, .doc, .docx, .xls |
| Dados binários | .bin, .dat, .db |

### 16.3 Tratamento

| Operação | Binário | Ação |
|---|---|---|
| Leitura | Sim | Não ler conteúdo, apenas metadata |
| Escrita | Sim | Rejeitar (não escrever binários) |
| Busca por conteúdo | Sim | Pular arquivo |
| Busca por nome | Sim | Permitir |
| Patch | Sim | Rejeitar |
| Indexação | Sim | Indexar metadata apenas |
| Cache | Sim | Não cachear conteúdo |

### 16.4 Exceções

| Exceção | Tratamento |
|---|---|
| .svg | Ler como texto (é XML) |
| .json | Ler como texto (pode ser binário-encapsulado) |
| Arquivo sem extensão | Detectar por conteúdo |

---

## 17. Estratégias para Desempenho

### 17.1 Cache Multi-Nível

```
┌─────────────────────────────────────────────────────┐
│                CACHE HIERARCHY                       │
│                                                      │
│  L1: In-Memory LRU Cache                            │
│  ├── Velocidade: ~1μs                               │
│  ├── Capacidade: 1000 arquivos ou 100MB             │
│  ├── TTL: 5 minutos                                │
│  └── Invalidação: file watcher                      │
│                                                      │
│  L2: Metadata Cache                                 │
│  ├── Velocidade: ~10μs                              │
│  ├── Capacidade: ilimitada                          │
│  ├── TTL: 1 hora                                    │
│  └── Invalidação: file watcher                      │
│                                                      │
│  L3: Disk Cache (SQLite)                            │
│  ├── Velocidade: ~1ms                               │
│  ├── Capacidade: ilimitada                          │
│  ├── TTL: 24 horas                                  │
│  └── Invalidação: manual                            │
└─────────────────────────────────────────────────────┘
```

### 17.2 Batch Operations

```
// Em vez de ler 100 arquivos individualmente:
batch_read(file_paths):
    1. Agrupar por diretório
    2. Ler diretório inteiro (readdir)
    3. Filtrar arquivos solicitados
    4. Retornar em lote
    
    economia: 100 syscalls → 1 syscall
```

### 17.3 Lazy Indexation

```
// Não indexar tudo no startup
lazy_index(project_path):
    1. Indexar apenas estrutura de diretórios (rápido)
    2. Indexar conteúdo sob demanda
    3. Manter índice incremental
    4. Background indexing para arquivos não acessados
```

### 17.4 Prefetching

```
// Antecipar leituras baseado em padrões
prefetch(file_path):
    1. Analisar padrão de acesso
    2. Prever próximos arquivos prováveis
    3. Carregar em background
    4. Quando acesso real: cache hit instantâneo
    
    padrões:
    - Arquivo frequentemente acessado junto
    - Arquivo modificado recentemente
    - Arquivo no mesmo módulo
```

### 17.5 Memory Mapping

```
// Para arquivos grandes, usar mmap
mmap_read(file_path):
    1. Memory map do arquivo
    2. Acessar como se fosse memória
    3. OS gerencia page faults
    4. Sem cópia desnecessária
    
    uso: arquivos >1MB, leitura parcial
```

### 17.6 Compressão

```
// Comprimir cache em disco
compress_cache(cache_data):
    1. Serializar
    2. Comprimir (zstd/lz4)
    3. Salvar em disco
    
    economia: 50-70% menos espaço
    trade-off: ~1ms extra por operação
```

### 17.7 Métricas de Performance

| Métrica | Target | Como medir |
|---|---|---|
| Tempo de leitura (cache hit) | <1ms | Cronômetro |
| Tempo de leitura (cache miss) | <10ms | Cronômetro |
| Tempo de escrita | <20ms | Cronômetro |
| Cache hit rate | >80% | Hits / total |
| Throughput de leitura | >100MB/s | Bytes / tempo |
| Latência do watcher | <100ms | Event time → notification |

---

## 18. Possíveis Falhas e Recuperação

### 18.1 Matriz de Falhas

| Falha | Severidade | Recuperação |
|---|---|---|
| Arquivo não encontrado | Baixa | Retornar erro, sugestão |
| Permissão negada | Média | Reportar, pedir permissão |
| Disco cheio | Alta | Reportar, sugerir ação |
| Corrupção de arquivo | Crítica | Restaurar backup |
| Lock timeout | Média | Retry, reportar |
| Falha de I/O | Alta | Retry, reportar |
| File watcher falhou | Média | Reiniciar watcher |
| Cache corrompido | Baixa | Reconstruir cache |
| Backup falhou | Alta | Reportar, continuar sem backup |
| Path traversal | Crítica | Rejeitar, log de segurança |

### 18.2 Fluxo de Recuperação

```
┌─────────────────────────────────────────────────────────────────┐
│           RECUPERAÇÃO DE FALHAS                                  │
│                                                                  │
│  Falha detectada                                                │
│       │                                                          │
│       ▼                                                          │
│  ┌──────────────────┐                                           │
│  │ Severidade?      │                                           │
│  └───────┬──────────┘                                           │
│          │                                                       │
│    ┌─────┼─────┬──────────┬──────────┐                         │
│    ▼     ▼     ▼          ▼          ▼                         │
│  Baixa  Média  Alta     Crítica                               │
│    │     │     │          │                                     │
│    ▼     ▼     ▼          ▼                                     │
│  Log   Retry  Rollback  Abortar                                │
│  e     com    e         e                                       │
│  ignora backoff reportar alertar                               │
│                        humano                                   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### 18.3 Recuperação por Tipo

#### Arquivo Não Encontrado

```
recuperar_not_found(file_path):
    1. Verificar se arquivo foi movido/renomeado
    2. Buscar por conteúdo similar
    3. Se encontrou: sugerir novo path
    4. Se não encontrou: reportar erro
    5. NÃO criar arquivo automaticamente
```

#### Permissão Negada

```
recuperar_permission_denied(file_path):
    1. Log detalhado do erro
    2. Reportar ao usuário
    3. Sugerir: executar como admin, verificar permissões
    4. NÃO tentar bypass de segurança
```

#### Disco Cheio

```
recuperar_disk_full():
    1. Log CRÍTICO
    2. Parar operações de escrita
    3. Manter operações de leitura
    4. Reportar ao usuário
    5. Sugerir: limpar espaço, mudar projeto
```

#### Corrupção de Arquivo

```
recuperar_corrupcao(file_path):
    1. Verificar se backup existe
    2. Se sim: restaurar backup
    3. Se não: tentar Git checkout
    4. Se não Git: reportar para humano
    5. NUNCA: perder conteúdo sem tentar recuperar
```

### 18.4 Fallbacks

| Operação | Fallback |
|---|---|
| Cache falhou | Ler do disco diretamente |
| Watcher falhou | Polling periódico |
| Backup falhou | Continuar sem backup (log aviso) |
| Lock falhou | Operação com conflito potencial |

---

## 19. Melhorias Futuras

### 19.1 MF-01: Virtual Filesystem

**Conceito**: Abstração completa do filesystem.

**Implementação**:
- Interface unificada para local, remoto, ou virtual
- Suporte a worktrees Git
- Suporte a branches sem checkout
- Testes com filesystem mock

### 19.2 MF-02: Collaborative Editing

**Conceito**: Suporte a múltiplos usuários editando.

**Implementação**:
- Operational Transform para arquivos
- Lock distribuído
- Sincronização em tempo real
- Conflitos de merge

### 19.3 MF-03: Versioned Workspaces

**Conceito**: Workspace versionado como um todo.

**Implementação**:
- Snapshots do workspace inteiro
- Time travel (voltar a versão anterior)
- Branching de workspace
- Merge de workspaces

### 19.4 MF-04: Smart Prefetching

**Conceito**: Previsão inteligente de arquivos.

**Implementação**:
- ML para prever padrões de acesso
- Prefetch baseado em contexto
- Aprendizado com uso do usuário
- Otimização por projeto

### 19.5 MF-05: Distributed Workspace

**Conceito**: Workspace distribuído em rede.

**Implementação**:
- Acesso remoto via protocolo próprio
- Cache distribuído
- Sincronização offline
- Resolução de conflitos

### 19.6 MF-06: Workspace Analytics

**Conceito**: Analytics de uso do workspace.

**Implementação**:
- Quais arquivos são mais acessados
- Padrões de modificação
- Hotspots de I/O
- Sugestões de otimização

### 19.7 MF-07: Workspace Encryption

**Conceito**: Criptografia de arquivos sensíveis.

**Implementação**:
- Criptografia em repouso
- Criptografia em trânsito
- Gerenciamento de chaves
- Compatibilidade com .git-crypt

---

## 20. Checklist de Qualidade

```
Antes de qualquer operação:
□ Path é válido e está dentro do projeto
□ Arquivo não está ignorado
□ Permissões verificadas
□ Cache verificado (para leitura)
□ Backup criado (para escrita/exclusão)
□ Lock obtido (para escrita)
□ Operação registrada no log
□ Cache atualizado (após operação)
□ Watcher notificado (após operação)
□ Lock liberado (após operação)
```

---

**Fim do documento 006-Workspace.md**
