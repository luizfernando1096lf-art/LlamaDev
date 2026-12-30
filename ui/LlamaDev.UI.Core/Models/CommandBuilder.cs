using System.Text;

namespace LlamaDev.UI.Core.Models;

public static class CommandBuilder
{
    public static List<string> BuildFromProfileAndSettings(
        ModelProfile profile,
        Dictionary<string, string> settings)
    {
        var cmd = new List<string>();

        var exeName = Path.GetFileName(profile.Backend.LlamaCppPath);
        if (string.IsNullOrEmpty(exeName))
            exeName = "llama-server";
        cmd.Add(exeName);

        if (!string.IsNullOrEmpty(profile.Backend.DefaultModel))
        {
            var rawModel = profile.Backend.DefaultModel.Trim();
            if (rawModel.Contains(".."))
                rawModel = Path.GetFileName(rawModel);
            string modelPath;
            if (rawModel.Contains(Path.DirectorySeparatorChar) || rawModel.Contains('/'))
            {
                // Must be within ModelsDir
                try
                {
                    var full = Path.GetFullPath(rawModel);
                    if (!string.IsNullOrEmpty(profile.Backend.ModelsDir)
                        && !LlamaDev.UI.Core.Helpers.PathSafety.IsWithinDirectory(full, profile.Backend.ModelsDir))
                        modelPath = Path.Combine(profile.Backend.ModelsDir, Path.GetFileName(rawModel));
                    else
                        modelPath = rawModel;
                }
                catch { modelPath = Path.Combine(profile.Backend.ModelsDir, Path.GetFileName(rawModel)); }
            }
            else
            {
                modelPath = Path.Combine(profile.Backend.ModelsDir, rawModel);
            }
            cmd.Add("--model");
            cmd.Add(modelPath);
        }

        cmd.Add("--host");
        cmd.Add(NormalizeHost(profile.Server.Url));

        cmd.Add("--port");
        cmd.Add(profile.Server.Port.ToString());

        cmd.Add("--ctx-size");
        cmd.Add(profile.Inference.CtxSize.ToString());

        cmd.Add("--n-gpu-layers");
        cmd.Add(profile.Inference.NGpuLayers.ToString());

        cmd.Add("--threads");
        cmd.Add(profile.Inference.NThreads.ToString());

        var baseKeys = new HashSet<string>
        {
            "--model", "--host", "--port", "--ctx-size", "--n-gpu-layers", "--threads"
        };

        var keyRegex = new System.Text.RegularExpressions.Regex(@"^--[a-z0-9\-]+$", System.Text.RegularExpressions.RegexOptions.Compiled);
        var sorted = settings
            .Where(kvp => !baseKeys.Contains(kvp.Key) && !string.IsNullOrEmpty(kvp.Value))
            .Where(kvp => keyRegex.IsMatch(kvp.Key) && !kvp.Value.TrimStart().StartsWith("-"))
            .OrderBy(kvp => kvp.Key)
            .ToList();

        foreach (var (key, value) in sorted)
        {
            cmd.Add(key);
            cmd.Add(value);
        }

        return cmd;
    }

    /// <summary>Preview-only: builds a display string. NEVER pass to a shell;
    /// execution must use <see cref="BuildFromProfileAndSettings"/> + ProcessStartInfo.ArgumentList.</summary>
    public static string BuildString(ModelProfile profile, Dictionary<string, string> settings)
    {
        var parts = BuildFromProfileAndSettings(profile, settings);

        var fullPath = profile.Backend.LlamaCppPath;
        if (fullPath.Contains(' '))
        {
            parts[0] = $"\"{fullPath}\"";
        }

        var sb = new StringBuilder();
        for (int i = 0; i < parts.Count; i++)
        {
            if (i > 0) sb.Append(' ');

            var p = parts[i];
            if (p.Contains(' ') && !p.StartsWith('"'))
            {
                sb.Append('"');
                sb.Append(p.Replace("\"", "\\\""));
                sb.Append('"');
            }
            else
            {
                sb.Append(p);
            }
        }

        return sb.ToString();
    }

    private static string NormalizeHost(string urlOrHost)
    {
        if (string.IsNullOrWhiteSpace(urlOrHost))
            return "127.0.0.1";

        var value = urlOrHost.Trim();
        if (value.StartsWith("http://", StringComparison.OrdinalIgnoreCase)
            || value.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
        {
            if (Uri.TryCreate(value, UriKind.Absolute, out var uri) && !string.IsNullOrEmpty(uri.Host))
                return uri.Host;
        }

        var slash = value.IndexOf('/');
        return slash >= 0 ? value.Substring(0, slash) : value;
    }
}
