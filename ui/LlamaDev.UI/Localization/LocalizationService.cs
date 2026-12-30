using System;
using System.IO;
using System.Text.Json;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Localization;

public class LocalizationService
{
    private static readonly string ConfigDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev");
    private static readonly string LangFile = Path.Combine(ConfigDir, "language.json");

    public string CurrentLanguage { get; private set; } = "";

    public event Action? LanguageChanged;

    public void Initialize()
    {
        var saved = LoadSavedLanguage();
        if (!string.IsNullOrEmpty(saved))
        {
            SetLanguage(saved);
        }
        else
        {
            var systemLang = DetectSystemLanguage();
            SetLanguage(systemLang);
        }
    }

    public void SetLanguage(string lang)
    {
        if (CurrentLanguage == lang && Strings.Culture?.Name == lang) return;

        CurrentLanguage = lang;
        var strings = lang switch
        {
            "pt-BR" => StringsPtBr.Get(),
            "en" => StringsEn.Get(),
            _ => StringsEn.Get()
        };
        Strings.LoadStrings(strings);
        Strings.SetLanguage(lang);
        SaveLanguage(lang);
        LanguageChanged?.Invoke();
    }

    private string DetectSystemLanguage()
    {
        var culture = System.Globalization.CultureInfo.CurrentUICulture;
        return culture.TwoLetterISOLanguageName switch
        {
            "pt" => "pt-BR",
            "en" => "en",
            _ => "en"
        };
    }

    private string? LoadSavedLanguage()
    {
        try
        {
            if (File.Exists(LangFile))
            {
                var json = File.ReadAllText(LangFile);
                var data = JsonSerializer.Deserialize<LangData>(json);
                return data?.Language;
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load saved language: {ex.Message}");
        }
        return null;
    }

    private void SaveLanguage(string lang)
    {
        try
        {
            Directory.CreateDirectory(ConfigDir);
            var json = JsonSerializer.Serialize(new LangData { Language = lang },
                new JsonSerializerOptions { WriteIndented = true });
            var tmp = LangFile + ".tmp." + Guid.NewGuid().ToString("N");
            try
            {
                File.WriteAllText(tmp, json);
                File.Move(tmp, LangFile, overwrite: true);
            }
            finally
            {
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save language: {ex.Message}");
        }
    }

    private class LangData
    {
        public string Language { get; set; } = "";
    }
}
