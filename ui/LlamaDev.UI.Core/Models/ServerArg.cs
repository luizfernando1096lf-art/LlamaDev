namespace LlamaDev.UI.Core.Models;

public enum ArgType { String, Int, Float, Bool, Path, List }

public enum ArgCategory { Common, Sampling, Server, Multimodal, Speculative, Logging, Draft }

public class ServerArg
{
    public string Name { get; set; } = "";
    public string Description { get; set; } = "";
    public ArgType ArgType { get; set; }
    public string DefaultValue { get; set; } = "";
    public ArgCategory Category { get; set; }
    public bool IsAdvanced { get; set; }
    public bool RequiresRestart { get; set; }
}
