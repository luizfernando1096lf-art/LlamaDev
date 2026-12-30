using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public partial class ServerView : UserControl
{
    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush GreenBrush = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush MutedBrush = CreateFrozen(0x9B, 0xA3, 0xB0);

    private readonly DispatcherTimer _uptimeTimer;
    private readonly ConfigService _config = App.ConfigService;
    private readonly ServerProcessService _server = ServerProcessService.Instance;
    private bool _externalServerOnline;

    public ServerView()
    {
        InitializeComponent();
        _uptimeTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
        _uptimeTimer.Tick += OnUptimeTick;
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        _server.StatusChanged += OnServerStatusChanged;
        Strings.LanguageChanged += RefreshLocalization;
        LoadConfig();
        UpdateStatus();
        LoadLogs();
        RefreshLocalization();
        _ = CheckExternalServerAsync();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _uptimeTimer.Stop();
        _server.StatusChanged -= OnServerStatusChanged;
        Strings.LanguageChanged -= RefreshLocalization;
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Server_Title;
        TxtSubtitle.Text = Strings.Server_Subtitle;
        TxtStatusLabel.Text = Strings.Server_Status;
        TxtModelLabel.Text = Strings.Server_Model;
        TxtPortLabel.Text = Strings.Server_Port;
        TxtContextLabel.Text = Strings.Server_Context;
        TxtThreadsLabel.Text = Strings.Server_Threads;
        TxtGpuLayersLabel.Text = Strings.Server_GpuLayers;
        TxtUptimeLabel.Text = Strings.Server_Uptime;
        TxtTokensPerSecLabel.Text = Strings.Server_TokensPerSec;
        TxtStartLabel.Text = Strings.Server_Start;
        TxtStopLabel.Text = Strings.Server_Stop;
        TxtRestartLabel.Text = Strings.Server_Restart;
        TxtLogsLabel.Text = Strings.Server_Logs;
        TxtOutputLabel.Text = Strings.Server_Output;
    }

    private void LoadConfig()
    {
        var config = _config.Load();
        TxtModel.Text = string.IsNullOrEmpty(config.DefaultModel) ? Strings.Dashboard_NotConfigured : config.DefaultModel;
        TxtPort.Text = config.ServerPort.ToString();
        TxtContext.Text = Strings.Server_ContextTokens;
        TxtThreads.Text = Strings.Server_Auto;
        TxtGpuLayers.Text = Strings.Server_Auto;
    }

    private void LoadLogs()
    {
        TxtLogOutput.Text = _server.Logs;
        LogScroller.ScrollToEnd();
    }

    private void UpdateStatus()
    {
        var online = _server.IsRunning || _externalServerOnline;

        if (online)
        {
            StatusIndicator.Background = GreenBrush;
            StatusIcon.Text = "\uE73E";
            TxtStatus.Text = Strings.Server_Online;
            TxtStatus.Foreground = GreenBrush;
            TxtStatusDetail.Text = _server.IsRunning
                ? string.Format(Strings.Server_RunningOnPort, TxtPort.Text)
                : Strings.Server_ExternalRunning;

            BtnStart.IsEnabled = false;
            BtnStop.IsEnabled = _server.IsRunning;
            BtnRestart.IsEnabled = _server.IsRunning;

            if (_server.IsRunning)
                _uptimeTimer.Start();
            else
                _uptimeTimer.Stop();
        }
        else
        {
            StatusIndicator.Background = MutedBrush;
            StatusIcon.Text = "\uE711";
            TxtStatus.Text = Strings.Server_Offline;
            TxtStatus.Foreground = MutedBrush;
            TxtStatusDetail.Text = Strings.Server_NotRunning;
            TxtUptime.Text = "\u2014";
            TxtTokensPerSec.Text = "\u2014";

            BtnStart.IsEnabled = true;
            BtnStop.IsEnabled = false;
            BtnRestart.IsEnabled = false;

            _uptimeTimer.Stop();
        }
    }

    private async Task CheckExternalServerAsync()
    {
        var config = _config.Current ?? _config.Load();
        var online = await _server.ProbeAsync(config);

        _ = Dispatcher.BeginInvoke(new Action(() =>
        {
            if (_externalServerOnline == online) return;
            _externalServerOnline = online;
            UpdateStatus();
            App.LogService.Log(LogCategory.UI, online
                ? $"Server already running on {config.ServerHost}:{config.ServerPort}"
                : "No external server detected");
        }));
    }

    private void OnServerStatusChanged()
    {
        Dispatcher.BeginInvoke(new Action(() =>
        {
            UpdateStatus();
            LoadLogs();
        }));
    }

    private void OnStart(object sender, RoutedEventArgs e)
    {
        if (_externalServerOnline)
        {
            MessageBox.Show(
                Strings.Server_AlreadyRunning,
                Strings.Server_ErrorTitle,
                MessageBoxButton.OK,
                MessageBoxImage.Information);
            return;
        }

        var config = _config.Current ?? _config.Load();
        var backendPath = config.BackendPath;

        if (string.IsNullOrEmpty(backendPath) || !System.IO.File.Exists(backendPath))
        {
            MessageBox.Show(
                Strings.Server_ConfigureBackend,
                Strings.Server_ErrorTitle,
                MessageBoxButton.OK,
                MessageBoxImage.Warning);
            return;
        }

        try
        {
            _server.Start(config);
            UpdateStatus();
            App.LogService.Log(LogCategory.UI, $"Server started (PID: {_server.ProcessId})");
        }
        catch (Exception ex)
        {
            MessageBox.Show(
                string.Format(Strings.Server_FailedToStart, ex.Message),
                Strings.Server_ErrorTitle,
                MessageBoxButton.OK,
                MessageBoxImage.Error);
        }
    }

    private void OnStop(object sender, RoutedEventArgs e)
    {
        _server.Stop();
        UpdateStatus();
        App.LogService.Log(LogCategory.UI, "Server stopped");
    }

    private void OnRestart(object sender, RoutedEventArgs e)
    {
        if (_externalServerOnline)
        {
            MessageBox.Show(
                Strings.Server_AlreadyRunning,
                Strings.Server_ErrorTitle,
                MessageBoxButton.OK,
                MessageBoxImage.Information);
            return;
        }

        var config = _config.Current ?? _config.Load();
        _server.Restart(config);
        UpdateStatus();
    }

    private void OnOpenLogs(object sender, RoutedEventArgs e)
    {
        if (Window.GetWindow(this) is MainWindow mainWindow)
            mainWindow.NavigateTo("Logs");
    }

    private void OnUptimeTick(object? sender, EventArgs e)
    {
        if (_server.IsRunning)
        {
            var elapsed = _server.GetUptime();
            TxtUptime.Text = elapsed.TotalHours >= 1
                ? $"{(int)elapsed.TotalHours}h {elapsed.Minutes}m {elapsed.Seconds}s"
                : elapsed.TotalMinutes >= 1
                    ? $"{(int)elapsed.TotalMinutes}m {elapsed.Seconds}s"
                    : $"{elapsed.Seconds}s";
        }
    }
}
