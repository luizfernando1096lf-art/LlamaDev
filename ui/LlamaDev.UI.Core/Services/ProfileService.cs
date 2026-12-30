using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Services;

public static class ProfileService
{
    private static readonly System.Text.RegularExpressions.Regex NameRegex =
        new(@"^[A-Za-z0-9_\- ]{1,64}$", System.Text.RegularExpressions.RegexOptions.Compiled);

    public static bool IsValidProfileName(string name) =>
        !string.IsNullOrWhiteSpace(name) && NameRegex.IsMatch(name);

    public static string GetDefaultPath()
    {
        var appData = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
        return Path.Combine(appData, "llamadev", "profiles.toml");
    }

    public static ProfileStore Load(string path)
    {
        if (!File.Exists(path))
            return new ProfileStore();

        try
        {
            var info = new FileInfo(path);
            if (info.Length > 1024 * 1024)
                return new ProfileStore();
            var toml = File.ReadAllText(path);
            return ParseToml(toml);
        }
        catch
        {
            return new ProfileStore();
        }
    }

    public static void Save(ProfileStore store, string path)
    {
        // Sanitize: drop profiles with invalid names (TOML injection guard)
        foreach (var name in store.Profiles.Keys.ToList())
        {
            if (!IsValidProfileName(name))
                store.Profiles.Remove(name);
        }
        if (store.Active != null && !store.Profiles.ContainsKey(store.Active))
            store.Active = null;

        var dir = Path.GetDirectoryName(path);
        if (!string.IsNullOrEmpty(dir))
            Directory.CreateDirectory(dir);

        var toml = GenerateToml(store);
        var tmp = path + ".tmp." + Guid.NewGuid().ToString("N");
        try
        {
            File.WriteAllText(tmp, toml);
            File.Move(tmp, path, overwrite: true);
        }
        finally
        {
            try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
        }
    }

    private static ProfileStore ParseToml(string toml)
    {
        var store = new ProfileStore();
        var lines = toml.Split('\n');
        string? currentProfile = null;
        string? currentSection = null;

        foreach (var rawLine in lines)
        {
            var line = rawLine.Trim();
            if (string.IsNullOrEmpty(line) || line.StartsWith('#'))
                continue;

            if (line.StartsWith('[') && line.EndsWith(']'))
            {
                var header = line[1..^1].Trim();
                if (header.StartsWith("profiles."))
                {
                    var remainder = header["profiles.".Length..];
                    var dotIndex = remainder.IndexOf('.');
                    var name = dotIndex >= 0 ? remainder[..dotIndex] : remainder;
                    if (IsValidProfileName(name))
                    {
                        currentProfile = name;
                        currentSection = dotIndex >= 0 ? remainder[(dotIndex + 1)..] : null;
                    }
                    else
                    {
                        currentProfile = null;
                        currentSection = null;
                    }
                }
                else
                {
                    currentProfile = null;
                    currentSection = null;
                }
                continue;
            }

            var eqIndex = line.IndexOf('=');
            if (eqIndex < 0) continue;

            var key = line[..eqIndex].Trim();
            var value = StripInlineComment(line[(eqIndex + 1)..].Trim());

            if (currentProfile == null && currentSection == null)
            {
                if (key == "active")
                    store.Active = ParseString(value);
                continue;
            }

            if (currentProfile != null)
            {
                if (!store.Profiles.ContainsKey(currentProfile))
                    store.Profiles[currentProfile] = new ModelProfile { Name = currentProfile };

                var profile = store.Profiles[currentProfile];

                if (currentSection == "backend")
                {
                    switch (key)
                    {
                        case "llama_cpp_path": profile.Backend.LlamaCppPath = ParseString(value); break;
                        case "models_dir": profile.Backend.ModelsDir = ParseString(value); break;
                        case "default_model": profile.Backend.DefaultModel = ParseString(value); break;
                    }
                }
                else if (currentSection == "server")
                {
                    switch (key)
                    {
                        case "url": profile.Server.Url = ParseString(value); break;
                        case "port":
                            profile.Server.Port = int.TryParse(value, out var p) && p is >= 1 and <= 65535 ? p : 8080;
                            break;
                    }
                }
                else if (currentSection == "inference")
                {
                    switch (key)
                    {
                        case "ctx_size": profile.Inference.CtxSize = int.TryParse(value, out var c) ? c : 4096; break;
                        case "n_gpu_layers": profile.Inference.NGpuLayers = int.TryParse(value, out var g) ? g : 0; break;
                        case "n_threads": profile.Inference.NThreads = int.TryParse(value, out var t) ? t : 4; break;
                    }
                }
            }
        }

        // Drop dangling active references so callers never see an active profile that doesn't exist.
        if (store.Active != null && !store.Profiles.ContainsKey(store.Active))
            store.Active = null;

        return store;
    }

    private static string StripInlineComment(string value)
    {
        bool inQuotes = false;
        for (int i = 0; i < value.Length; i++)
        {
            char c = value[i];
            if (c == '"')
            {
                int backslashes = 0;
                for (int j = i - 1; j >= 0 && value[j] == '\\'; j--) backslashes++;
                if (backslashes % 2 == 0) inQuotes = !inQuotes;
            }
            else if (c == '#' && !inQuotes)
            {
                return value[..i].TrimEnd();
            }
        }
        return value.TrimEnd();
    }

    private static string ParseString(string value)
    {
        value = value.Trim();
        if (value.Length >= 2 && value[0] == '"' && value[^1] == '"')
        {
            var inner = value[1..^1];
            var sb = new System.Text.StringBuilder(inner.Length);
            for (int i = 0; i < inner.Length; i++)
            {
                if (inner[i] == '\\' && i + 1 < inner.Length)
                {
                    i++;
                    sb.Append(inner[i] switch
                    {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        _ => inner[i]
                    });
                }
                else
                {
                    sb.Append(inner[i]);
                }
            }
            return sb.ToString();
        }
        return value;
    }

    private static string GenerateToml(ProfileStore store)
    {
        var sb = new System.Text.StringBuilder();

        if (store.Active != null)
            sb.AppendLine($"active = \"{EscapeToml(store.Active)}\"");

        foreach (var profile in store.List())
        {
            sb.AppendLine();
            sb.AppendLine($"[profiles.{profile.Name}.backend]");
            sb.AppendLine($"llama_cpp_path = \"{EscapeToml(profile.Backend.LlamaCppPath)}\"");
            sb.AppendLine($"models_dir = \"{EscapeToml(profile.Backend.ModelsDir)}\"");
            sb.AppendLine($"default_model = \"{EscapeToml(profile.Backend.DefaultModel)}\"");

            sb.AppendLine();
            sb.AppendLine($"[profiles.{profile.Name}.server]");
            sb.AppendLine($"url = \"{EscapeToml(profile.Server.Url)}\"");
            sb.AppendLine($"port = {profile.Server.Port}");

            sb.AppendLine();
            sb.AppendLine($"[profiles.{profile.Name}.inference]");
            sb.AppendLine($"ctx_size = {profile.Inference.CtxSize}");
            sb.AppendLine($"n_gpu_layers = {profile.Inference.NGpuLayers}");
            sb.AppendLine($"n_threads = {profile.Inference.NThreads}");
        }

        return sb.ToString();
    }

    private static string EscapeToml(string value)
    {
        return value
            .Replace("\\", "\\\\")
            .Replace("\"", "\\\"")
            .Replace("\r", "\\r")
            .Replace("\n", "\\n")
            .Replace("\t", "\\t");
    }
}
