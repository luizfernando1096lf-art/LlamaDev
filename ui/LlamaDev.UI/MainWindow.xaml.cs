using System;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;
using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;
using LlamaDev.UI.Views;

namespace LlamaDev.UI;

public partial class MainWindow : Window
{
    private string _currentPage = "Dashboard";
    private Button[] _navButtons = Array.Empty<Button>();
    private readonly DispatcherTimer _statusTimer;
    private int _messageCount;
    private readonly AppPersistenceService _persistence = new();
    private readonly NavigationService _navigation = new();
    private string _activeChatSessionId = "";
    private string _activeAgentSessionId = "";
    private string _activeWorkspaceSessionId = "";
    private string? _pendingChatSessionId;
    private string? _pendingAgentSessionId;
    private string? _pendingWorkspaceSessionId;
    private bool _serverStatus;
    private int _serverCheckPending;
    private static readonly System.Net.Http.HttpClient _probeClient = new() { Timeout = TimeSpan.FromSeconds(1) };

    public MainWindow()
    {
        InitializeComponent();
        _navButtons = new[] { NavDashboard, NavChat, NavAgent, NavWorkspace, NavModels, NavServer, NavSettings, NavLogs, NavDiagnostics, NavAdvisor };

        _navigation.Register("Dashboard", () => new DashboardView());
        _navigation.Register("Chat", () => new ChatView());
        _navigation.Register("Agent", () => new AgentView());
        _navigation.Register("Workspace", () => new WorkspaceView());
        _navigation.Register("Models", () => new ModelsView());
        _navigation.Register("Server", () => new ServerView());
        _navigation.Register("Settings", () => new SettingsView());
        _navigation.Register("Logs", () => new LogsView(App.LogService));
        _navigation.Register("Diagnostics", () => new DiagnosticsView());
        _navigation.Register("Advisor", () => new ConfigurationAdvisorView());

        _statusTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(3) };
        _statusTimer.Tick += OnStatusTick;
        _statusTimer.Start();

