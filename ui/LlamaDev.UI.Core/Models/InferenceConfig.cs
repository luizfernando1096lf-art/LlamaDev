namespace LlamaDev.UI.Core.Models;

public class InferenceConfig
{
    public int CtxSize { get; set; } = 4096;
    public int NGpuLayers { get; set; } = 0;
    public int NThreads { get; set; } = 4;
}
