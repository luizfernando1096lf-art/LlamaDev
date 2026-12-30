use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgType {
    String,
    Int,
    Float,
    Bool,
    Path,
    List,
}

impl fmt::Display for ArgType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgType::String => write!(f, "string"),
            ArgType::Int => write!(f, "int"),
            ArgType::Float => write!(f, "float"),
            ArgType::Bool => write!(f, "bool"),
            ArgType::Path => write!(f, "path"),
            ArgType::List => write!(f, "list"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgCategory {
    Common,
    Sampling,
    Server,
    Multimodal,
    Speculative,
    Logging,
    Draft,
}

impl fmt::Display for ArgCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgCategory::Common => write!(f, "Common"),
            ArgCategory::Sampling => write!(f, "Sampling"),
            ArgCategory::Server => write!(f, "Server"),
            ArgCategory::Multimodal => write!(f, "Multimodal"),
            ArgCategory::Speculative => write!(f, "Speculative"),
            ArgCategory::Logging => write!(f, "Logging"),
            ArgCategory::Draft => write!(f, "Draft"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerArg {
    pub name: &'static str,
    pub description: &'static str,
    pub arg_type: ArgType,
    pub default_value: &'static str,
    pub category: ArgCategory,
    pub is_advanced: bool,
    pub requires_restart: bool,
}

impl ServerArg {
    pub const fn new(
        name: &'static str,
        description: &'static str,
        arg_type: ArgType,
        default_value: &'static str,
        category: ArgCategory,
        is_advanced: bool,
        requires_restart: bool,
    ) -> Self {
        Self {
            name,
            description,
            arg_type,
            default_value,
            category,
            is_advanced,
            requires_restart,
        }
    }
}

pub struct ArgCatalog;

impl ArgCatalog {
    pub fn all() -> Vec<&'static ServerArg> {
        let mut args: Vec<&ServerArg> = COMMON_ARGS.iter().collect();
        args.extend(SAMPLING_ARGS.iter());
        args.extend(SERVER_ARGS.iter());
        args.extend(MULTIMODAL_ARGS.iter());
        args.extend(SPECULATIVE_ARGS.iter());
        args.extend(LOGGING_ARGS.iter());
        args.extend(DRAFT_ARGS.iter());
        args
    }

    pub fn by_category(cat: ArgCategory) -> Vec<&'static ServerArg> {
        Self::all()
            .into_iter()
            .filter(|a| a.category == cat)
            .collect()
    }

    pub fn find(query: &str) -> Vec<&'static ServerArg> {
        let q = query.to_lowercase();
        Self::all()
            .into_iter()
            .filter(|a| {
                a.name.to_lowercase().contains(&q) || a.description.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn get(name: &str) -> Option<&'static ServerArg> {
        Self::all().into_iter().find(|a| a.name == name)
    }

    pub fn categories() -> Vec<ArgCategory> {
        vec![
            ArgCategory::Common,
            ArgCategory::Sampling,
            ArgCategory::Server,
            ArgCategory::Multimodal,
            ArgCategory::Speculative,
            ArgCategory::Logging,
            ArgCategory::Draft,
        ]
    }
}

// ── Common Params ────────────────────────────────────────────────────────────

pub static COMMON_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--threads",
        "Number of CPU threads during generation (-1 = auto)",
        ArgType::Int,
        "-1",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--threads-batch",
        "Number of threads for batch and prompt processing",
        ArgType::Int,
        "same as --threads",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--ctx-size",
        "Size of the prompt context (0 = from model)",
        ArgType::Int,
        "0",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--n-predict",
        "Number of tokens to predict (-1 = infinity)",
        ArgType::Int,
        "-1",
        ArgCategory::Common,
        false,
        false,
    ),
    ServerArg::new(
        "--batch-size",
        "Logical maximum batch size",
        ArgType::Int,
        "2048",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--ubatch-size",
        "Physical maximum batch size",
        ArgType::Int,
        "512",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--keep",
        "Number of tokens to keep from initial prompt (0 = none, -1 = all)",
        ArgType::Int,
        "0",
        ArgCategory::Common,
        true,
        false,
    ),
    ServerArg::new(
        "--flash-attn",
        "Flash Attention mode (on/off/auto)",
        ArgType::String,
        "auto",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--rope-scaling",
        "RoPE frequency scaling method (none/linear/yarn)",
        ArgType::String,
        "model default",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--rope-scale",
        "RoPE context scaling factor",
        ArgType::Float,
        "1.0",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--rope-freq-base",
        "RoPE base frequency (0 = from model)",
        ArgType::Float,
        "0.0",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--rope-freq-scale",
        "RoPE frequency scaling factor (1/N)",
        ArgType::Float,
        "1.0",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--n-gpu-layers",
        "Layers to store in VRAM (auto/all/number)",
        ArgType::String,
        "auto",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--split-mode",
        "GPU split mode (none/layer/row/tensor)",
        ArgType::String,
        "layer",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--tensor-split",
        "Fraction of model to offload per GPU (comma-separated)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--main-gpu",
        "GPU index for model or intermediate results",
        ArgType::Int,
        "0",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--device",
        "Comma-separated list of devices for offloading (none = don't offload)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-type-k",
        "KV cache data type for K (f32/f16/bf16/q8_0/q4_0/q4_1/iq4_nl/q5_0/q5_1)",
        ArgType::String,
        "f16",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-type-v",
        "KV cache data type for V (f32/f16/bf16/q8_0/q4_0/q4_1/iq4_nl/q5_0/q5_1)",
        ArgType::String,
        "f16",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--mlock",
        "Force system to keep model in RAM",
        ArgType::Bool,
        "false",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--mmap",
        "Memory-map model (slower load but may reduce pageouts)",
        ArgType::Bool,
        "true",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--numa",
        "NUMA optimization (distribute/isolate/numactl)",
        ArgType::String,
        "disabled",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--model",
        "Model path to load",
        ArgType::Path,
        "",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--model-url",
        "Model download URL",
        ArgType::String,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--hf-repo",
        "Hugging Face model repository (<user>/<model>[:quant])",
        ArgType::String,
        "",
        ArgCategory::Common,
        false,
        true,
    ),
    ServerArg::new(
        "--hf-file",
        "Hugging Face model file (overrides quant in --hf-repo)",
        ArgType::String,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--hf-token",
        "Hugging Face access token",
        ArgType::String,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--lora",
        "Path to LoRA adapter (comma-separated for multiple)",
        ArgType::Path,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--lora-scaled",
        "LoRA adapter with user scaling (FNAME:SCALE,...)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--control-vector",
        "Control vector file (comma-separated for multiple)",
        ArgType::Path,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--control-vector-scaled",
        "Control vector with user scaling (FNAME:SCALE,...)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--control-vector-layer-range",
        "Layer range for control vector (start end, inclusive)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--override-kv",
        "Override model metadata (KEY=TYPE:VALUE)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--rpc",
        "Comma-separated list of RPC servers (host:port)",
        ArgType::List,
        "",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--prio",
        "Process/thread priority (-1=low, 0=normal, 1=medium, 2=high, 3=realtime)",
        ArgType::Int,
        "0",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--poll",
        "Polling level to wait for work (0=no polling)",
        ArgType::Int,
        "50",
        ArgCategory::Common,
        true,
        true,
    ),
    ServerArg::new(
        "--fit",
        "Adjust unset arguments to fit in device memory (on/off)",
        ArgType::String,
        "on",
        ArgCategory::Common,
        true,
        true,
    ),
];

