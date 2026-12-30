using System;
using System.IO;
using System.Text.Json;

namespace LlamaDev.UI.Core.Services;

public enum ThemeMode
{
    Light,
    Dark,
    System
}

public interface IThemeManager
{
    ThemeMode CurrentMode { get; }
    void Apply(ThemeMode mode);
    ThemeMode LoadSaved();
    event EventHandler<ThemeMode>? ThemeChanged;
}

public class ThemeManager : IThemeManager
{
    private static readonly string ThemeDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev");
    private static readonly string ThemeFile = Path.Combine(ThemeDir, "theme.json");

    private readonly Action<ThemeMode> _applyAction;

    public ThemeMode CurrentMode { get; private set; } = ThemeMode.Dark;

    public event EventHandler<ThemeMode>? ThemeChanged;

    public ThemeManager(Action<ThemeMode> applyAction)
    {
        ArgumentNullException.ThrowIfNull(applyAction);
        _applyAction = applyAction;
    }

    public ThemeMode LoadSaved()
    {
        try
        {
            if (File.Exists(ThemeFile))
            {
                var info = new FileInfo(ThemeFile);
                if (info.Length > 4 * 1024)
                    return ThemeMode.Dark;
                var json = File.ReadAllText(ThemeFile);
                var data = JsonSerializer.Deserialize<ThemeData>(json);
                if (data != null && Enum.TryParse<ThemeMode>(data.Mode, true, out var mode))
                {
                    CurrentMode = mode;
                    return mode;
                }
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load saved theme: {ex.Message}");
        }
        return ThemeMode.Dark;
    }

    public void Apply(ThemeMode mode)
    {
        CurrentMode = mode;
        _applyAction(mode);
        Save(mode);
        ThemeChanged?.Invoke(this, mode);
    }

    private void Save(ThemeMode mode)
    {
        try
        {
            Directory.CreateDirectory(ThemeDir);
            var json = JsonSerializer.Serialize(new ThemeData { Mode = mode.ToString() });
            var tmp = ThemeFile + ".tmp." + Guid.NewGuid().ToString("N");
            try
            {
                File.WriteAllText(tmp, json);
                File.Move(tmp, ThemeFile, overwrite: true);
            }
            finally
            {
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save theme: {ex.Message}");
        }
    }

    private class ThemeData
    {
        public string Mode { get; set; } = "Dark";
    }
}
