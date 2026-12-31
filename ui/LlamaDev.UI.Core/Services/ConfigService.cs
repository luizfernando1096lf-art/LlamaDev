using System;
using System.IO;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace LlamaDev.UI.Core.Services;

public class AppConfig
{
    public bool IsConfigured { get; set; }
    public string BackendPath { get; set; } = "";
    public string ModelsFolder { get; set; } = "";
    public string DefaultModel { get; set; } = "";
    public string ServerHost { get; set; } = "127.0.0.1";
    public int ServerPort { get; set; } = 8080;
    public int Timeout { get; set; } = 30;
    public string Theme { get; set; } = "Dark";
    public string WorkspacePath { get; set; } = "";

    [JsonExtensionData]
    public Dictionary<string, JsonElement>? LlamaCppParams { get; set; }

    public T? GetParam<T>(string key, T? defaultValue = default)
    {
        if (LlamaCppParams != null && LlamaCppParams.TryGetValue(key, out var element))
        {
            try
            {
                return element.Deserialize<T>();
            }
            catch (Exception ex)
            {
                LogService.Default.Log(LogCategory.Error, $"Failed to deserialize config parameter '{key}': {ex.Message}");
            }
        }
        return defaultValue;
    }

    public void SetParam<T>(string key, T value)
    {
        LlamaCppParams ??= new();
        var json = JsonSerializer.Serialize(value);
        LlamaCppParams[key] = JsonSerializer.Deserialize<JsonElement>(json);
    }
}

public class ConfigService
{
    private static readonly string ConfigDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev");
    private static readonly string ConfigFile = Path.Combine(ConfigDir, "config.json");

    private readonly string _configDir;
    private readonly string _configFile;

    public ConfigService() : this(ConfigDir, ConfigFile) { }

    internal ConfigService(string configDir, string configFile)
    {
        _configDir = configDir;
        _configFile = configFile;
    }

    public AppConfig? Current { get; private set; }

    public bool Exists() => File.Exists(_configFile);

    public AppConfig Load()
    {
        try
        {
            if (File.Exists(_configFile))
            {
                var info = new FileInfo(_configFile);
                if (info.Length > 1 * 1024 * 1024)
                {
                    LogService.Default.Log(LogCategory.Error, "Config file too large, using defaults");
                    Current = new AppConfig();
                    return Current;
                }
                var json = File.ReadAllText(_configFile);
                Current = JsonSerializer.Deserialize<AppConfig>(json) ?? new AppConfig();

                if (Current.LlamaCppParams != null)
                {
                    if (Current.LlamaCppParams.TryGetValue("server_host", out var hostEl)
                        && hostEl.ValueKind == System.Text.Json.JsonValueKind.String)
                    {
                        var host = hostEl.GetString();
                        if (!string.IsNullOrWhiteSpace(host) && System.Text.RegularExpressions.Regex.IsMatch(host.Trim(), @"^[a-zA-Z0-9\-.]+$"))
                            Current.ServerHost = host.Trim();
                    }

                    if (Current.LlamaCppParams.TryGetValue("server_port", out var portEl)
                        && portEl.ValueKind == System.Text.Json.JsonValueKind.Number)
                    {
                        try
                        {
                            var p = portEl.GetInt32();
                            if (p >= 1 && p <= 65535)
                                Current.ServerPort = p;
                        }
                        catch { }
                    }
                }

                return Current;
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load config: {ex.Message}");
        }
        Current = new AppConfig();
        return Current;
    }

    public void Save(AppConfig config)
    {
        try
        {
            Directory.CreateDirectory(_configDir);
            config.IsConfigured = true;
            var json = JsonSerializer.Serialize(config, new JsonSerializerOptions { WriteIndented = true });
            var tmp = _configFile + ".tmp." + Guid.NewGuid().ToString("N");
            try
            {
                File.WriteAllText(tmp, json);
                File.Move(tmp, _configFile, overwrite: true);
            }
            finally
            {
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
            Current = config;
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save config: {ex.Message}");
        }
    }
}