// ── Sampling Params ──────────────────────────────────────────────────────────

pub static SAMPLING_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--seed",
        "RNG seed (-1 = random)",
        ArgType::Int,
        "-1",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--temp",
        "Temperature for sampling",
        ArgType::Float,
        "0.80",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--top-k",
        "Top-K sampling (0 = disabled)",
        ArgType::Int,
        "40",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--top-p",
        "Top-P sampling (1.0 = disabled)",
        ArgType::Float,
        "0.95",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--min-p",
        "Min-P sampling (0.0 = disabled)",
        ArgType::Float,
        "0.05",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--top-n-sigma",
        "Top-N-sigma sampling (-1.0 = disabled)",
        ArgType::Float,
        "-1.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--typical-p",
        "Locally typical sampling parameter p (1.0 = disabled)",
        ArgType::Float,
        "1.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--repeat-last-n",
        "Last n tokens to penalize (0 = disabled, -1 = ctx_size)",
        ArgType::Int,
        "64",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--repeat-penalty",
        "Penalize repeat sequence of tokens (1.0 = disabled)",
        ArgType::Float,
        "1.00",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--presence-penalty",
        "Repeat alpha presence penalty (0.0 = disabled)",
        ArgType::Float,
        "0.00",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--frequency-penalty",
        "Repeat alpha frequency penalty (0.0 = disabled)",
        ArgType::Float,
        "0.00",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--dry-multiplier",
        "DRY sampling multiplier (0.0 = disabled)",
        ArgType::Float,
        "0.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--dry-base",
        "DRY sampling base value",
        ArgType::Float,
        "1.75",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--dry-allowed-length",
        "Allowed length for DRY sampling",
        ArgType::Int,
        "2",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--dry-penalty-last-n",
        "DRY penalty for last n tokens (0=disable, -1=context size)",
        ArgType::Int,
        "-1",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--xtc-probability",
        "XTC probability (0.0 = disabled)",
        ArgType::Float,
        "0.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--xtc-threshold",
        "XTC threshold (1.0 = disabled)",
        ArgType::Float,
        "0.10",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--mirostat",
        "Mirostat sampling (0=disabled, 1=Mirostat, 2=Mirostat 2.0)",
        ArgType::Int,
        "0",
        ArgCategory::Sampling,
        false,
        false,
    ),
    ServerArg::new(
        "--mirostat-lr",
        "Mirostat learning rate (eta)",
        ArgType::Float,
        "0.10",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--mirostat-ent",
        "Mirostat target entropy (tau)",
        ArgType::Float,
        "5.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--dynatemp-range",
        "Dynamic temperature range (0.0 = disabled)",
        ArgType::Float,
        "0.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--dynatemp-exp",
        "Dynamic temperature exponent",
        ArgType::Float,
        "1.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--grammar",
        "BNF-like grammar to constrain generations",
        ArgType::String,
        "",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--grammar-file",
        "File to read grammar from",
        ArgType::Path,
        "",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--json-schema",
        "JSON schema to constrain generations",
        ArgType::String,
        "",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--json-schema-file",
        "File containing JSON schema to constrain generations",
        ArgType::Path,
        "",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--samplers",
        "Samplers used for generation in order, separated by ';'",
        ArgType::String,
        "penalties;dry;top_n_sigma;top_k;typ_p;top_p;min_p;xtc;temperature",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--ignore-eos",
        "Ignore end of stream token and continue generating",
        ArgType::Bool,
        "false",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--adaptive-target",
        "Adaptive-p: select tokens near this probability (0.0 to 1.0, negative = disabled)",
        ArgType::Float,
        "-1.00",
        ArgCategory::Sampling,
        true,
        false,
    ),
    ServerArg::new(
        "--adaptive-decay",
        "Adaptive-p: decay rate for target adaptation (0.0 to 0.99)",
        ArgType::Float,
        "0.90",
        ArgCategory::Sampling,
        true,
        false,
    ),
];

