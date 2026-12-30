using System;
using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using LlamaDev.UI.Core.Helpers;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public partial class DashboardView : UserControl
{
    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush GreenBrush = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush MutedBrush = CreateFrozen(0x9B, 0xA3, 0xB0);
    private readonly ConfigService _config = App.ConfigService;
    private HardwareProfile? _hardware;
    private bool _serverOnline;

    public DashboardView()
    {
        InitializeComponent();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += RefreshLocalization;
        RefreshLocalization();
        LoadDashboard();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged -= RefreshLocalization;
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Dashboard_Title;
        TxtSubtitle.Text = Strings.Dashboard_Subtitle;
        TxtHealthLabel.Text = Strings.Dashboard_HealthScore;
        TxtHardwareTitle.Text = Strings.Dashboard_Hardware;
        TxtCpuLabel.Text = Strings.Dashboard_CpuLabel;
        TxtRamLabel.Text = Strings.Dashboard_RamLabel;
        TxtGpuLabel.Text = Strings.Dashboard_GpuLabel;
        TxtCudaLabel.Text = Strings.Dashboard_CudaLabel;
        TxtModelTitle.Text = Strings.Dashboard_CurrentModel;
        TxtWorkspaceTitle.Text = Strings.Dashboard_Workspace;
        TxtServerTitle.Text = Strings.Nav_Server;
        TxtAdvisorTitle.Text = Strings.Dashboard_AdvisorTitle;
        TxtChecklistTitle.Text = Strings.Dashboard_Checklist;
        TxtQuickActionsTitle.Text = Strings.Dashboard_QuickActions;
        TxtActionOpenProject.Text = Strings.Dashboard_OpenProject;
        TxtActionOpenProjectSub.Text = Strings.Dashboard_BrowseWorkspace;
        TxtActionConfigureModel.Text = Strings.Dashboard_ConfigureModelAction;
        TxtActionConfigureModelSub.Text = Strings.Dashboard_SelectManageModels;
        TxtActionStartServer.Text = Strings.Dashboard_StartServer;
        TxtActionStartServerSub.Text = Strings.Dashboard_LaunchServer;
        TxtActionOpenChat.Text = Strings.Dashboard_OpenChat;
        TxtActionOpenChatSub.Text = Strings.Dashboard_StartConversation;
        TxtActionDiagnostic.Text = Strings.Dashboard_Diagnostic;
        TxtActionDiagnosticSub.Text = Strings.Dashboard_SystemHealthCheck;
        TxtModelSizeLabel.Text = Strings.Models_ColumnSize;
        TxtModelBackendLabel.Text = Strings.Dashboard_CudaLabel;
    }

    private async void LoadDashboard()
    {
        var config = _config.Load();

        // Hardware (off the UI thread: wmic probes can take seconds)
        await LoadHardware();

        // Model
        LoadModel(config);

        // Workspace
        LoadWorkspace(config);

        // Server
        await LoadServerStatus(config);

        // Advisor
        LoadAdvisor();

        // Checklist
        LoadChecklist(config);

        // Health Score
        CalculateHealthScore(config);
    }

    private async Task LoadHardware()
    {
        try
        {
            _hardware = await Task.Run(() => HardwareProfiler.Collect());
            TxtCpuValue.Text = _hardware.CpuName != "Unknown"
                ? $"{_hardware.CpuName} ({_hardware.CpuCores}c/{_hardware.CpuThreads}t)"
                : Strings.Dashboard_NotConfiguredYet;
            TxtRamValue.Text = _hardware.RamTotal != "Unknown" ? _hardware.RamTotal : Strings.Dashboard_NotConfiguredYet;
            TxtGpuValue.Text = _hardware.GpuName != "Unknown" ? _hardware.GpuName : "No GPU detected";
            TxtCudaValue.Text = _hardware.CudaAvailable != "Not detected" ? _hardware.CudaAvailable : "Not available";
        }
        catch
        {
            TxtCpuValue.Text = "Detection failed";
            TxtRamValue.Text = "Detection failed";
            TxtGpuValue.Text = "Detection failed";
            TxtCudaValue.Text = "Detection failed";
        }
    }

    private void LoadModel(AppConfig config)
    {
        if (!string.IsNullOrEmpty(config.DefaultModel))
        {
            var fileName = Path.GetFileName(config.DefaultModel);
            TxtModelName.Text = fileName;
            TxtModelStatus.Text = Strings.Dashboard_ReadyForInference;
            TxtModelStatus.Foreground = (Brush)FindResource("SuccessBrush");

            try
            {
                if (File.Exists(config.DefaultModel))
                {
                    var info = new FileInfo(config.DefaultModel);
                    TxtModelSizeValue.Text = AppHelpers.FormatFileSize(info.Length);
                }
                else
                {
                    TxtModelSizeValue.Text = "—";
                }
            }
            catch
            {
                TxtModelSizeValue.Text = "—";
            }

            TxtModelBackendValue.Text = !string.IsNullOrEmpty(config.BackendPath)
                ? Path.GetFileName(config.BackendPath)
                : "llama.cpp";
        }
        else
        {
            TxtModelName.Text = Strings.Dashboard_NoModel;
            TxtModelStatus.Text = Strings.Dashboard_SetupModels;
            TxtModelStatus.Foreground = (Brush)FindResource("MutedForeground");
            TxtModelSizeValue.Text = "—";
            TxtModelBackendValue.Text = "—";
        }
    }

    private void LoadWorkspace(AppConfig config)
    {
        if (!string.IsNullOrEmpty(config.ModelsFolder) && Directory.Exists(config.ModelsFolder))
        {
            TxtWorkspacePath.Text = config.ModelsFolder;
            try
            {
                var ggufCount = Directory.GetFiles(config.ModelsFolder, "*.gguf", SearchOption.AllDirectories).Length;
                TxtWorkspaceInfo.Text = $"{ggufCount} {Strings.Dashboard_Files}";
            }
            catch
            {
                TxtWorkspaceInfo.Text = Strings.Dashboard_ToolsReady;
            }
        }
        else
        {
            TxtWorkspacePath.Text = Strings.Dashboard_NotConfiguredYet;
            TxtWorkspaceInfo.Text = Strings.Dashboard_SetupModels;
        }
    }

    private static readonly HttpClient _http = new() { Timeout = TimeSpan.FromSeconds(2) };

    private static bool IsLocalHost(string host)
    {
        return host.Equals("127.0.0.1", StringComparison.OrdinalIgnoreCase)
            || host.Equals("localhost", StringComparison.OrdinalIgnoreCase)
            || host.Equals("::1", StringComparison.OrdinalIgnoreCase);
    }

    private async Task LoadServerStatus(AppConfig config)
    {
        TxtServerEndpoint.Text = string.Format(Strings.Dashboard_ServerEndpoint, config.ServerHost, config.ServerPort);

        try
        {
            var host = string.IsNullOrWhiteSpace(config.ServerHost) ? "127.0.0.1" : config.ServerHost.Trim();
            if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$")
                || !IsLocalHost(host)
                || config.ServerPort < 1 || config.ServerPort > 65535)
            {
                SetServerOffline();
                return;
            }

            using var response = await _http.GetAsync($"http://{host}:{config.ServerPort}/v1/models");
            _serverOnline = response.IsSuccessStatusCode;

            if (_serverOnline)
            {
                ServerIndicator.Background = GreenBrush;
                TxtServerStatus.Text = Strings.Dashboard_ServerOk;
                TxtServerStatus.Foreground = GreenBrush;
                TxtServerInfo.Text = Strings.Dashboard_ToolsReady;
            }
            else
            {
                SetServerOffline();
            }
        }
        catch
        {
            SetServerOffline();
        }
    }

    private void SetServerOffline()
    {
        _serverOnline = false;
        ServerIndicator.Background = MutedBrush;
        TxtServerStatus.Text = Strings.Dashboard_ServerMissing;
        TxtServerStatus.Foreground = MutedBrush;
        TxtServerInfo.Text = Strings.Dashboard_SetupServer;
    }

    private void LoadAdvisor()
    {
        try
        {
            if (_hardware == null)
            {
                AdvisorStack.Children.Clear();
                AdvisorStack.Children.Add(new TextBlock
                {
                    Text = Strings.Dashboard_NoRecommendations,
                    FontSize = 11,
                    Foreground = (Brush)FindResource("MutedForeground"),
                    TextWrapping = TextWrapping.Wrap
                });
                return;
            }

            var report = ConfigurationAdvisor.Analyze(_hardware);

            if (report.Recommendations.Count > 0)
            {
                AdvisorStack.Children.Clear();
                var count = Math.Min(3, report.Recommendations.Count);
                for (int i = 0; i < count; i++)
                {
                    var rec = report.Recommendations[i];
                    var sp = new StackPanel { Margin = new Thickness(0, 0, 0, 8) };

                    var header = new StackPanel { Orientation = Orientation.Horizontal };
                    header.Children.Add(new TextBlock
                    {
                        Text = rec.Parameter,
                        FontSize = 12,
                        FontWeight = FontWeights.SemiBold,
                        Foreground = (Brush)FindResource("PrimaryForeground"),
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    header.Children.Add(new TextBlock
                    {
                        Text = $" \u2192 {rec.SuggestedValue}",
                        FontSize = 12,
                        Foreground = (Brush)FindResource("AccentBrush"),
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    sp.Children.Add(header);

                    sp.Children.Add(new TextBlock
                    {
                        Text = rec.Reason,
                        FontSize = 10.5,
                        Foreground = (Brush)FindResource("MutedForeground"),
                        TextWrapping = TextWrapping.Wrap,
                        Margin = new Thickness(0, 2, 0, 0)
                    });

                    AdvisorStack.Children.Add(sp);
                }
            }
            else
            {
                AdvisorStack.Children.Clear();
                AdvisorStack.Children.Add(new TextBlock
                {
                    Text = Strings.Dashboard_NoRecommendations,
                    FontSize = 11,
                    Foreground = (Brush)FindResource("MutedForeground"),
                    TextWrapping = TextWrapping.Wrap
                });
            }
        }
        catch
        {
            AdvisorStack.Children.Clear();
            AdvisorStack.Children.Add(new TextBlock
            {
                Text = Strings.Dashboard_NoRecommendations,
                FontSize = 11,
                Foreground = (Brush)FindResource("MutedForeground"),
                TextWrapping = TextWrapping.Wrap
            });
        }
    }

    private void LoadChecklist(AppConfig config)
    {
        // Step 1: Backend
        var backendOk = !string.IsNullOrEmpty(config.BackendPath) && File.Exists(config.BackendPath);
        TxtCheck1Icon.Text = backendOk ? "\uE73E" : "\uEA39";
        TxtCheck1Icon.Foreground = backendOk
            ? (Brush)FindResource("SuccessBrush")
            : (Brush)FindResource("ErrorBrush");
        TxtCheck1Label.Text = Strings.Dashboard_BackendOk;
        TxtCheck1Detail.Text = backendOk
            ? Path.GetFileName(config.BackendPath)
            : Strings.Dashboard_BackendMissing;

        // Step 2: Models Folder
        var modelsOk = !string.IsNullOrEmpty(config.ModelsFolder) && Directory.Exists(config.ModelsFolder);
        TxtCheck2Icon.Text = modelsOk ? "\uE73E" : "\uEA39";
        TxtCheck2Icon.Foreground = modelsOk
            ? (Brush)FindResource("SuccessBrush")
            : (Brush)FindResource("ErrorBrush");
        TxtCheck2Label.Text = Strings.Dashboard_ModelsFolderOk;
        TxtCheck2Detail.Text = modelsOk
            ? config.ModelsFolder
            : Strings.Dashboard_ModelsFolderMissing;

        // Step 3: Model Selected
        var modelOk = !string.IsNullOrEmpty(config.DefaultModel);
        TxtCheck3Icon.Text = modelOk ? "\uE73E" : "\uEA39";
        TxtCheck3Icon.Foreground = modelOk
            ? (Brush)FindResource("SuccessBrush")
            : (Brush)FindResource("ErrorBrush");
        TxtCheck3Label.Text = Strings.Dashboard_ModelOk;
        TxtCheck3Detail.Text = modelOk
            ? Path.GetFileName(config.DefaultModel)
            : Strings.Dashboard_ModelMissing;

        // Step 4: Server
        TxtCheck4Icon.Text = _serverOnline ? "\uE73E" : "\uEA39";
        TxtCheck4Icon.Foreground = _serverOnline
            ? (Brush)FindResource("SuccessBrush")
            : (Brush)FindResource("ErrorBrush");
        TxtCheck4Label.Text = Strings.Dashboard_ServerOk;
        TxtCheck4Detail.Text = _serverOnline
            ? $"{config.ServerHost}:{config.ServerPort}"
            : Strings.Dashboard_ServerMissing;
    }

    private void CalculateHealthScore(AppConfig config)
    {
        int score = 0;

        // Backend configured: +25
        if (!string.IsNullOrEmpty(config.BackendPath) && File.Exists(config.BackendPath))
            score += 25;

        // Models folder: +15
        if (!string.IsNullOrEmpty(config.ModelsFolder) && Directory.Exists(config.ModelsFolder))
            score += 15;

        // Model selected: +25
        if (!string.IsNullOrEmpty(config.DefaultModel))
            score += 25;

        // Server reachable: +20
        if (_serverOnline)
            score += 20;

        // Hardware adequate (RAM > 8GB): +15
        if (_hardware != null && TryParseRamGb(_hardware.RamTotal) >= 8)
            score += 15;
        else if (_hardware != null && TryParseRamGb(_hardware.RamTotal) >= 4)
            score += 8;

        // Update UI
        TxtScoreValue.Text = score.ToString();
        var progressWidth = score * 3.6; // Max 360px for 100
        ScoreProgress.Width = Math.Max(0, progressWidth);

        if (score >= 80)
        {
            ScoreBorder.Background = (Brush)FindResource("SuccessLight");
            TxtScoreValue.Foreground = (Brush)FindResource("SuccessBrush");
            ScoreProgress.Background = (Brush)FindResource("SuccessBrush");
            TxtHealthStatus.Text = Strings.Dashboard_HealthGood;
            TxtHealthStatus.Foreground = (Brush)FindResource("SuccessBrush");
        }
        else if (score >= 50)
        {
            ScoreBorder.Background = (Brush)FindResource("WarningLight");
            TxtScoreValue.Foreground = (Brush)FindResource("WarningBrush");
            ScoreProgress.Background = (Brush)FindResource("WarningBrush");
            TxtHealthStatus.Text = Strings.Dashboard_HealthFair;
            TxtHealthStatus.Foreground = (Brush)FindResource("WarningBrush");
        }
        else if (score >= 25)
        {
            ScoreBorder.Background = (Brush)FindResource("ErrorLight");
            TxtScoreValue.Foreground = (Brush)FindResource("ErrorBrush");
            ScoreProgress.Background = (Brush)FindResource("ErrorBrush");
            TxtHealthStatus.Text = Strings.Dashboard_HealthPoor;
            TxtHealthStatus.Foreground = (Brush)FindResource("ErrorBrush");
        }
        else
        {
            ScoreBorder.Background = (Brush)FindResource("ErrorLight");
            TxtScoreValue.Foreground = (Brush)FindResource("ErrorBrush");
            ScoreProgress.Background = (Brush)FindResource("ErrorBrush");
            TxtHealthStatus.Text = Strings.Dashboard_HealthCritical;
            TxtHealthStatus.Foreground = (Brush)FindResource("ErrorBrush");
        }
    }

    private static double TryParseRamGb(string ram)
    {
        if (string.IsNullOrEmpty(ram)) return 0;
        var lower = ram.ToLowerInvariant();
        if (lower.Contains("gb"))
        {
            var numStr = lower.Replace("gb", "").Trim();
            if (double.TryParse(numStr, System.Globalization.NumberStyles.Any,
                System.Globalization.CultureInfo.InvariantCulture, out var gb))
                return gb;
        }
        else if (lower.Contains("mb"))
        {
            var numStr = lower.Replace("mb", "").Trim();
            if (double.TryParse(numStr, System.Globalization.NumberStyles.Any,
                System.Globalization.CultureInfo.InvariantCulture, out var mb))
                return mb / 1024.0;
        }
        return 0;
    }

    private void NavigateTo(string page)
    {
        if (Window.GetWindow(this) is MainWindow mainWindow)
            mainWindow.NavigateTo(page);
    }

    private void OnOpenProject(object sender, RoutedEventArgs e) => NavigateTo("Workspace");
    private void OnConfigureModel(object sender, RoutedEventArgs e) => NavigateTo("Models");
    private void OnStartServer(object sender, RoutedEventArgs e) => NavigateTo("Server");
    private void OnOpenChat(object sender, RoutedEventArgs e) => NavigateTo("Chat");
    private void OnDiagnostic(object sender, RoutedEventArgs e) => NavigateTo("Diagnostics");
}
