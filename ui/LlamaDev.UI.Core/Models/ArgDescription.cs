using System.Text.Json;
using System.Text.Json.Serialization;

namespace LlamaDev.UI.Core.Models;

public enum ImpactLevel
{
    None,
    Low,
    Medium,
    High
}

public class ArgDescription
{
    [JsonPropertyName("name")]
    public string Name { get; set; } = "";

    [JsonPropertyName("description")]
    public string Description { get; set; } = "";

    [JsonPropertyName("when_use")]
    public string WhenUse { get; set; } = "";

    [JsonPropertyName("when_avoid")]
    public string WhenAvoid { get; set; } = "";

    [JsonPropertyName("impact_cpu")]
    public ImpactLevel ImpactCpu { get; set; }

    [JsonPropertyName("impact_gpu")]
    public ImpactLevel ImpactGpu { get; set; }

    [JsonPropertyName("impact_ram")]
    public ImpactLevel ImpactRam { get; set; }

    [JsonPropertyName("impact_vram")]
    public ImpactLevel ImpactVram { get; set; }

    [JsonPropertyName("impact_speed")]
    public ImpactLevel ImpactSpeed { get; set; }

    [JsonPropertyName("impact_quality")]
    public ImpactLevel ImpactQuality { get; set; }
}

public static class ArgDescriptionCatalog
{
    private static readonly Dictionary<string, ArgDescription> _descriptions = new();
    private static bool _loaded;
    private static readonly object _loadLock = new();

    public static void Load()
    {
        if (_loaded) return;
        lock (_loadLock)
        {
            if (_loaded) return;

            var categories = new[] { "common", "sampling", "server", "multimodal", "speculative", "draft", "logging" };
            var baseDir = AppDomain.CurrentDomain.BaseDirectory;

            foreach (var category in categories)
            {
                var filePath = Path.Combine(baseDir, "Data", $"arg_{category}.json");
                if (!File.Exists(filePath))
                    filePath = Path.Combine(baseDir, $"arg_{category}.json");

                if (!File.Exists(filePath)) continue;

                try
                {
                    var info = new FileInfo(filePath);
                    if (info.Length > 1024 * 1024) continue;
                    var json = File.ReadAllText(filePath);
                    var entries = JsonSerializer.Deserialize<List<ArgDescription>>(json);
                    if (entries != null)
                    {
                        foreach (var entry in entries)
                            _descriptions[entry.Name] = entry;
                    }
                }
                catch
                {
                    // Skip unreadable/corrupt category file
                }
            }

            _loaded = true;
        }
    }

    public static ArgDescription? Get(string argName)
    {
        Load();
        return _descriptions.TryGetValue(argName, out var desc) ? desc : null;
    }

    public static List<ArgDescription> All()
    {
        Load();
        return _descriptions.Values.ToList();
    }

    public static int Count()
    {
        Load();
        return _descriptions.Count;
    }
}