// ── Server Params ────────────────────────────────────────────────────────────

pub static SERVER_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--host",
        "IP address to listen (or UNIX socket if ends with .sock)",
        ArgType::String,
        "127.0.0.1",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--port",
        "Port to listen",
        ArgType::Int,
        "8080",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--parallel",
        "Number of server slots (-1 = auto)",
        ArgType::Int,
        "-1",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--cont-batching",
        "Enable continuous batching (dynamic batching)",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--alias",
        "Model name aliases for API (comma-separated)",
        ArgType::List,
        "",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--tags",
        "Model tags (comma-separated, informational)",
        ArgType::List,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--chat-template",
        "Custom jinja chat template (default: from model metadata)",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--chat-template-file",
        "File containing custom jinja chat template",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--chat-template-kwargs",
        "Additional params for JSON template parser",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--jinja",
        "Use jinja template engine for chat",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--reasoning-format",
        "Controls thought tag extraction (none/deepseek/deepseek-legacy/auto)",
        ArgType::String,
        "auto",
        ArgCategory::Server,
        false,
        false,
    ),
    ServerArg::new(
        "--reasoning-budget",
        "Token budget for thinking (-1=unrestricted, 0=immediate end, N>0=budget)",
        ArgType::Int,
        "-1",
        ArgCategory::Server,
        false,
        false,
    ),
    ServerArg::new(
        "--reasoning-budget-message",
        "Message injected before end-of-thinking when budget exhausted",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--api-key",
        "API key for authentication (comma-separated for multiple)",
        ArgType::String,
        "",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--api-key-file",
        "File containing API keys (one per line)",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--ssl-key-file",
        "PEM-encoded SSL private key file",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--ssl-cert-file",
        "PEM-encoded SSL certificate file",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cors-origins",
        "Comma-separated list of allowed CORS origins",
        ArgType::String,
        "*",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cors-methods",
        "Comma-separated list of allowed CORS methods",
        ArgType::String,
        "GET,POST,DELETE,OPTIONS",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cors-headers",
        "Comma-separated list of allowed CORS headers",
        ArgType::String,
        "*",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cors-credentials",
        "Allow credentials for CORS",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--api-prefix",
        "Prefix path the server serves from (no trailing slash)",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--timeout",
        "Server read/write timeout in seconds",
        ArgType::Int,
        "3600",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--sse-ping-interval",
        "Server SSE ping interval in seconds (-1 = disabled)",
        ArgType::Int,
        "30",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--threads-http",
        "Number of threads for HTTP requests (-1 = auto)",
        ArgType::Int,
        "-1",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-prompt",
        "Enable prompt caching",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        false,
        false,
    ),
    ServerArg::new(
        "--cache-reuse",
        "Min chunk size to attempt reusing from cache via KV shifting",
        ArgType::Int,
        "0",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--metrics",
        "Enable Prometheus compatible metrics endpoint",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--props",
        "Enable changing global properties via POST /props",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--slots",
        "Expose slots monitoring endpoint",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--slot-save-path",
        "Path to save slot KV cache",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--slot-prompt-similarity",
        "How much prompt must match slot to use it (0.0 = disabled)",
        ArgType::Float,
        "0.10",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--embedding",
        "Restrict to only embedding use case",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--rerank",
        "Enable reranking endpoint",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--embd-normalize",
        "Normalization for embeddings (-1=none, 0=max abs int16, 1=taxicab, 2=euclidean)",
        ArgType::Int,
        "2",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--static-path",
        "Path to serve static files from",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--models-dir",
        "Directory containing models for router server",
        ArgType::Path,
        "",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--models-preset",
        "Path to INI file with model presets for router server",
        ArgType::Path,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--models-max",
        "Maximum number of models to load simultaneously (0 = unlimited)",
        ArgType::Int,
        "4",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--models-autoload",
        "Automatically load models",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--ui",
        "Enable the Web UI",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--ui-config",
        "JSON that provides default UI settings",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--tools",
        "Built-in tools for AI agents (all, or comma-separated: read_file,file_glob_search,...)",
        ArgType::String,
        "",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--agent",
        "Enable CORS proxy and all built-in tools",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--context-shift",
        "Use context shift on infinite text generation",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        false,
        true,
    ),
    ServerArg::new(
        "--warmup",
        "Perform warmup with an empty run",
        ArgType::Bool,
        "true",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--spm-infill",
        "Use Suffix/Prefix/Middle pattern for infill",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--pooling",
        "Pooling type for embeddings (none/mean/cls/last/rank)",
        ArgType::String,
        "model default",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--special",
        "Special tokens output enabled",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--sleep-idle-seconds",
        "Seconds of idleness before server sleeps (-1 = disabled)",
        ArgType::Int,
        "-1",
        ArgCategory::Server,
        true,
        false,
    ),
    ServerArg::new(
        "--lora-init-without-apply",
        "Load LoRA adapters without applying them",
        ArgType::Bool,
        "false",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-ram",
        "Maximum cache size in MiB (-1 = no limit, 0 = disable)",
        ArgType::Int,
        "8192",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--kv-unified",
        "Use single unified KV buffer shared across all sequences",
        ArgType::Bool,
        "auto",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--ctx-checkpoints",
        "Max number of context checkpoints per slot",
        ArgType::Int,
        "32",
        ArgCategory::Server,
        true,
        true,
    ),
    ServerArg::new(
        "--checkpoint-min-step",
        "Minimum spacing between context checkpoints in tokens",
        ArgType::Int,
        "8192",
        ArgCategory::Server,
        true,
        true,
    ),
];

