# llama.cpp Integration

## Overview

LlamaDev communicates with llama.cpp via its OpenAI-compatible HTTP API. The integration has two modes:

1. **Chat Mode:** Direct HTTP requests from the WPF UI
2. **Agent Mode:** CLI subprocess that uses the Connector crate

## Chat Mode (Direct HTTP)

### Path
`ui/LlamaDev.UI/Views/ChatView.xaml.cs`

### Endpoint
```
POST http://{host}:{port}/v1/chat/completions
```

### Request Format
```json
{
  "model": "model.gguf",
  "messages": [
    { "role": "user", "content": "Hello" }
  ],
  "stream": false,
  "temperature": 0.7,
  "top_k": 40,
  "top_p": 0.9,
  "min_p": 0.05,
  "seed": -1
}
```

### Response Parsing
The response is parsed for:
- `choices[0].message.content` — Assistant response
- `choices[0].finish_reason` — Stop reason
- `usage.prompt_tokens` — Prompt token count
- `usage.completion_tokens` — Completion token count
- `usage.total_tokens` — Total token count
- `timings.prompt_ms` — Prompt processing time
- `timings.predicted_ms` — Generation time
- `timings.prompt_per_second` — Prompt tokens/sec
- `timings.predicted_per_second` — Generation tokens/sec

### Inference Inspector
All metrics are displayed in the Inference Inspector panel:
- Model name, backend, server endpoint
- Token counts (prompt, completion, total)
- Timing (prompt, generation, total)
- Throughput (tokens/sec)
- Sampling parameters (temperature, top_k, top_p, min_p, seed)
- Hardware parameters (threads, GPU layers, batch size, flash attention)

## Agent Mode (Connector Crate)

### Path
`crates/llamadev-connector/`

### Components
- `LlamaClient` — HTTP client for chat completions
- SSE stream parser for streaming responses
- `ModelCapabilities` — detects model features via `/v1/models`
- `RetryPolicy` with exponential backoff

### API Compatibility
Supports any OpenAI-compatible API:
- llama.cpp server
- vLLM
- Ollama
- text-generation-inference

## Server Management

### Path
`ui/LlamaDev.UI/Views/ServerView.xaml.cs`

### Features
- Start/stop/restart `llama-server` process
- Real-time stdout/stderr log capture
- Uptime timer (1-second interval)
- Status indicator (online/offline)
- Health check via `/v1/models` endpoint

### Server Configuration
- Host: `127.0.0.1` (default)
- Port: `8080` (default)
- Configurable via Settings view

## Validation

### Path
`ui/LlamaDev.UI.Core/Services/LlamaCppValidator.cs`

### 7 Validation Checks
1. Executable exists at configured path
2. Executable has correct permissions
3. Version is compatible
4. Model file exists and is valid
5. Port is available
6. Backend directory exists
7. API health endpoint responds

## Configuration Parameters

The UI provides access to 100+ llama.cpp server parameters organized by category:
- **Common:** `--host`, `--port`, `--model`, `--ctx-size`, `--n-gpu-layers`
- **Sampling:** `--temperature`, `--top-k`, `--top-p`, `--min-p`, `--seed`
- **Server:** `--threads`, `--batch-size`, `--ubatch-size`, `--flash-attn`
- **Multimodal:** `--mmproj`, `--media-dir`
- **Speculative:** `--draft-model`, `--draft-max`
- **Logging:** `--log-disable`, `--log-format`

Each parameter includes:
- Description and when to use/avoid
- Impact levels (CPU, GPU, RAM, VRAM, Speed, Quality)
- Default and recommended values
- Whether restart is required
