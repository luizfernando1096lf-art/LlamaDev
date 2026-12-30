namespace LlamaDev.UI.Core.Models;

public class ModelProfile
{
    public string Name { get; set; } = string.Empty;
    public BackendConfig Backend { get; set; } = new();
    public ServerConfig Server { get; set; } = new();
    public InferenceConfig Inference { get; set; } = new();

    public ModelProfile Clone()
    {
        return new ModelProfile
        {
            Name = Name,
            Backend = new BackendConfig
            {
                LlamaCppPath = Backend.LlamaCppPath,
                ModelsDir = Backend.ModelsDir,
                DefaultModel = Backend.DefaultModel
            },
            Server = new ServerConfig
            {
                Url = Server.Url,
                Port = Server.Port
            },
            Inference = new InferenceConfig
            {
                CtxSize = Inference.CtxSize,
                NGpuLayers = Inference.NGpuLayers,
                NThreads = Inference.NThreads
            }
        };
    }
}
