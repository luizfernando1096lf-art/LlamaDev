namespace LlamaDev.UI.Core.Models;

public class InferenceInspectorModel
{
    public string ModelName { get; set; } = "";
    public string Backend { get; set; } = "";
    public string ServerEndpoint { get; set; } = "";
    public string ContextSize { get; set; } = "";
    public string StopReason { get; set; } = "";

    public int PromptTokens { get; set; }
    public int CompletionTokens { get; set; }
    public int TotalTokens { get; set; }

    public double PromptTimeMs { get; set; }
    public double GenerationTimeMs { get; set; }
    public double TotalTimeMs { get; set; }

    public double PromptTokensPerSec { get; set; }
    public double GenerationTokensPerSec { get; set; }

    public int NThreads { get; set; }
    public int NGpuLayers { get; set; }
    public int BatchSize { get; set; }
    public int UBatch { get; set; }
    public bool FlashAttention { get; set; }

    public double Temperature { get; set; }
    public int TopK { get; set; }
    public double TopP { get; set; }
    public double MinP { get; set; }
    public int Seed { get; set; }

    public int RequestsSent { get; set; }

    public bool HasTiming => PromptTimeMs > 0 || GenerationTimeMs > 0;
    public bool HasSampling => Temperature != 0 || TopK != 0 || TopP != 0;
}
