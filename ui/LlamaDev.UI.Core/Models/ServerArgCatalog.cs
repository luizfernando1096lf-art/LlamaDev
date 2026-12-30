namespace LlamaDev.UI.Core.Models;

public static class ServerArgCatalog
{
    public static List<ServerArg> All { get; } = BuildAll();

    private static List<ServerArg> BuildAll()
    {
        var args = new List<ServerArg>();
        args.AddRange(CommonArgs());
        args.AddRange(SamplingArgs());
        args.AddRange(ServerArgs());
        args.AddRange(MultimodalArgs());
        args.AddRange(SpeculativeArgs());
        args.AddRange(DraftArgs());
        args.AddRange(LoggingArgs());
        return args;
    }

    public static List<ServerArg> ByCategory(ArgCategory cat) =>
        All.Where(a => a.Category == cat).ToList();

    public static List<ArgCategory> Categories() =>
        Enum.GetValues(typeof(ArgCategory)).Cast<ArgCategory>().ToList();

    private static ServerArg A(string name, string desc, ArgType type, string def, ArgCategory cat, bool adv, bool restart) =>
        new() { Name = name, Description = desc, ArgType = type, DefaultValue = def, Category = cat, IsAdvanced = adv, RequiresRestart = restart };

    private static List<ServerArg> CommonArgs() => new()
    {
        A("--threads", "Number of CPU threads during generation (-1 = auto)", ArgType.Int, "-1", ArgCategory.Common, false, true),
        A("--threads-batch", "Number of threads for batch and prompt processing", ArgType.Int, "same as --threads", ArgCategory.Common, true, true),
        A("--ctx-size", "Size of the prompt context (0 = from model)", ArgType.Int, "0", ArgCategory.Common, false, true),
        A("--n-predict", "Number of tokens to predict (-1 = infinity)", ArgType.Int, "-1", ArgCategory.Common, false, false),
        A("--batch-size", "Logical maximum batch size", ArgType.Int, "2048", ArgCategory.Common, true, true),
        A("--ubatch-size", "Physical maximum batch size", ArgType.Int, "512", ArgCategory.Common, true, true),
        A("--keep", "Number of tokens to keep from initial prompt (0 = none, -1 = all)", ArgType.Int, "0", ArgCategory.Common, true, false),
        A("--flash-attn", "Flash Attention mode (on/off/auto)", ArgType.String, "auto", ArgCategory.Common, false, true),
        A("--rope-scaling", "RoPE frequency scaling method (none/linear/yarn)", ArgType.String, "model default", ArgCategory.Common, true, true),
        A("--rope-scale", "RoPE context scaling factor", ArgType.Float, "1.0", ArgCategory.Common, true, true),
        A("--rope-freq-base", "RoPE base frequency (0 = from model)", ArgType.Float, "0.0", ArgCategory.Common, true, true),
        A("--rope-freq-scale", "RoPE frequency scaling factor (1/N)", ArgType.Float, "1.0", ArgCategory.Common, true, true),
        A("--n-gpu-layers", "Layers to store in VRAM (auto/all/number)", ArgType.String, "auto", ArgCategory.Common, false, true),
        A("--split-mode", "GPU split mode (none/layer/row/tensor)", ArgType.String, "layer", ArgCategory.Common, true, true),
        A("--tensor-split", "Fraction of model to offload per GPU (comma-separated)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--main-gpu", "GPU index for model or intermediate results", ArgType.Int, "0", ArgCategory.Common, true, true),
        A("--device", "Comma-separated list of devices for offloading", ArgType.List, "", ArgCategory.Common, true, true),
        A("--cache-type-k", "KV cache data type for K (f32/f16/bf16/q8_0/q4_0/q4_1/iq4_nl/q5_0/q5_1)", ArgType.String, "f16", ArgCategory.Common, true, true),
        A("--cache-type-v", "KV cache data type for V (f32/f16/bf16/q8_0/q4_0/q4_1/iq4_nl/q5_0/q5_1)", ArgType.String, "f16", ArgCategory.Common, true, true),
        A("--mlock", "Force system to keep model in RAM", ArgType.Bool, "false", ArgCategory.Common, false, true),
        A("--mmap", "Memory-map model (slower load but may reduce pageouts)", ArgType.Bool, "true", ArgCategory.Common, false, true),
        A("--numa", "NUMA optimization (distribute/isolate/numactl)", ArgType.String, "disabled", ArgCategory.Common, true, true),
        A("--model", "Model path to load", ArgType.Path, "", ArgCategory.Common, false, true),
        A("--model-url", "Model download URL", ArgType.String, "", ArgCategory.Common, true, true),
        A("--hf-repo", "Hugging Face model repository (<user>/<model>[:quant])", ArgType.String, "", ArgCategory.Common, false, true),
        A("--hf-file", "Hugging Face model file (overrides quant in --hf-repo)", ArgType.String, "", ArgCategory.Common, true, true),
        A("--hf-token", "Hugging Face access token", ArgType.String, "", ArgCategory.Common, true, true),
        A("--lora", "Path to LoRA adapter (comma-separated for multiple)", ArgType.Path, "", ArgCategory.Common, true, true),
        A("--lora-scaled", "LoRA adapter with user scaling (FNAME:SCALE,...)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--control-vector", "Control vector file (comma-separated for multiple)", ArgType.Path, "", ArgCategory.Common, true, true),
        A("--control-vector-scaled", "Control vector with user scaling (FNAME:SCALE,...)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--control-vector-layer-range", "Layer range for control vector (start end, inclusive)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--override-kv", "Override model metadata (KEY=TYPE:VALUE)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--rpc", "Comma-separated list of RPC servers (host:port)", ArgType.List, "", ArgCategory.Common, true, true),
        A("--prio", "Process/thread priority (-1=low, 0=normal, 1=medium, 2=high, 3=realtime)", ArgType.Int, "0", ArgCategory.Common, true, true),
        A("--poll", "Polling level to wait for work (0=no polling)", ArgType.Int, "50", ArgCategory.Common, true, true),
        A("--fit", "Adjust unset arguments to fit in device memory (on/off)", ArgType.String, "on", ArgCategory.Common, true, true),
    };

