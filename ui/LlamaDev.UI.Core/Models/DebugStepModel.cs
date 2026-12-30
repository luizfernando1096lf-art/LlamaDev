namespace LlamaDev.UI.Core.Models;

public class DebugStepModel
{
    public int Step { get; set; }
    public string Name { get; set; } = "";
    public string Status { get; set; } = "pending";
    public string Elapsed { get; set; } = "";
    public string Error { get; set; } = "";
    public string Details { get; set; } = "";
    public bool IsRunning => Status == "running";
    public bool IsComplete => Status == "completed";
    public bool IsError => Status == "error";
    public bool IsSkipped => Status == "skipped";
    public string StatusIcon => Status switch
    {
        "completed" => "\u2713",
        "error" => "\u2717",
        "running" => "\u25B6",
        "skipped" => "\u2192",
        _ => "\u25CB"
    };
}