// ── Multimodal Args ──────────────────────────────────────────────────────────

pub static MULTIMODAL_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--mmproj",
        "Path to multimodal projector file",
        ArgType::Path,
        "",
        ArgCategory::Multimodal,
        false,
        true,
    ),
    ServerArg::new(
        "--mmproj-url",
        "URL to multimodal projector file",
        ArgType::String,
        "",
        ArgCategory::Multimodal,
        true,
        true,
    ),
    ServerArg::new(
        "--mmproj-auto",
        "Automatically use multimodal projector if available",
        ArgType::Bool,
        "true",
        ArgCategory::Multimodal,
        true,
        true,
    ),
    ServerArg::new(
        "--mmproj-offload",
        "Enable GPU offloading for multimodal projector",
        ArgType::Bool,
        "true",
        ArgCategory::Multimodal,
        true,
        true,
    ),
    ServerArg::new(
        "--image-min-tokens",
        "Minimum tokens each image can take (vision models with dynamic resolution)",
        ArgType::Int,
        "from model",
        ArgCategory::Multimodal,
        true,
        false,
    ),
    ServerArg::new(
        "--image-max-tokens",
        "Maximum tokens each image can take (vision models with dynamic resolution)",
        ArgType::Int,
        "from model",
        ArgCategory::Multimodal,
        true,
        false,
    ),
    ServerArg::new(
        "--mtmd-batch-max-tokens",
        "Maximum image tokens per batch when encoding images",
        ArgType::Int,
        "1024",
        ArgCategory::Multimodal,
        true,
        false,
    ),
];

