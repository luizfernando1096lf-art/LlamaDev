namespace LlamaDev.UI.Core.Models;

public enum LlamaParamCategory
{
    Hardware,
    Context,
    Sampling,
    Server,
    Model,
    Performance,
    Logs
}

public enum LlamaParamDataType
{
    Int,
    Double,
    Bool,
    String
}

public class LlamaParam
{
    public string Id { get; set; } = "";
    public string DisplayName { get; set; } = "";
    public string Flag { get; set; } = "";
    public string Description { get; set; } = "";
    public LlamaParamCategory Category { get; set; }
    public LlamaParamDataType DataType { get; set; }
    public object DefaultValue { get; set; } = "";
    public object? CurrentValue { get; set; }
    public object? RecommendedValue { get; set; }
    public double? MinValue { get; set; }
    public double? MaxValue { get; set; }
    public string ImpactPerformance { get; set; } = "";
    public string ImpactQuality { get; set; } = "";
    public string ImpactRam { get; set; } = "";
    public string ImpactVram { get; set; } = "";
    public bool RequiresRestart { get; set; }
    public string[] SearchTerms { get; set; } = Array.Empty<string>();

    public object GetEffectiveValue()
    {
        return CurrentValue ?? DefaultValue;
    }

    public bool IsDefault()
    {
        if (CurrentValue == null) return true;
        return CurrentValue.ToString() == DefaultValue.ToString();
    }
}
