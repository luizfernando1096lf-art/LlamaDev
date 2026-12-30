using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Services;

public static class LlamaParamCatalog
{
    public static List<LlamaParam> GetAll() => new()
    {
        // ═══════════════════════════════════════════════════════
        // HARDWARE
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "n_threads",
            DisplayName = "Threads",
            Flag = "-t",
            Description = "Number of threads to use for generation. Set to the number of physical CPU cores for best performance. Using more threads than physical cores can reduce performance due to context switching.",
            Category = LlamaParamCategory.Hardware,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 4,
            RecommendedValue = null,
            MinValue = 1,
            MaxValue = 128,
            ImpactPerformance = "High - Directly affects inference speed",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "-t", "--threads", "threads", "hardware", "cpu", "cores" }
        },
        new LlamaParam
        {
            Id = "n_threads_batch",
            DisplayName = "Batch Threads",
            Flag = "-tb",
            Description = "Number of threads for batch processing (prompt evaluation). Can be set higher than generation threads since batch processing is more parallelizable.",
            Category = LlamaParamCategory.Hardware,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 4,
            RecommendedValue = null,
            MinValue = 1,
            MaxValue = 128,
            ImpactPerformance = "Medium - Affects prompt processing speed",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "-tb", "--threads-batch", "batch threads", "hardware" }
        },
        new LlamaParam
        {
            Id = "n_gpu_layers",
            DisplayName = "GPU Layers",
            Flag = "-ngl",
            Description = "Number of layers to offload to GPU. Higher values use more VRAM but significantly speed up inference on supported hardware. Set to 999 to offload all layers.",
            Category = LlamaParamCategory.Hardware,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 0,
            RecommendedValue = null,
            MinValue = 0,
            MaxValue = 999,
            ImpactPerformance = "Very High - GPU offloading is the biggest speed factor",
            ImpactQuality = "None",
            ImpactRam = "Low - Less RAM needed when layers are on GPU",
            ImpactVram = "Very High - Each layer uses ~500MB-1GB VRAM",
            RequiresRestart = true,
            SearchTerms = new[] { "-ngl", "--gpu-layers", "gpu", "layers", "offload", "vram", "cuda" }
        },
        new LlamaParam
        {
            Id = "split_mode",
            DisplayName = "Split Mode",
            Flag = "--split-mode",
            Description = "How to split the model across multiple GPUs. 0=none, 1=layer (default), 2=row. Layer split distributes layers evenly; row split divides each layer.",
            Category = LlamaParamCategory.Hardware,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 1,
            RecommendedValue = null,
            MinValue = 0,
            MaxValue = 2,
            ImpactPerformance = "Medium - Affects multi-GPU utilization",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "Medium - Distribution affects per-GPU usage",
            RequiresRestart = true,
            SearchTerms = new[] { "--split-mode", "split", "multi-gpu", "gpu" }
        },

        // ═══════════════════════════════════════════════════════
        // CONTEXT
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "ctx_size",
            DisplayName = "Context Size",
            Flag = "--ctx-size",
            Description = "Maximum context length in tokens. Larger contexts allow more conversation history and code files but use more RAM/VRAM. Common values: 2048, 4096, 8192, 32768.",
            Category = LlamaParamCategory.Context,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 4096,
            RecommendedValue = 4096,
            MinValue = 128,
            MaxValue = 204800,
            ImpactPerformance = "Medium - Larger context is slightly slower per token",
            ImpactQuality = "High - More context allows better understanding",
            ImpactRam = "High - Roughly proportional to context size",
            ImpactVram = "High - KV cache grows with context size",
            RequiresRestart = true,
            SearchTerms = new[] { "--ctx-size", "context", "length", "tokens", "window" }
        },
        new LlamaParam
        {
            Id = "batch_size",
            DisplayName = "Batch Size",
            Flag = "--batch-size",
            Description = "Number of tokens processed in parallel during prompt evaluation. Larger batches are faster but use more memory. Only affects prompt processing, not generation.",
            Category = LlamaParamCategory.Context,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 512,
            RecommendedValue = 512,
            MinValue = 32,
            MaxValue = 8192,
            ImpactPerformance = "High - Larger batches process prompts faster",
            ImpactQuality = "None",
            ImpactRam = "Medium - Larger batches use more temporary memory",
            ImpactVram = "Medium - Proportional to batch size",
            RequiresRestart = true,
            SearchTerms = new[] { "--batch-size", "batch", "prompt", "parallel" }
        },
        new LlamaParam
        {
            Id = "ubatch_size",
            DisplayName = "Micro Batch Size",
            Flag = "--ubatch-size",
            Description = "Physical batch size for prompt evaluation. The batch is divided into micro-batches for processing. Smaller values reduce peak memory usage at the cost of speed.",
            Category = LlamaParamCategory.Context,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 512,
            RecommendedValue = 512,
            MinValue = 32,
            MaxValue = 8192,
            ImpactPerformance = "Medium - Affects prompt processing throughput",
            ImpactQuality = "None",
            ImpactRam = "Medium - Smaller values reduce peak memory",
            ImpactVram = "Medium - Proportional to ubatch size",
            RequiresRestart = true,
            SearchTerms = new[] { "--ubatch-size", "ubatch", "micro", "batch" }
        },
        new LlamaParam
        {
            Id = "flash_attn",
            DisplayName = "Flash Attention",
            Flag = "--flash-attn",
            Description = "Enable Flash Attention for faster and more memory-efficient attention computation. Requires compatible GPU (Ampere+). Reduces VRAM usage for long contexts.",
            Category = LlamaParamCategory.Context,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = false,
            RecommendedValue = null,
            ImpactPerformance = "High - Faster attention computation",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "Medium - Reduces VRAM for long contexts",
            RequiresRestart = true,
            SearchTerms = new[] { "--flash-attn", "flash", "attention", "memory", "efficient" }
        },
        new LlamaParam
        {
            Id = "no_kv_cache",
            DisplayName = "Disable KV Cache",
            Flag = "--no-kv-cache",
            Description = "Disable the KV cache. This drastically reduces memory usage but makes each token generation much slower since all previous tokens must be recomputed. Only useful for testing.",
            Category = LlamaParamCategory.Context,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = false,
            RecommendedValue = false,
            ImpactPerformance = "Very Negative - Dramatically slower generation",
            ImpactQuality = "None",
            ImpactRam = "High Savings - Eliminates KV cache memory",
            ImpactVram = "High Savings - Eliminates KV cache VRAM",
            RequiresRestart = true,
            SearchTerms = new[] { "--no-kv-cache", "kv", "cache", "memory" }
        },

        // ═══════════════════════════════════════════════════════
        // SAMPLING
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "temperature",
            DisplayName = "Temperature",
            Flag = "--temp",
            Description = "Controls randomness in token selection. Lower values (0.1-0.3) produce more focused, deterministic output. Higher values (0.7-1.0) produce more creative, varied output. 0.0 = greedy decoding.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Double,
            DefaultValue = 0.7,
            RecommendedValue = 0.7,
            MinValue = 0.0,
            MaxValue = 2.0,
            ImpactPerformance = "None",
            ImpactQuality = "High - Affects output creativity and consistency",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--temp", "temperature", "randomness", "creativity", "sampling" }
        },
        new LlamaParam
        {
            Id = "top_k",
            DisplayName = "Top-K",
            Flag = "--top-k",
            Description = "Limits token selection to the K most probable tokens at each step. Lower values make output more focused. 0 = disabled (no Top-K filtering).",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 40,
            RecommendedValue = 40,
            MinValue = 0,
            MaxValue = 100,
            ImpactPerformance = "None",
            ImpactQuality = "Medium - Prevents very unlikely tokens",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--top-k", "topk", "top-k", "sampling", "nucleus" }
        },
        new LlamaParam
        {
            Id = "top_p",
            DisplayName = "Top-P (Nucleus)",
            Flag = "--top-p",
            Description = "Nucleus sampling: considers only tokens whose cumulative probability reaches P. 0.9 means top 90% probability mass. Lower values make output more focused.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Double,
            DefaultValue = 0.9,
            RecommendedValue = 0.9,
            MinValue = 0.0,
            MaxValue = 1.0,
            ImpactPerformance = "None",
            ImpactQuality = "High - Controls output diversity",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--top-p", "topp", "top-p", "nucleus", "sampling" }
        },
        new LlamaParam
        {
            Id = "min_p",
            DisplayName = "Min-P",
            Flag = "--min-p",
            Description = "Minimum probability threshold relative to the most probable token. Tokens with probability below this fraction of the top token are excluded. 0.05 = exclude tokens less than 5% as likely as the best.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Double,
            DefaultValue = 0.05,
            RecommendedValue = 0.05,
            MinValue = 0.0,
            MaxValue = 1.0,
            ImpactPerformance = "None",
            ImpactQuality = "Medium - Filters out very unlikely tokens",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--min-p", "minp", "min-p", "sampling", "threshold" }
        },
        new LlamaParam
        {
            Id = "repeat_penalty",
            DisplayName = "Repeat Penalty",
            Flag = "--repeat-penalty",
            Description = "Penalizes tokens that have already appeared in the context. Higher values reduce repetition. 1.0 = no penalty. Typical range: 1.1-1.3.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Double,
            DefaultValue = 1.0,
            RecommendedValue = 1.1,
            MinValue = 1.0,
            MaxValue = 2.0,
            ImpactPerformance = "None",
            ImpactQuality = "Medium - Reduces repetitive output",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--repeat-penalty", "repeat", "penalty", "repetition", "dedup" }
        },
        new LlamaParam
        {
            Id = "repeat_last_n",
            DisplayName = "Repeat Last N",
            Flag = "--repeat-last-n",
            Description = "Number of previous tokens to consider for repeat penalty. 0 = full context, 64 = last 64 tokens. Smaller values allow more local repetition.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 64,
            RecommendedValue = 64,
            MinValue = 0,
            MaxValue = 4096,
            ImpactPerformance = "None",
            ImpactQuality = "Low - Fine-tunes repetition behavior",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--repeat-last-n", "repeat", "window", "history" }
        },
        new LlamaParam
        {
            Id = "seed",
            DisplayName = "Seed",
            Flag = "--seed",
            Description = "Random seed for reproducibility. -1 = random seed (default). Using the same seed with the same parameters produces identical output.",
            Category = LlamaParamCategory.Sampling,
            DataType = LlamaParamDataType.Int,
            DefaultValue = -1,
            RecommendedValue = null,
            MinValue = -1,
            MaxValue = 2147483647,
            ImpactPerformance = "None",
            ImpactQuality = "None - Affects reproducibility only",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "--seed", "seed", "random", "reproducibility", "deterministic" }
        },

        // ═══════════════════════════════════════════════════════
        // SERVER
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "server_host",
            DisplayName = "Server Host",
            Flag = "--host",
            Description = "Network interface to bind the server to. 127.0.0.1 = localhost only (secure). 0.0.0.0 = all interfaces (allows remote access).",
            Category = LlamaParamCategory.Server,
            DataType = LlamaParamDataType.String,
            DefaultValue = "127.0.0.1",
            RecommendedValue = "127.0.0.1",
            ImpactPerformance = "None",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--host", "host", "bind", "listen", "network", "address" }
        },
        new LlamaParam
        {
            Id = "server_port",
            DisplayName = "Server Port",
            Flag = "--port",
            Description = "TCP port for the HTTP server. Must be available on the system. Default is 8080. Change if the port is already in use.",
            Category = LlamaParamCategory.Server,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 8080,
            RecommendedValue = 8080,
            MinValue = 1,
            MaxValue = 65535,
            ImpactPerformance = "None",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--port", "port", "tcp", "http", "server" }
        },
        new LlamaParam
        {
            Id = "timeout",
            DisplayName = "Request Timeout",
            Flag = "--timeout",
            Description = "Maximum time in seconds to wait for a response from the server. Increase for long-running completions. This is a LlamaDev setting, not a llama.cpp flag.",
            Category = LlamaParamCategory.Server,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 30,
            RecommendedValue = 30,
            MinValue = 1,
            MaxValue = 300,
            ImpactPerformance = "None",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = false,
            SearchTerms = new[] { "timeout", "wait", "response", "server" }
        },
        new LlamaParam
        {
            Id = "ctx_size_server",
            DisplayName = "Context Size (Server)",
            Flag = "--ctx-size",
            Description = "Context size for the server. This must match or exceed the context size used by the client. Set to 0 to auto-detect from the model.",
            Category = LlamaParamCategory.Server,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 0,
            RecommendedValue = 0,
            MinValue = 0,
            MaxValue = 204800,
            ImpactPerformance = "Low",
            ImpactQuality = "None",
            ImpactRam = "High - Server pre-allocates KV cache",
            ImpactVram = "High - Server pre-allocates KV cache on GPU",
            RequiresRestart = true,
            SearchTerms = new[] { "--ctx-size", "context", "server", "kv", "cache" }
        },

        // ═══════════════════════════════════════════════════════
        // MODEL
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "model_path",
            DisplayName = "Model Path",
            Flag = "-m",
            Description = "Path to the GGUF model file. This is the primary model used for inference. The file must exist and be a valid GGUF format.",
            Category = LlamaParamCategory.Model,
            DataType = LlamaParamDataType.String,
            DefaultValue = "",
            RecommendedValue = null,
            ImpactPerformance = "High - Model size determines base speed",
            ImpactQuality = "Very High - Model determines output quality",
            ImpactRam = "High - Full model loaded into RAM",
            ImpactVram = "High - Model layers offloaded to VRAM",
            RequiresRestart = true,
            SearchTerms = new[] { "-m", "--model", "model", "gguf", "file", "path" }
        },
        new LlamaParam
        {
            Id = "model_alias",
            DisplayName = "Model Alias",
            Flag = "--alias",
            Description = "Friendly name for the model returned by the API. Useful when the model filename is not descriptive. Only affects the /v1/models response.",
            Category = LlamaParamCategory.Model,
            DataType = LlamaParamDataType.String,
            DefaultValue = "",
            RecommendedValue = null,
            ImpactPerformance = "None",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--alias", "alias", "name", "model" }
        },

        // ═══════════════════════════════════════════════════════
        // PERFORMANCE
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "mlock",
            DisplayName = "Memory Lock (mlock)",
            Flag = "--mlock",
            Description = "Lock the model in RAM, preventing it from being swapped to disk. Improves performance on systems with sufficient RAM but may cause issues if RAM is limited.",
            Category = LlamaParamCategory.Performance,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = false,
            RecommendedValue = null,
            ImpactPerformance = "Medium - Prevents disk swap latency",
            ImpactQuality = "None",
            ImpactRam = "Neutral - Prevents swap but doesn't increase usage",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--mlock", "mlock", "lock", "swap", "ram", "memory" }
        },
        new LlamaParam
        {
            Id = "mmap",
            DisplayName = "Memory Map (mmap)",
            Flag = "--mmap",
            Description = "Memory-map the model file. Allows the OS to load model pages on demand instead of loading the entire model at once. Faster startup, lower initial memory.",
            Category = LlamaParamCategory.Performance,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = true,
            RecommendedValue = true,
            ImpactPerformance = "Low - Slightly faster startup",
            ImpactQuality = "None",
            ImpactRam = "Medium Savings - Pages loaded on demand",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--mmap", "mmap", "memory map", "map", "startup" }
        },
        new LlamaParam
        {
            Id = "numa",
            DisplayName = "NUMA Support",
            Flag = "--numa",
            Description = "Enable Non-Uniform Memory Access optimization for multi-socket systems. 0=disabled, 1=distribute, 2=isolate, 3=numactl. Only beneficial on multi-socket hardware.",
            Category = LlamaParamCategory.Performance,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 0,
            RecommendedValue = 0,
            MinValue = 0,
            MaxValue = 3,
            ImpactPerformance = "Medium - Better memory access on multi-socket",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--numa", "numa", "multi-socket", "memory", "performance" }
        },
        new LlamaParam
        {
            Id = "cont_batching",
            DisplayName = "Continuous Batching",
            Flag = "--cont-batching",
            Description = "Enable continuous batching for the server. Allows multiple requests to be processed concurrently, improving throughput for multiple users.",
            Category = LlamaParamCategory.Performance,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = true,
            RecommendedValue = true,
            ImpactPerformance = "High - Better multi-request throughput",
            ImpactQuality = "None",
            ImpactRam = "Medium - Slightly more memory per concurrent request",
            ImpactVram = "Medium - More VRAM for concurrent requests",
            RequiresRestart = true,
            SearchTerms = new[] { "--cont-batching", "continuous", "batching", "concurrent", "multi-user" }
        },

        // ═══════════════════════════════════════════════════════
        // LOGS
        // ═══════════════════════════════════════════════════════
        new LlamaParam
        {
            Id = "log_disable",
            DisplayName = "Disable Logging",
            Flag = "--log-disable",
            Description = "Disable all logging output from llama.cpp. Useful in production to reduce I/O overhead.",
            Category = LlamaParamCategory.Logs,
            DataType = LlamaParamDataType.Bool,
            DefaultValue = false,
            RecommendedValue = false,
            ImpactPerformance = "Low - Slightly less I/O overhead",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--log-disable", "log", "logging", "quiet", "verbose" }
        },
        new LlamaParam
        {
            Id = "log_format",
            DisplayName = "Log Format",
            Flag = "--log-format",
            Description = "Format for log timestamps. 0=none, 1=text. Affects the verbosity and format of llama.cpp server logs.",
            Category = LlamaParamCategory.Logs,
            DataType = LlamaParamDataType.Int,
            DefaultValue = 0,
            RecommendedValue = 0,
            MinValue = 0,
            MaxValue = 1,
            ImpactPerformance = "Negligible",
            ImpactQuality = "None",
            ImpactRam = "None",
            ImpactVram = "None",
            RequiresRestart = true,
            SearchTerms = new[] { "--log-format", "log", "format", "timestamp", "verbose" }
        }
    };

    public static List<LlamaParam> GetByCategory(LlamaParamCategory category)
    {
        return GetAll().Where(p => p.Category == category).ToList();
    }

    public static List<LlamaParam> Search(string query)
    {
        if (string.IsNullOrWhiteSpace(query))
            return GetAll();

        var q = query.ToLowerInvariant();
        return GetAll().Where(p =>
            p.DisplayName.Contains(q, StringComparison.OrdinalIgnoreCase) ||
            p.Flag.Contains(q, StringComparison.OrdinalIgnoreCase) ||
            p.Id.Contains(q, StringComparison.OrdinalIgnoreCase) ||
            p.Description.Contains(q, StringComparison.OrdinalIgnoreCase) ||
            p.SearchTerms.Any(t => t.Contains(q, StringComparison.OrdinalIgnoreCase))
        ).ToList();
    }

    public static string CategoryDisplayName(LlamaParamCategory cat) => cat switch
    {
        LlamaParamCategory.Hardware => "Hardware",
        LlamaParamCategory.Context => "Context",
        LlamaParamCategory.Sampling => "Sampling",
        LlamaParamCategory.Server => "Server",
        LlamaParamCategory.Model => "Model",
        LlamaParamCategory.Performance => "Performance",
        LlamaParamCategory.Logs => "Logs",
        _ => cat.ToString()
    };

    public static string CategoryIcon(LlamaParamCategory cat) => cat switch
    {
        LlamaParamCategory.Hardware => "\uE9F3",
        LlamaParamCategory.Context => "\uE964",
        LlamaParamCategory.Sampling => "\uE7F3",
        LlamaParamCategory.Server => "\uE7C4",
        LlamaParamCategory.Model => "\uE8B7",
        LlamaParamCategory.Performance => "\uE945",
        LlamaParamCategory.Logs => "\uE7BA",
        _ => "\uE713"
    };
}
