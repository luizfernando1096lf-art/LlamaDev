using System;
using System.IO;
using System.Text.Json;
using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Services;

public class AppPersistenceService
{
    private static readonly string AppDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev");
    private static readonly string StateFile = Path.Combine(AppDir, "appstate.json");

    private static readonly JsonSerializerOptions JsonOpts = new()
    {
        WriteIndented = true,
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase
    };

    public AppState Load()
    {
        try
        {
            if (File.Exists(StateFile))
            {
                var info = new FileInfo(StateFile);
                if (info.Length > 1 * 1024 * 1024)
                    return new AppState();
                var json = File.ReadAllText(StateFile);
                var state = JsonSerializer.Deserialize<AppState>(json, JsonOpts) ?? new AppState();
                // Clamp window geometry to sane bounds
                if (!double.IsFinite(state.WindowLeft) || state.WindowLeft < -10000 || state.WindowLeft > 10000) state.WindowLeft = 100;
                if (!double.IsFinite(state.WindowTop) || state.WindowTop < -10000 || state.WindowTop > 10000) state.WindowTop = 100;
                if (!double.IsFinite(state.WindowWidth) || state.WindowWidth < 100 || state.WindowWidth > 4096) state.WindowWidth = 1020;
                if (!double.IsFinite(state.WindowHeight) || state.WindowHeight < 100 || state.WindowHeight > 4096) state.WindowHeight = 720;
                if (state.RecentFiles != null && state.RecentFiles.Count > 20)
                    state.RecentFiles = state.RecentFiles.Take(20).ToList();
                return state;
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load app state: {ex.Message}");
        }
        return new AppState();
    }

    public void Save(AppState state)
    {
        try
        {
            Directory.CreateDirectory(AppDir);
            state.SavedAt = DateTime.UtcNow;
            if (state.RecentFiles != null && state.RecentFiles.Count > 20)
                state.RecentFiles = state.RecentFiles.Take(20).ToList();
            var json = JsonSerializer.Serialize(state, JsonOpts);
            var tmp = StateFile + ".tmp." + Guid.NewGuid().ToString("N");
            try
            {
                File.WriteAllText(tmp, json);
                File.Move(tmp, StateFile, overwrite: true);
            }
            finally
            {
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save app state: {ex.Message}");
        }
    }
}
