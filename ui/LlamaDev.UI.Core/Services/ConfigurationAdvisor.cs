using System;
using System.Collections.Generic;

namespace LlamaDev.UI.Core.Services;

public class Recommendation
{
    public string Parameter { get; set; } = "";
    public string SuggestedValue { get; set; } = "";
    public string Reason { get; set; } = "";
    public string Impact { get; set; } = "";
    public string Category { get; set; } = "";
}

public class AdvisorReport
{
    public DateTime GeneratedAt { get; set; }
    public string HardwareSummary { get; set; } = "";
    public List<Recommendation> Recommendations { get; set; } = new();
}

public static class ConfigurationAdvisor
{
    public static AdvisorReport Analyze(HardwareProfile profile)
    {
        var report = new AdvisorReport
        {
            GeneratedAt = DateTime.Now,
            HardwareSummary = BuildSummary(profile)
        };

        var ramGb = ParseRamGb(profile.RamTotal);
        var vramGb = ParseVramGb(profile.GpuVram);
        var hasCuda = profile.CudaAvailable.Contains("Available", StringComparison.OrdinalIgnoreCase);
        var threads = profile.CpuThreads > 0 ? profile.CpuThreads : Environment.ProcessorCount;

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Context Size",
            SuggestedValue = RecommendContextSize(ramGb, vramGb, hasCuda),
            Reason = RecommendContextSizeReason(ramGb, vramGb, hasCuda),
            Impact = "Higher values allow longer conversations but require more RAM/VRAM. Exceeding available memory causes crashes.",
            Category = "Inference"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "GPU Layers",
            SuggestedValue = RecommendGpuLayers(hasCuda, vramGb),
            Reason = RecommendGpuLayersReason(hasCuda, vramGb),
            Impact = "Offloading layers to GPU speeds up inference significantly. Setting too high for available VRAM causes errors.",
            Category = "Inference"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Threads",
            SuggestedValue = threads.ToString(),
            Reason = $"CPU has {threads} logical processors. Using all threads maximizes CPU inference speed.",
            Impact = "More threads = faster CPU inference. Using more than available threads causes contention and slowdown.",
            Category = "Performance"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Flash Attention",
            SuggestedValue = hasCuda ? "true" : "false",
            Reason = hasCuda
                ? "CUDA available. Flash Attention reduces VRAM usage and improves speed with compatible models."
                : "No CUDA GPU detected. Flash Attention provides minimal benefit without GPU acceleration.",
            Impact = "Reduces VRAM usage by ~20% and improves speed. May cause issues with some older models.",
            Category = "Performance"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Batch Size",
            SuggestedValue = RecommendBatchSize(ramGb, hasCuda),
            Reason = RecommendBatchSizeReason(ramGb, hasCuda),
            Impact = "Larger batches improve throughput for parallel processing. Uses more memory per batch.",
            Category = "Performance"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "UBatch",
            SuggestedValue = RecommendUBatch(ramGb, hasCuda),
            Reason = RecommendUBatchReason(ramGb, hasCuda),
            Impact = "Micro-batch size for fine-grained processing. Smaller values use less memory but may reduce throughput.",
            Category = "Performance"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Context Window",
            SuggestedValue = RecommendContextWindow(ramGb, vramGb),
            Reason = RecommendContextWindowReason(ramGb, vramGb),
            Impact = "Defines maximum conversation history. Larger windows improve coherence but require proportionally more memory.",
            Category = "Inference"
        });

        report.Recommendations.Add(new Recommendation
        {
            Parameter = "Temperature",
            SuggestedValue = "0.7",
            Reason = "Standard balanced temperature. Lower values (0.1-0.3) for factual tasks, higher (0.8-1.0) for creative tasks.",
            Impact = "Controls randomness in responses. Lower = more deterministic, Higher = more creative but less predictable.",
            Category = "Quality"
        });

        return report;
    }

    private static string BuildSummary(HardwareProfile profile)
    {
        var parts = new List<string>();
        parts.Add($"CPU: {profile.CpuName}");
        parts.Add($"RAM: {profile.RamTotal}");

        if (!profile.GpuName.Contains("Not detected"))
        {
            parts.Add($"GPU: {profile.GpuName} ({profile.GpuVram} VRAM)");
            parts.Add($"CUDA: {profile.CudaAvailable}");
        }
        else
        {
            parts.Add("GPU: Not detected (CPU-only mode)");
        }

        return string.Join(" | ", parts);
    }

    private static double ParseRamGb(string ram)
    {
        if (string.IsNullOrWhiteSpace(ram)) return 8;
        var match = System.Text.RegularExpressions.Regex.Match(ram, @"([\d.]+)");
        if (match.Success && double.TryParse(match.Groups[1].Value, System.Globalization.NumberStyles.Float,
            System.Globalization.CultureInfo.InvariantCulture, out var gb))
            return gb;
        return 8;
    }

    private static double ParseVramGb(string vram)
    {
        if (string.IsNullOrWhiteSpace(vram)) return 0;
        var match = System.Text.RegularExpressions.Regex.Match(vram, @"([\d.]+)\s*(MiB|MB|GiB|GB|KB|B)?", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
        if (match.Success && double.TryParse(match.Groups[1].Value, System.Globalization.NumberStyles.Float,
            System.Globalization.CultureInfo.InvariantCulture, out var value))
        {
            var unit = match.Groups[2].Value.ToUpperInvariant();
            return unit switch
            {
                "MIB" or "MB" => value / 1024.0,
                "KIB" or "KB" => value / (1024.0 * 1024.0),
                "B" => value / (1024.0 * 1024.0 * 1024.0),
                _ => value // GIB/GB or no unit = GB
            };
        }
        return 0;
    }

    private static string RecommendContextSize(double ramGb, double vramGb, bool hasCuda)
    {
        if (hasCuda && vramGb >= 12) return "8192";
        if (hasCuda && vramGb >= 8) return "4096";
        if (hasCuda && vramGb >= 4) return "2048";
        if (ramGb >= 32) return "4096";
        if (ramGb >= 16) return "2048";
        if (ramGb >= 8) return "1024";
        return "512";
    }

    private static string RecommendContextSizeReason(double ramGb, double vramGb, bool hasCuda)
    {
        if (hasCuda && vramGb >= 12)
            return $"{vramGb:F1} GB VRAM available. Large context fits comfortably in GPU memory.";
        if (hasCuda && vramGb >= 8)
            return $"{vramGb:F1} GB VRAM available. Moderate context size balances quality and memory.";
        if (hasCuda && vramGb >= 4)
            return $"{vramGb:F1} GB VRAM available. Conservative context to avoid VRAM overflow.";
        if (ramGb >= 32)
            return $"{ramGb:F1} GB RAM available. Large CPU-only context feasible.";
        if (ramGb >= 16)
            return $"{ramGb:F1} GB RAM available. Moderate CPU-only context.";
        if (ramGb >= 8)
            return $"{ramGb:F1} GB RAM available. Small context to leave room for OS.";
        return $"Limited RAM ({ramGb:F1} GB). Minimum context recommended.";
    }

    private static string RecommendGpuLayers(bool hasCuda, double vramGb)
    {
        if (!hasCuda) return "0";
        if (vramGb >= 12) return "99";
        if (vramGb >= 8) return "35";
        if (vramGb >= 4) return "20";
        return "10";
    }

    private static string RecommendGpuLayersReason(bool hasCuda, double vramGb)
    {
        if (!hasCuda)
            return "No CUDA GPU detected. All layers will run on CPU.";
        if (vramGb >= 12)
            return $"{vramGb:F1} GB VRAM sufficient to offload all model layers to GPU.";
        if (vramGb >= 8)
            return $"{vramGb:F1} GB VRAM. Partial offload recommended to leave room for context.";
        if (vramGb >= 4)
            return $"{vramGb:F1} GB VRAM. Limited offload to avoid VRAM overflow.";
        return $"Only {vramGb:F1} GB VRAM. Minimal GPU offload recommended.";
    }

    private static string RecommendBatchSize(double ramGb, bool hasCuda)
    {
        if (hasCuda && ramGb >= 16) return "512";
        if (hasCuda && ramGb >= 8) return "256";
        if (ramGb >= 16) return "256";
        if (ramGb >= 8) return "128";
        return "64";
    }

    private static string RecommendBatchSizeReason(double ramGb, bool hasCuda)
    {
        if (hasCuda && ramGb >= 16)
            return "Sufficient memory for large batches. Improves throughput for parallel processing.";
        if (hasCuda && ramGb >= 8)
            return "Moderate batch size balances throughput and memory usage.";
        if (ramGb >= 16)
            return "CPU-only mode with good RAM. Moderate batch size for stable performance.";
        if (ramGb >= 8)
            return "CPU-only with limited RAM. Conservative batch size.";
        return "Limited resources. Small batch size to prevent memory issues.";
    }

    private static string RecommendUBatch(double ramGb, bool hasCuda)
    {
        if (hasCuda && ramGb >= 16) return "512";
        if (hasCuda && ramGb >= 8) return "256";
        if (ramGb >= 16) return "256";
        if (ramGb >= 8) return "128";
        return "64";
    }

    private static string RecommendUBatchReason(double ramGb, bool hasCuda)
    {
        if (hasCuda && ramGb >= 16)
            return "Large micro-batch for optimal GPU utilization.";
        if (hasCuda && ramGb >= 8)
            return "Moderate micro-batch for balanced GPU processing.";
        if (ramGb >= 16)
            return "CPU-only with good RAM. Moderate micro-batch.";
        if (ramGb >= 8)
            return "CPU-only with limited RAM. Small micro-batch.";
        return "Limited resources. Minimal micro-batch.";
    }

    private static string RecommendContextWindow(double ramGb, double vramGb)
    {
        if (vramGb >= 12) return "8192";
        if (vramGb >= 8) return "4096";
        if (ramGb >= 32) return "4096";
        if (ramGb >= 16) return "2048";
        if (ramGb >= 8) return "1024";
        return "512";
    }

    private static string RecommendContextWindowReason(double ramGb, double vramGb)
    {
        if (vramGb >= 12)
            return $"{vramGb:F1} GB VRAM supports large context windows for long conversations.";
        if (vramGb >= 8)
            return $"{vramGb:F1} GB VRAM. Moderate context window for balanced performance.";
        if (ramGb >= 32)
            return $"{ramGb:F1} GB RAM. Large context feasible in CPU-only mode.";
        if (ramGb >= 16)
            return $"{ramGb:F1} GB RAM. Moderate context for CPU inference.";
        if (ramGb >= 8)
            return $"{ramGb:F1} GB RAM. Small context to preserve system stability.";
        return $"Limited memory ({ramGb:F1} GB). Minimum context window.";
    }
}