// ── Speculative Decoding Args ────────────────────────────────────────────────

pub static SPECULATIVE_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--spec-type",
        "Types of speculative decoding (none,draft-simple,draft-eagle3,...)",
        ArgType::String,
        "none",
        ArgCategory::Speculative,
        true,
        true,
    ),
    ServerArg::new(
        "--spec-draft-n-max",
        "Number of tokens to draft for speculative decoding",
        ArgType::Int,
        "3",
        ArgCategory::Speculative,
        true,
        false,
    ),
    ServerArg::new(
        "--spec-draft-n-min",
        "Minimum number of draft tokens to use",
        ArgType::Int,
        "0",
        ArgCategory::Speculative,
        true,
        false,
    ),
    ServerArg::new(
        "--spec-draft-p-split",
        "Speculative decoding split probability",
        ArgType::Float,
        "0.10",
        ArgCategory::Speculative,
        true,
        false,
    ),
    ServerArg::new(
        "--spec-draft-p-min",
        "Minimum speculative decoding probability (greedy)",
        ArgType::Float,
        "0.00",
        ArgCategory::Speculative,
        true,
        false,
    ),
];

// ── Draft Model Args ─────────────────────────────────────────────────────────

pub static DRAFT_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--model-draft",
        "Draft model for speculative decoding",
        ArgType::Path,
        "",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--hf-repo-draft",
        "Hugging Face repository for draft model",
        ArgType::String,
        "",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--threads-draft",
        "Threads for draft model generation",
        ArgType::Int,
        "same as --threads",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--n-gpu-layers-draft",
        "Draft model layers to store in VRAM",
        ArgType::String,
        "auto",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--device-draft",
        "Devices for draft model offloading",
        ArgType::List,
        "",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-type-k-draft",
        "KV cache data type for K in draft model",
        ArgType::String,
        "f16",
        ArgCategory::Draft,
        true,
        true,
    ),
    ServerArg::new(
        "--cache-type-v-draft",
        "KV cache data type for V in draft model",
        ArgType::String,
        "f16",
        ArgCategory::Draft,
        true,
        true,
    ),
];

// ── Logging Args ─────────────────────────────────────────────────────────────