    private static List<ServerArg> SamplingArgs() => new()
    {
        A("--seed", "RNG seed (-1 = random)", ArgType.Int, "-1", ArgCategory.Sampling, false, false),
        A("--temp", "Temperature for sampling", ArgType.Float, "0.80", ArgCategory.Sampling, false, false),
        A("--top-k", "Top-K sampling (0 = disabled)", ArgType.Int, "40", ArgCategory.Sampling, false, false),
        A("--top-p", "Top-P sampling (1.0 = disabled)", ArgType.Float, "0.95", ArgCategory.Sampling, false, false),
        A("--min-p", "Min-P sampling (0.0 = disabled)", ArgType.Float, "0.05", ArgCategory.Sampling, false, false),
        A("--top-n-sigma", "Top-N-sigma sampling (-1.0 = disabled)", ArgType.Float, "-1.00", ArgCategory.Sampling, true, false),
        A("--typical-p", "Locally typical sampling parameter p (1.0 = disabled)", ArgType.Float, "1.00", ArgCategory.Sampling, true, false),
        A("--repeat-last-n", "Last n tokens to penalize (0 = disabled, -1 = ctx_size)", ArgType.Int, "64", ArgCategory.Sampling, false, false),
        A("--repeat-penalty", "Penalize repeat sequence of tokens (1.0 = disabled)", ArgType.Float, "1.00", ArgCategory.Sampling, false, false),
        A("--presence-penalty", "Repeat alpha presence penalty (0.0 = disabled)", ArgType.Float, "0.00", ArgCategory.Sampling, false, false),
        A("--frequency-penalty", "Repeat alpha frequency penalty (0.0 = disabled)", ArgType.Float, "0.00", ArgCategory.Sampling, false, false),
        A("--dry-multiplier", "DRY sampling multiplier (0.0 = disabled)", ArgType.Float, "0.00", ArgCategory.Sampling, true, false),
        A("--dry-base", "DRY sampling base value", ArgType.Float, "1.75", ArgCategory.Sampling, true, false),
        A("--dry-allowed-length", "Allowed length for DRY sampling", ArgType.Int, "2", ArgCategory.Sampling, true, false),
        A("--dry-penalty-last-n", "DRY penalty for last n tokens (0=disable, -1=context size)", ArgType.Int, "-1", ArgCategory.Sampling, true, false),
        A("--xtc-probability", "XTC probability (0.0 = disabled)", ArgType.Float, "0.00", ArgCategory.Sampling, true, false),
        A("--xtc-threshold", "XTC threshold (1.0 = disabled)", ArgType.Float, "0.10", ArgCategory.Sampling, true, false),
        A("--mirostat", "Mirostat sampling (0=disabled, 1=Mirostat, 2=Mirostat 2.0)", ArgType.Int, "0", ArgCategory.Sampling, false, false),
        A("--mirostat-lr", "Mirostat learning rate (eta)", ArgType.Float, "0.10", ArgCategory.Sampling, true, false),
        A("--mirostat-ent", "Mirostat target entropy (tau)", ArgType.Float, "5.00", ArgCategory.Sampling, true, false),
        A("--dynatemp-range", "Dynamic temperature range (0.0 = disabled)", ArgType.Float, "0.00", ArgCategory.Sampling, true, false),
        A("--dynatemp-exp", "Dynamic temperature exponent", ArgType.Float, "1.00", ArgCategory.Sampling, true, false),
        A("--grammar", "BNF-like grammar to constrain generations", ArgType.String, "", ArgCategory.Sampling, true, false),
        A("--grammar-file", "File to read grammar from", ArgType.Path, "", ArgCategory.Sampling, true, false),
        A("--json-schema", "JSON schema to constrain generations", ArgType.String, "", ArgCategory.Sampling, true, false),
        A("--json-schema-file", "File containing JSON schema to constrain generations", ArgType.Path, "", ArgCategory.Sampling, true, false),
        A("--samplers", "Samplers used for generation in order, separated by ';'", ArgType.String, "penalties;dry;top_n_sigma;top_k;typ_p;top_p;min_p;xtc;temperature", ArgCategory.Sampling, true, false),
        A("--ignore-eos", "Ignore end of stream token and continue generating", ArgType.Bool, "false", ArgCategory.Sampling, true, false),
        A("--adaptive-target", "Adaptive-p: select tokens near this probability (0.0 to 1.0, negative = disabled)", ArgType.Float, "-1.00", ArgCategory.Sampling, true, false),
        A("--adaptive-decay", "Adaptive-p: decay rate for target adaptation (0.0 to 0.99)", ArgType.Float, "0.90", ArgCategory.Sampling, true, false),
    };