        App.Localization.LanguageChanged += OnLanguageChanged;
        Closing += OnClosing;
        Loaded += OnLoaded;
        NavigateTo("Dashboard");
    }

    public void SetChatSessionId(string id) => _activeChatSessionId = id;
    public void SetAgentSessionId(string id) => _activeAgentSessionId = id;
    public void SetWorkspaceSessionId(string id) => _activeWorkspaceSessionId = id;
    public string? GetPendingChatSessionId()
    {
        if (_currentPage == "Chat" && !string.IsNullOrEmpty(_pendingChatSessionId))
        {
            var id = _pendingChatSessionId;
            _pendingChatSessionId = null;
            return id;
        }
        return null;
    }
    public string? GetPendingAgentSessionId()
    {
        if (_currentPage == "Agent" && !string.IsNullOrEmpty(_pendingAgentSessionId))
        {
            var id = _pendingAgentSessionId;
            _pendingAgentSessionId = null;
            return id;
        }
        return null;
    }
    public string? GetPendingWorkspaceSessionId()
    {
        if (_currentPage == "Workspace" && !string.IsNullOrEmpty(_pendingWorkspaceSessionId))
        {
            var id = _pendingWorkspaceSessionId;
            _pendingWorkspaceSessionId = null;
            return id;
        }
        return null;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        UpdateStatusBar();
        RefreshLocalization();

        var saved = _persistence.Load();
        if (saved != null && !string.IsNullOrEmpty(saved.CurrentPage) && saved.CurrentPage != "Dashboard")
        {
            if (double.IsFinite(saved.WindowLeft) && double.IsFinite(saved.WindowTop)
                && double.IsFinite(saved.WindowWidth) && double.IsFinite(saved.WindowHeight)
                && saved.WindowWidth >= 400 && saved.WindowWidth <= 4096
                && saved.WindowHeight >= 300 && saved.WindowHeight <= 4096)
            {
                Left = saved.WindowLeft;
                Top = saved.WindowTop;
                Width = saved.WindowWidth;
                Height = saved.WindowHeight;
            }
            if (saved.WindowMaximized)
                WindowState = WindowState.Maximized;

            if (saved.CurrentPage == "Chat" && !string.IsNullOrEmpty(saved.LastChatSessionId))
            {
                _activeChatSessionId = saved.LastChatSessionId;
                _pendingChatSessionId = saved.LastChatSessionId;
            }
            else if (saved.CurrentPage == "Agent" && !string.IsNullOrEmpty(saved.LastAgentSessionId))
            {
                _activeAgentSessionId = saved.LastAgentSessionId;
                _pendingAgentSessionId = saved.LastAgentSessionId;
            }
            else if (saved.CurrentPage == "Workspace" && !string.IsNullOrEmpty(saved.LastWorkspaceSessionId))
            {
                _activeWorkspaceSessionId = saved.LastWorkspaceSessionId;
                _pendingWorkspaceSessionId = saved.LastWorkspaceSessionId;
            }

            NavigateTo(saved.CurrentPage);
        }
    }

    private void OnClosing(object? sender, System.ComponentModel.CancelEventArgs e)
    {
        try { _statusTimer.Stop(); } catch { }
        if (ContentArea.Content is AgentView agentView && agentView.IsRunning)
        {
            var result = MessageBox.Show(
                "Agent is currently running.\n\nYes = Save state and close\nNo = Cancel execution and close\nCancel = Continue running",
                "Agent Running",
                MessageBoxButton.YesNoCancel,
                MessageBoxImage.Warning);

            switch (result)
            {
                case MessageBoxResult.Yes:
                    agentView.CancelExecution();
                    agentView.SaveSession();
                    break;
                case MessageBoxResult.No:
                    agentView.CancelExecution();
                    agentView.SaveSession();
                    break;
                case MessageBoxResult.Cancel:
                    e.Cancel = true;
                    return;
            }
        }

        SaveState();
    }

    public void SaveState()
    {
        var state = new AppState
        {
            CurrentPage = _currentPage,
            WindowLeft = Left,
            WindowTop = Top,
            WindowWidth = Width,
            WindowHeight = Height,
            WindowMaximized = WindowState == WindowState.Maximized,
            LastChatSessionId = _activeChatSessionId,
            LastAgentSessionId = _activeAgentSessionId,
            LastWorkspaceSessionId = _activeWorkspaceSessionId
        };

        _persistence.Save(state);
        App.LogService.Log(LogCategory.UI, $"App state saved: page={state.CurrentPage}, chat={state.LastChatSessionId}, agent={state.LastAgentSessionId}, workspace={state.LastWorkspaceSessionId}");
    }

    private void OnLanguageChanged()
    {
        Dispatcher.BeginInvoke(new Action(RefreshLocalization));
    }

    private void RefreshLocalization()
    {
        var L = App.Localization;

        // Menu
        MenuFile.Header = Strings.Menu_File;
        MenuNewProject.Header = Strings.Menu_NewProject;
        MenuNewProject.ToolTip = new ToolTip { Content = Strings.Menu_NewProjectTip };
        MenuOpenProject.Header = Strings.Menu_OpenProject;
        MenuOpenProject.ToolTip = new ToolTip { Content = Strings.Menu_OpenProjectTip };
        MenuExit.Header = Strings.Menu_Exit;
        MenuView.Header = Strings.Menu_View;
        MenuDashboard.Header = $"  {Strings.Nav_Dashboard}";
        MenuChat.Header = $"  {Strings.Nav_Chat}";
        MenuAgent.Header = "  Agent";
        MenuWorkspace.Header = $"  {Strings.Nav_Workspace}";
        MenuModels.Header = $"  {Strings.Nav_Models}";
        MenuServer.Header = $"  {Strings.Nav_Server}";
        MenuSettings.Header = $"  {Strings.Nav_Settings}";
        MenuLogs.Header = $"  {Strings.Nav_Logs}";
        MenuDiagnostics.Header = $"  {Strings.Nav_Diagnostics}";
        MenuAdvisor.Header = "  Advisor";
        MenuHelp.Header = Strings.Menu_Help;
        MenuAbout.Header = Strings.Menu_About;

        // Sidebar
        TxtDevAgent.Text = Strings.Nav_Dashboard == "Painel" ? "Agente de Desenvolvimento" : "Development Agent";
        TxtOverview.Text = Strings.Nav_Overview;
        TxtSystem.Text = Strings.Nav_System;
        NavLblDashboard.Text = $"  {Strings.Nav_Dashboard}";
        NavLblChat.Text = $"  {Strings.Nav_Chat}";
        NavLblAgent.Text = "  Agent";
        NavLblWorkspace.Text = $"  {Strings.Nav_Workspace}";
        NavLblModels.Text = $"  {Strings.Nav_Models}";
        NavLblServer.Text = $"  {Strings.Nav_Server}";
        NavLblSettings.Text = $"  {Strings.Nav_Settings}";
        NavLblLogs.Text = $"  {Strings.Nav_Logs}";
        NavLblDiagnostics.Text = $"  {Strings.Nav_Diagnostics}";
        NavLblAdvisor.Text = "  Advisor";

        // Status bar
        StatusLblProject.Text = Strings.Status_Project;
        StatusLblModel.Text = Strings.Status_Model;
        StatusLblServer.Text = Strings.Status_Server;
        StatusLblRam.Text = Strings.Status_RAM;
        StatusLblBackend.Text = Strings.Status_Backend;
        StatusLblMsgs.Text = Strings.Status_Msgs;

        UpdateStatusBar();
    }

    private void OnStatusTick(object? sender, EventArgs e)
    {
        UpdateStatusBar();
    }

    private void UpdateStatusBar()
    {
        var config = App.ConfigService.Load();

        var project = string.IsNullOrEmpty(config.DefaultModel) ? "\u2014" : System.IO.Path.GetFileNameWithoutExtension(config.DefaultModel);
        TxtStatusProject.Text = project;
        SetIndicator(IndicatorProject, string.IsNullOrEmpty(config.DefaultModel) ? "muted" : "green");

        TxtStatusModel.Text = string.IsNullOrEmpty(config.DefaultModel) ? "\u2014" : config.DefaultModel;
        SetIndicator(IndicatorModel, string.IsNullOrEmpty(config.DefaultModel) ? "red" : "green");

        var serverOnline = _serverStatus;
        TxtStatusServer.Text = serverOnline ? Strings.Status_Online : Strings.Status_Offline;
        SetIndicator(IndicatorServer, serverOnline ? "green" : "red");
        _ = RefreshServerStatusAsync();

        var memMb = GetProcessMemoryMb();
        TxtStatusMemory.Text = memMb > 0 ? $"{memMb} MB" : "\u2014";
        SetIndicator(IndicatorMemory, memMb == 0 ? "muted" : memMb < 500 ? "green" : memMb < 1000 ? "yellow" : "red");

        var hasBackend = !string.IsNullOrEmpty(config.BackendPath) && System.IO.File.Exists(config.BackendPath);
        TxtStatusBackend.Text = hasBackend ? Strings.Status_Ready : Strings.Status_NotSet;
        SetIndicator(IndicatorBackend, hasBackend ? "green" : "yellow");

        TxtStatusMessages.Text = _messageCount.ToString();
        SetIndicator(IndicatorMessages, _messageCount > 0 ? "green" : "muted");
    }

    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush GreenIndicator = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush YellowIndicator = CreateFrozen(0xF3, 0x9C, 0x12);
    private static readonly SolidColorBrush RedIndicator = CreateFrozen(0xE7, 0x4C, 0x3C);
    private static readonly SolidColorBrush MutedIndicator = CreateFrozen(0x9B, 0xA3, 0xB0);

    private void SetIndicator(Border indicator, string color)
    {
        indicator.Background = color switch
        {
            "green" => GreenIndicator,
            "yellow" => YellowIndicator,
            "red" => RedIndicator,
            _ => MutedIndicator
        };
    }

    private async Task RefreshServerStatusAsync()
    {
        if (System.Threading.Interlocked.Exchange(ref _serverCheckPending, 1) == 1) return;
        try
        {
            var online = await IsServerRunningAsync();
            _serverStatus = online;
            TxtStatusServer.Text = online ? Strings.Status_Online : Strings.Status_Offline;
            SetIndicator(IndicatorServer, online ? "green" : "red");
        }
        catch { /* keep previous status on failure */ }
        finally
        {
            System.Threading.Interlocked.Exchange(ref _serverCheckPending, 0);
        }
    }

    private static bool IsLocalHost(string host)
    {
        return host.Equals("127.0.0.1", StringComparison.OrdinalIgnoreCase)
            || host.Equals("localhost", StringComparison.OrdinalIgnoreCase)
            || host.Equals("::1", StringComparison.OrdinalIgnoreCase);
    }

    private async Task<bool> IsServerRunningAsync()
    {
        var config = App.ConfigService.Current ?? App.ConfigService.Load();
        try
        {
            var processes = Process.GetProcessesByName("llama-server");
            if (processes.Length > 0)
            {
                foreach (var p in processes) p.Dispose();
                return true;
            }

            var host = string.IsNullOrWhiteSpace(config.ServerHost) ? "127.0.0.1" : config.ServerHost.Trim();
            if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$")
                || !IsLocalHost(host))
                return false;
            if (config.ServerPort < 1 || config.ServerPort > 65535)
                return false;

            using var response = await _probeClient.GetAsync($"http://{host}:{config.ServerPort}/v1/models");
            return response.IsSuccessStatusCode;
        }
        catch
        {
            return false;
        }
    }

    private long GetProcessMemoryMb()
    {
        try
        {
            using var process = Process.GetCurrentProcess();
            return process.WorkingSet64 / (1024 * 1024);
        }
        catch
        {
            return 0;
        }
    }

    public void IncrementMessageCount() => System.Threading.Interlocked.Increment(ref _messageCount);

    internal void NavigateTo(string pageName)
    {
        _currentPage = pageName;
        TxtPageName.Text = $"LlamaDev \u00b7 {pageName}";
        App.LogService.Log(LogCategory.UI, $"Navigated to {pageName}");

        if (pageName == "Chat" && !string.IsNullOrEmpty(_activeChatSessionId))
            _pendingChatSessionId = _activeChatSessionId;
        else if (pageName == "Agent" && !string.IsNullOrEmpty(_activeAgentSessionId))
            _pendingAgentSessionId = _activeAgentSessionId;
        else if (pageName == "Workspace" && !string.IsNullOrEmpty(_activeWorkspaceSessionId))
            _pendingWorkspaceSessionId = _activeWorkspaceSessionId;

        ContentArea.Content = (UserControl)_navigation.GetPage(pageName);

        UpdateHighlight(pageName);
    }

    private void UpdateHighlight(string activeTag)
    {
        var activeBrush = TryFindResource("SidebarActiveForeground") as Brush ?? System.Windows.Media.Brushes.White;
        var inactiveBrush = TryFindResource("SidebarForeground") as Brush ?? System.Windows.Media.Brushes.Gray;

        foreach (var btn in _navButtons)
        {
            if (btn.Tag is string tag)
            {
                var isActive = tag == activeTag;
                if (TryFindResource(isActive ? "NavButtonActive" : "NavButton") is Style s)
                    btn.Style = s;

                if (btn.Content is StackPanel sp)
                {
                    foreach (var child in sp.Children)
                    {
                        if (child is TextBlock tb)
                            tb.Foreground = isActive ? activeBrush : inactiveBrush;
                    }
                }
            }
        }
    }

    private void OnNavClick(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string tag)
            NavigateTo(tag);
    }

    private void OnNavigate(object sender, RoutedEventArgs e)
    {
        if (sender is MenuItem item && item.Tag is string tag)
            NavigateTo(tag);
    }

    private void OnExit(object sender, RoutedEventArgs e) => Close();

    private void OnMenuAction(object sender, RoutedEventArgs e)
    {
        if (sender is MenuItem item && item.Tag is string tag)
        {
            var message = tag switch
            {
                "NewProject" => "Project creation will be available in a future release.",
                "OpenProject" => "Project opening will be available in a future release.",
                "About" => $"LlamaDev v{HardwareProfiler.AppVersion}\nLocal AI development agent\nPowered by llama.cpp",
                _ => "This feature is under development."
            };
            MessageBox.Show(message, "LlamaDev", MessageBoxButton.OK, MessageBoxImage.Information);
        }
    }
}