pub static LOGGING_ARGS: &[ServerArg] = &[
    ServerArg::new(
        "--verbose",
        "Enable verbose server output",
        ArgType::Bool,
        "false",
        ArgCategory::Logging,
        false,
        false,
    ),
    ServerArg::new(
        "--verbosity",
        "Verbosity threshold (0=generic, 1=error, 2=warning, 3=info, 4=trace, 5=debug)",
        ArgType::Int,
        "3",
        ArgCategory::Logging,
        false,
        false,
    ),
    ServerArg::new(
        "--log-disable",
        "Disable logging",
        ArgType::Bool,
        "false",
        ArgCategory::Logging,
        false,
        false,
    ),
    ServerArg::new(
        "--log-file",
        "Log to file",
        ArgType::Path,
        "",
        ArgCategory::Logging,
        false,
        false,
    ),
    ServerArg::new(
        "--log-colors",
        "Colored logging (on/off/auto)",
        ArgType::String,
        "auto",
        ArgCategory::Logging,
        false,
        false,
    ),
    ServerArg::new(
        "--log-prefix",
        "Enable prefix in log messages",
        ArgType::Bool,
        "false",
        ArgCategory::Logging,
        true,
        false,
    ),
    ServerArg::new(
        "--log-timestamps",
        "Enable timestamps in log messages",
        ArgType::Bool,
        "false",
        ArgCategory::Logging,
        true,
        false,
    ),
    ServerArg::new(
        "--log-prompts-dir",
        "Log prompts to directory (debugging, disabled by default)",
        ArgType::Path,
        "",
        ArgCategory::Logging,
        true,
        false,
    ),
    ServerArg::new(
        "--offline",
        "Offline mode: forces use of cache, prevents network access",
        ArgType::Bool,
        "false",
        ArgCategory::Logging,
        true,
        true,
    ),
];

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_args_populated() {
        let args = ArgCatalog::all();
        assert!(args.len() > 100);
    }

    #[test]
    fn test_find_by_name() {
        let results = ArgCatalog::find("--port");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "--port");
        assert_eq!(results[0].default_value, "8080");
    }

    #[test]
    fn test_find_by_description() {
        let results = ArgCatalog::find("temperature");
        assert!(results.iter().any(|a| a.name == "--temp"));
    }

    #[test]
    fn test_find_partial_match() {
        let results = ArgCatalog::find("gpu");
        assert!(results.len() >= 2);
    }

    #[test]
    fn test_by_category_common() {
        let args = ArgCatalog::by_category(ArgCategory::Common);
        assert!(args.len() >= 15);
        assert!(args.iter().any(|a| a.name == "--model"));
        assert!(args.iter().any(|a| a.name == "--n-gpu-layers"));
    }

    #[test]
    fn test_by_category_sampling() {
        let args = ArgCatalog::by_category(ArgCategory::Sampling);
        assert!(args.len() >= 15);
        assert!(args.iter().any(|a| a.name == "--temp"));
        assert!(args.iter().any(|a| a.name == "--top-k"));
    }

    #[test]
    fn test_by_category_server() {
        let args = ArgCatalog::by_category(ArgCategory::Server);
        assert!(args.len() >= 20);
        assert!(args.iter().any(|a| a.name == "--port"));
        assert!(args.iter().any(|a| a.name == "--host"));
    }

    #[test]
    fn test_get_direct() {
        let arg = ArgCatalog::get("--temp");
        assert!(arg.is_some());
        let arg = arg.unwrap();
        assert_eq!(arg.arg_type, ArgType::Float);
        assert_eq!(arg.category, ArgCategory::Sampling);
    }

    #[test]
    fn test_get_nonexistent() {
        assert!(ArgCatalog::get("--does-not-exist").is_none());
    }

    #[test]
    fn test_find_no_results() {
        let results = ArgCatalog::find("xyzzy");
        assert!(results.is_empty());
    }

    #[test]
    fn test_categories_count() {
        assert_eq!(ArgCatalog::categories().len(), 7);
    }

    #[test]
    fn test_arg_type_display() {
        assert_eq!(ArgType::Int.to_string(), "int");
        assert_eq!(ArgType::Float.to_string(), "float");
        assert_eq!(ArgType::String.to_string(), "string");
        assert_eq!(ArgType::Bool.to_string(), "bool");
        assert_eq!(ArgType::Path.to_string(), "path");
        assert_eq!(ArgType::List.to_string(), "list");
    }

    #[test]
    fn test_category_display() {
        assert_eq!(ArgCategory::Common.to_string(), "Common");
        assert_eq!(ArgCategory::Sampling.to_string(), "Sampling");
        assert_eq!(ArgCategory::Server.to_string(), "Server");
        assert_eq!(ArgCategory::Multimodal.to_string(), "Multimodal");
        assert_eq!(ArgCategory::Speculative.to_string(), "Speculative");
        assert_eq!(ArgCategory::Logging.to_string(), "Logging");
        assert_eq!(ArgCategory::Draft.to_string(), "Draft");
    }

    #[test]
    fn test_advanced_vs_basic() {
        let all = ArgCatalog::all();
        let advanced: Vec<_> = all.iter().filter(|a| a.is_advanced).collect();
        let basic: Vec<_> = all.iter().filter(|a| !a.is_advanced).collect();
        assert!(!advanced.is_empty());
        assert!(!basic.is_empty());
    }

    #[test]
    fn test_requires_restart() {
        let all = ArgCatalog::all();
        let restart: Vec<_> = all.iter().filter(|a| a.requires_restart).collect();
        let no_restart: Vec<_> = all.iter().filter(|a| !a.requires_restart).collect();
        assert!(!restart.is_empty());
        assert!(!no_restart.is_empty());
    }

    #[test]
    fn test_find_case_insensitive() {
        let results = ArgCatalog::find("PORT");
        assert!(results.iter().any(|a| a.name == "--port"));
    }

    #[test]
    fn test_find_in_description_case_insensitive() {
        let results = ArgCatalog::find("FLASH");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "--flash-attn");
    }
}
