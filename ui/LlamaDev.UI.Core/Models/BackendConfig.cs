namespace LlamaDev.UI.Core.Models;

public class BackendConfig
{
    public string LlamaCppPath { get; set; } = "llama.cpp";
    public string ModelsDir { get; set; } = "models";
    public string DefaultModel { get; set; } = string.Empty;
}