    private static List<ServerArg> ServerArgs() => new()
    {
        A("--host", "IP address to listen (or UNIX socket if ends with .sock)", ArgType.String, "127.0.0.1", ArgCategory.Server, false, true),
        A("--port", "Port to listen", ArgType.Int, "8080", ArgCategory.Server, false, true),
        A("--parallel", "Number of server slots (-1 = auto)", ArgType.Int, "-1", ArgCategory.Server, false, true),
        A("--cont-batching", "Enable continuous batching (dynamic batching)", ArgType.Bool, "true", ArgCategory.Server, false, true),
        A("--alias", "Model name aliases for API (comma-separated)", ArgType.List, "", ArgCategory.Server, false, true),
        A("--tags", "Model tags (comma-separated, informational)", ArgType.List, "", ArgCategory.Server, true, true),
        A("--chat-template", "Custom jinja chat template (default: from model metadata)", ArgType.String, "", ArgCategory.Server, true, true),
        A("--chat-template-file", "File containing custom jinja chat template", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--chat-template-kwargs", "Additional params for JSON template parser", ArgType.String, "", ArgCategory.Server, true, true),
        A("--jinja", "Use jinja template engine for chat", ArgType.Bool, "true", ArgCategory.Server, false, true),
        A("--reasoning-format", "Controls thought tag extraction (none/deepseek/deepseek-legacy/auto)", ArgType.String, "auto", ArgCategory.Server, false, false),
        A("--reasoning-budget", "Token budget for thinking (-1=unrestricted, 0=immediate end, N>0=budget)", ArgType.Int, "-1", ArgCategory.Server, false, false),
        A("--reasoning-budget-message", "Message injected before end-of-thinking when budget exhausted", ArgType.String, "", ArgCategory.Server, true, false),
        A("--api-key", "API key for authentication (comma-separated for multiple)", ArgType.String, "", ArgCategory.Server, false, true),
        A("--api-key-file", "File containing API keys (one per line)", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--ssl-key-file", "PEM-encoded SSL private key file", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--ssl-cert-file", "PEM-encoded SSL certificate file", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--cors-origins", "Comma-separated list of allowed CORS origins", ArgType.String, "*", ArgCategory.Server, true, true),
        A("--cors-methods", "Comma-separated list of allowed CORS methods", ArgType.String, "GET,POST,DELETE,OPTIONS", ArgCategory.Server, true, true),
        A("--cors-headers", "Comma-separated list of allowed CORS headers", ArgType.String, "*", ArgCategory.Server, true, true),
        A("--cors-credentials", "Allow credentials for CORS", ArgType.Bool, "true", ArgCategory.Server, true, true),
        A("--api-prefix", "Prefix path the server serves from (no trailing slash)", ArgType.String, "", ArgCategory.Server, true, true),
        A("--timeout", "Server read/write timeout in seconds", ArgType.Int, "3600", ArgCategory.Server, true, true),
        A("--sse-ping-interval", "Server SSE ping interval in seconds (-1 = disabled)", ArgType.Int, "30", ArgCategory.Server, true, true),
        A("--threads-http", "Number of threads for HTTP requests (-1 = auto)", ArgType.Int, "-1", ArgCategory.Server, true, true),
        A("--cache-prompt", "Enable prompt caching", ArgType.Bool, "true", ArgCategory.Server, false, false),
        A("--cache-reuse", "Min chunk size to attempt reusing from cache via KV shifting", ArgType.Int, "0", ArgCategory.Server, true, false),
        A("--metrics", "Enable Prometheus compatible metrics endpoint", ArgType.Bool, "false", ArgCategory.Server, false, true),
        A("--props", "Enable changing global properties via POST /props", ArgType.Bool, "false", ArgCategory.Server, true, true),
        A("--slots", "Expose slots monitoring endpoint", ArgType.Bool, "true", ArgCategory.Server, false, true),
        A("--slot-save-path", "Path to save slot KV cache", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--slot-prompt-similarity", "How much prompt must match slot to use it (0.0 = disabled)", ArgType.Float, "0.10", ArgCategory.Server, true, false),
        A("--embedding", "Restrict to only embedding use case", ArgType.Bool, "false", ArgCategory.Server, false, true),
        A("--rerank", "Enable reranking endpoint", ArgType.Bool, "false", ArgCategory.Server, false, true),
        A("--embd-normalize", "Normalization for embeddings (-1=none, 0=max abs int16, 1=taxicab, 2=euclidean)", ArgType.Int, "2", ArgCategory.Server, true, false),
        A("--static-path", "Path to serve static files from", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--models-dir", "Directory containing models for router server", ArgType.Path, "", ArgCategory.Server, false, true),
        A("--models-preset", "Path to INI file with model presets for router server", ArgType.Path, "", ArgCategory.Server, true, true),
        A("--models-max", "Maximum number of models to load simultaneously (0 = unlimited)", ArgType.Int, "4", ArgCategory.Server, true, true),
        A("--models-autoload", "Automatically load models", ArgType.Bool, "true", ArgCategory.Server, true, true),
        A("--ui", "Enable the Web UI", ArgType.Bool, "true", ArgCategory.Server, false, true),
        A("--ui-config", "JSON that provides default UI settings", ArgType.String, "", ArgCategory.Server, true, true),
        A("--tools", "Built-in tools for AI agents (all, or comma-separated list)", ArgType.String, "", ArgCategory.Server, true, true),
        A("--agent", "Enable CORS proxy and all built-in tools", ArgType.Bool, "false", ArgCategory.Server, true, true),
        A("--context-shift", "Use context shift on infinite text generation", ArgType.Bool, "false", ArgCategory.Server, false, true),
        A("--warmup", "Perform warmup with an empty run", ArgType.Bool, "true", ArgCategory.Server, true, false),
        A("--spm-infill", "Use Suffix/Prefix/Middle pattern for infill", ArgType.Bool, "false", ArgCategory.Server, true, false),
        A("--pooling", "Pooling type for embeddings (none/mean/cls/last/rank)", ArgType.String, "model default", ArgCategory.Server, true, true),
        A("--special", "Special tokens output enabled", ArgType.Bool, "false", ArgCategory.Server, true, false),
        A("--sleep-idle-seconds", "Seconds of idleness before server sleeps (-1 = disabled)", ArgType.Int, "-1", ArgCategory.Server, true, false),
        A("--lora-init-without-apply", "Load LoRA adapters without applying them", ArgType.Bool, "false", ArgCategory.Server, true, true),
        A("--cache-ram", "Maximum cache size in MiB (-1 = no limit, 0 = disable)", ArgType.Int, "8192", ArgCategory.Server, true, true),
        A("--kv-unified", "Use single unified KV buffer shared across all sequences", ArgType.Bool, "auto", ArgCategory.Server, true, true),
        A("--ctx-checkpoints", "Max number of context checkpoints per slot", ArgType.Int, "32", ArgCategory.Server, true, true),
        A("--checkpoint-min-step", "Minimum spacing between context checkpoints in tokens", ArgType.Int, "8192", ArgCategory.Server, true, true),
    };

    private static List<ServerArg> MultimodalArgs() => new()
    {
        A("--mmproj", "Path to multimodal projector file", ArgType.Path, "", ArgCategory.Multimodal, false, true),
        A("--mmproj-url", "URL to multimodal projector file", ArgType.String, "", ArgCategory.Multimodal, true, true),
        A("--mmproj-auto", "Automatically use multimodal projector if available", ArgType.Bool, "true", ArgCategory.Multimodal, true, true),
        A("--mmproj-offload", "Enable GPU offloading for multimodal projector", ArgType.Bool, "true", ArgCategory.Multimodal, true, true),
        A("--image-min-tokens", "Minimum tokens each image can take (vision models with dynamic resolution)", ArgType.Int, "from model", ArgCategory.Multimodal, true, false),
        A("--image-max-tokens", "Maximum tokens each image can take (vision models with dynamic resolution)", ArgType.Int, "from model", ArgCategory.Multimodal, true, false),
        A("--mtmd-batch-max-tokens", "Maximum image tokens per batch when encoding images", ArgType.Int, "1024", ArgCategory.Multimodal, true, false),
    };

    private static List<ServerArg> SpeculativeArgs() => new()
    {
        A("--spec-type", "Types of speculative decoding (none,draft-simple,draft-eagle3,...)", ArgType.String, "none", ArgCategory.Speculative, true, true),
        A("--spec-draft-n-max", "Number of tokens to draft for speculative decoding", ArgType.Int, "3", ArgCategory.Speculative, true, false),
        A("--spec-draft-n-min", "Minimum number of draft tokens to use", ArgType.Int, "0", ArgCategory.Speculative, true, false),
        A("--spec-draft-p-split", "Speculative decoding split probability", ArgType.Float, "0.10", ArgCategory.Speculative, true, false),
        A("--spec-draft-p-min", "Minimum speculative decoding probability (greedy)", ArgType.Float, "0.00", ArgCategory.Speculative, true, false),
    };

    private static List<ServerArg> DraftArgs() => new()
    {
        A("--model-draft", "Draft model for speculative decoding", ArgType.Path, "", ArgCategory.Draft, true, true),
        A("--hf-repo-draft", "Hugging Face repository for draft model", ArgType.String, "", ArgCategory.Draft, true, true),
        A("--threads-draft", "Threads for draft model generation", ArgType.Int, "same as --threads", ArgCategory.Draft, true, true),
        A("--n-gpu-layers-draft", "Draft model layers to store in VRAM", ArgType.String, "auto", ArgCategory.Draft, true, true),
        A("--device-draft", "Devices for draft model offloading", ArgType.List, "", ArgCategory.Draft, true, true),
        A("--cache-type-k-draft", "KV cache data type for K in draft model", ArgType.String, "f16", ArgCategory.Draft, true, true),
        A("--cache-type-v-draft", "KV cache data type for V in draft model", ArgType.String, "f16", ArgCategory.Draft, true, true),
    };

    private static List<ServerArg> LoggingArgs() => new()
    {
        A("--verbose", "Enable verbose server output", ArgType.Bool, "false", ArgCategory.Logging, false, false),
        A("--verbosity", "Verbosity threshold (0=generic, 1=error, 2=warning, 3=info, 4=trace, 5=debug)", ArgType.Int, "3", ArgCategory.Logging, false, false),
        A("--log-disable", "Disable logging", ArgType.Bool, "false", ArgCategory.Logging, false, false),
        A("--log-file", "Log to file", ArgType.Path, "", ArgCategory.Logging, false, false),
        A("--log-colors", "Colored logging (on/off/auto)", ArgType.String, "auto", ArgCategory.Logging, false, false),
        A("--log-prefix", "Enable prefix in log messages", ArgType.Bool, "false", ArgCategory.Logging, true, false),
        A("--log-timestamps", "Enable timestamps in log messages", ArgType.Bool, "false", ArgCategory.Logging, true, false),
        A("--log-prompts-dir", "Log prompts to directory (debugging, disabled by default)", ArgType.Path, "", ArgCategory.Logging, true, false),
        A("--offline", "Offline mode: forces use of cache, prevents network access", ArgType.Bool, "false", ArgCategory.Logging, true, true),
    };
}
