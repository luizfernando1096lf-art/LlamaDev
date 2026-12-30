using System;
using System.IO;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Threading;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;
using LlamaDev.UI.Views;

namespace LlamaDev.UI;

public partial class App : Application
{
    public static LogService LogService => LogService.Default;
    public static ConfigService ConfigService { get; } = new();
    public static LocalizationService Localization { get; } = new();
    public static SessionService SessionService { get; } = new();
    public static ThemeManager? ThemeMgr { get; private set; }

    private static readonly string ThemeDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev");
    private static readonly string ThemeFile = Path.Combine(ThemeDir, "theme.json");

    public App()
    {
        RenderOptions.ProcessRenderMode = RenderMode.SoftwareOnly;
        DispatcherUnhandledException += OnUnhandledException;
    }

    private void OnUnhandledException(object sender, DispatcherUnhandledExceptionEventArgs e)
    {
        var message = $"An error occurred:\n\n{e.Exception.Message}";
        if (!string.IsNullOrWhiteSpace(e.Exception.InnerException?.Message))
            message += $"\n\n{e.Exception.InnerException.Message}";
        MessageBox.Show(
            message,
            "LlamaDev Error",
            MessageBoxButton.OK,
            MessageBoxImage.Error);
        e.Handled = true;
    }

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        Localization.Initialize();
        ConfigService.Load();

        ThemeMgr = new ThemeManager(ApplyTheme);
        var savedTheme = ThemeMgr.LoadSaved();
        ThemeMgr.Apply(savedTheme);

        if (!ConfigService.Exists() || ConfigService.Current?.IsConfigured != true)
        {
            ShowWizard();
        }
        else
        {
            ShowMainWindow();
        }
    }

    private static void ApplyTheme(ThemeMode mode)
    {
        try
        {
            var app = (App)Current;
            var dictionaries = app.Resources.MergedDictionaries;

            var dictPath = mode switch
            {
                ThemeMode.Dark => "Themes/Dark.xaml",
                ThemeMode.Light => "Themes/Light.xaml",
                _ => DetectSystemTheme()
                    ? "Themes/Dark.xaml"
                    : "Themes/Light.xaml"
            };

            var dict = new ResourceDictionary
            {
                Source = new Uri($"/LlamaDev.UI;component/{dictPath}", UriKind.Relative)
            };
            // Replace index 0 instead of Clear() to keep App.xaml styles alive
            if (dictionaries.Count > 0)
                dictionaries[0] = dict;
            else
                dictionaries.Add(dict);
        }
        catch (Exception ex)
        {
            System.Diagnostics.Debug.WriteLine($"ApplyTheme failed: {ex.Message}");
        }
    }

    private static bool DetectSystemTheme()
    {
        try
        {
            using var key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(
                @"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            var value = key?.GetValue("AppsUseLightTheme");
            if (value is int intValue)
                return intValue == 0;
        }
        catch { }
        return false;
    }

    private void ShowWizard()
    {
        LogService.Log(LogCategory.UI, "First run detected - showing configuration wizard");

        var window = new Window
        {
            Title = "LlamaDev Setup",
            Height = 500,
            Width = 700,
            WindowStartupLocation = WindowStartupLocation.CenterScreen,
            ResizeMode = ResizeMode.NoResize
        };

        var wizard = new ConfigurationWizardView(ConfigService);
        wizard.Completed += (_, _) =>
        {
            LogService.Log(LogCategory.UI, "Configuration wizard completed");
            window.Close();
            ShowMainWindow();
        };

        window.Content = wizard;
        window.Show();
    }

    private void ShowMainWindow()
    {
        LogService.Log(LogCategory.UI, "Application started");
        var window = new MainWindow();
        window.Show();
    }
}
