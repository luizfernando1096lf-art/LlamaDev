using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.Win32;
using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public partial class WorkspaceView : UserControl
{
    private string _projectPath = "";
    private readonly Dictionary<string, bool> _expandedFolders = new();
    private string _searchFilter = "";
    private string _selectedFilePath = "";
    private double _scrollOffset;
    private readonly SessionService _sessions = new();
    private string _sessionId = "";
    private DateTime _sessionCreatedAt;
    private readonly DispatcherTimer _autoSaveTimer;

    private static readonly HashSet<string> IgnoredFolders = new(StringComparer.OrdinalIgnoreCase)
    {
        ".git", ".svn", ".hg", "node_modules", "__pycache__", ".vs", ".vscode",
        "bin", "obj", "target", ".idea", ".DS_Store", "Thumbs.db"
    };

    private static readonly HashSet<string> IgnoredFiles = new(StringComparer.OrdinalIgnoreCase)
    {
        ".gitkeep", ".gitignore", ".editorconfig", "Thumbs.db", ".DS_Store"
    };

    public WorkspaceView()
    {
        InitializeComponent();
        _autoSaveTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(30) };
        _autoSaveTimer.Tick += OnAutoSaveTick;
        FileTree.SelectedItemChanged += OnFileTreeSelectedItemChanged;
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnAutoSaveTick(object? sender, EventArgs e) => SaveSession();

    private void OnFileTreeSelectedItemChanged(object sender, RoutedPropertyChangedEventArgs<object> e)
    {
        if (e.NewValue is TreeViewItem item && item.Tag is string path)
            _selectedFilePath = path;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += RefreshLocalization;
        RefreshLocalization();

        if (Window.GetWindow(this) is MainWindow mainWindow)
        {
            var pendingId = mainWindow.GetPendingWorkspaceSessionId();
            if (!string.IsNullOrEmpty(pendingId))
            {
                RestoreSession(pendingId);
            }
        }

        if (string.IsNullOrEmpty(_sessionId))
        {
            _sessionId = _sessions.CreateNewSession("workspace");
            _sessionCreatedAt = DateTime.Now;
            var config = App.ConfigService.Current ?? App.ConfigService.Load();
            if (!string.IsNullOrEmpty(config.WorkspacePath) && Directory.Exists(config.WorkspacePath))
            {
                _projectPath = config.WorkspacePath;
                TxtProjectPath.Text = _projectPath;
                LoadWorkspace();
            }
        }
        else if (!string.IsNullOrEmpty(_projectPath) && Directory.Exists(_projectPath))
        {
            LoadWorkspace();
        }

        ReportSessionId();
        _autoSaveTimer.Start();

        if (FileTree.Items.Count > 0)
        {
            RestoreExpandedState(FileTree.Items);
            RestoreSelectedFile(FileTree.Items);
            _ = Dispatcher.BeginInvoke(new Action(() =>
            {
                var sv = FindScrollViewer(FileTree);
                if (sv != null)
                    sv.ScrollToVerticalOffset(_scrollOffset);
            }), DispatcherPriority.Loaded);
        }
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _autoSaveTimer.Stop();
        SaveTreeState();
        SaveSession();
        Strings.LanguageChanged -= RefreshLocalization;
    }

    public void RestoreSession(string sessionId)
    {
        var data = _sessions.LoadWorkspaceSession(sessionId);
        if (data == null) return;

        _sessionId = data.SessionId;
        _sessionCreatedAt = data.CreatedAt;
        ReportSessionId();

        if (!string.IsNullOrEmpty(data.ProjectPath) && Directory.Exists(data.ProjectPath))
        {
            _projectPath = data.ProjectPath;
            TxtProjectPath.Text = _projectPath;
        }

        _expandedFolders.Clear();
        foreach (var path in data.ExpandedFolders)
            _expandedFolders[path] = true;

        _selectedFilePath = data.SelectedFilePath;
        _searchFilter = data.SearchText;
        _scrollOffset = data.ScrollOffset;

        if (!string.IsNullOrEmpty(data.SearchText))
            TxtSearch.Text = data.SearchText;

        if (string.IsNullOrEmpty(_projectPath))
            App.LogService.Log(LogCategory.UI, $"Workspace session restored: {sessionId}, no project path");
        else
            App.LogService.Log(LogCategory.UI, $"Workspace session restored: {sessionId}, project={_projectPath}");
    }

    public void SaveSession()
    {
        if (string.IsNullOrEmpty(_sessionId)) return;

        SaveTreeState();

        var data = new WorkspaceSessionData
        {
            SessionId = _sessionId,
            SessionType = "workspace",
            CreatedAt = _sessionCreatedAt,
            ProjectPath = _projectPath,
            ExpandedFolders = _expandedFolders.Where(kv => kv.Value).Select(kv => kv.Key).ToList(),
            SelectedFilePath = _selectedFilePath,
            SearchText = _searchFilter,
            ScrollOffset = _scrollOffset
        };

        _sessions.SaveWorkspaceSession(data);
    }

    private void ReportSessionId()
    {
        if (Window.GetWindow(this) is MainWindow mainWindow)
            mainWindow.SetWorkspaceSessionId(_sessionId);
    }

    private void SaveTreeState()
    {
        _expandedFolders.Clear();
        SaveExpandedState(FileTree.Items);

        var sv = FindScrollViewer(FileTree);
        if (sv != null)
            _scrollOffset = sv.VerticalOffset;
    }

    private void SaveExpandedState(ItemCollection items)
    {
        foreach (TreeViewItem? item in items)
        {
            if (item == null) continue;
            if (item.Tag is string path)
                _expandedFolders[path] = item.IsExpanded;
            if (item.HasItems)
                SaveExpandedState(item.Items);
        }
    }

    private void RestoreExpandedState(ItemCollection items)
    {
        foreach (TreeViewItem? item in items)
        {
            if (item == null) continue;
            if (item.Tag is string path && _expandedFolders.TryGetValue(path, out var expanded))
                item.IsExpanded = expanded;
            if (item.HasItems)
                RestoreExpandedState(item.Items);
        }
    }

    private void RestoreSelectedFile(ItemCollection items)
    {
        if (string.IsNullOrEmpty(_selectedFilePath)) return;
        foreach (TreeViewItem? item in items)
        {
            if (item == null) continue;
            if (item.Tag is string path && path == _selectedFilePath)
            {
                item.IsSelected = true;
                item.BringIntoView();
                return;
            }
            if (item.HasItems)
                RestoreSelectedFile(item.Items);
        }
    }

    private static ScrollViewer? FindScrollViewer(DependencyObject dep)
    {
        if (dep is ScrollViewer sv) return sv;
        for (int i = 0; i < VisualTreeHelper.GetChildrenCount(dep); i++)
        {
            var child = VisualTreeHelper.GetChild(dep, i);
            var result = FindScrollViewer(child);
            if (result != null) return result;
        }
        return null;
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Workspace_Title;
        TxtSubtitle.Text = Strings.Workspace_Subtitle;
        TxtOpenProjectLabel.Text = Strings.Workspace_OpenProject;
        TxtFileCount.Text = Strings.Workspace_Files;
        BtnRefresh.ToolTip = Strings.Workspace_RefreshTip;
        TxtProjectPath.Text = string.IsNullOrEmpty(_projectPath) ? Strings.Workspace_NoProjectSelected : _projectPath;
        TxtEmptyTitle.Text = Strings.Workspace_NoProjectOpen;
        TxtEmptyHint.Text = Strings.Workspace_ClickToBrowse;
        TxtLoading.Text = Strings.Workspace_Loading;
    }

    private void OnOpenProject(object sender, RoutedEventArgs e)
    {
        var dialog = new OpenFolderDialog
        {
            Title = Strings.Workspace_SelectFolder
        };

        if (!string.IsNullOrEmpty(_projectPath) && Directory.Exists(_projectPath))
            dialog.InitialDirectory = _projectPath;

        if (dialog.ShowDialog() == true)
        {
            _projectPath = dialog.FolderName;
            TxtProjectPath.Text = _projectPath;
            _selectedFilePath = "";
            _scrollOffset = 0;
            App.LogService.Log(LogCategory.UI, $"Workspace opened: {_projectPath}");
            SaveTreeState();
            LoadWorkspace();
            SaveSession();
        }
    }

    private void OnRefresh(object sender, RoutedEventArgs e)
    {
        if (!string.IsNullOrEmpty(_projectPath) && Directory.Exists(_projectPath))
        {
            SaveTreeState();
            LoadWorkspace();
        }
    }

    private void OnSearchChanged(object sender, TextChangedEventArgs e)
    {
        _searchFilter = TxtSearch.Text.Trim().ToLowerInvariant();
        if (!string.IsNullOrEmpty(_projectPath) && Directory.Exists(_projectPath))
        {
            SaveTreeState();
            LoadWorkspace();
        }
    }

    private async void LoadWorkspace()
    {
        EmptyState.Visibility = Visibility.Collapsed;
        LoadingState.Visibility = Visibility.Visible;
        FileTree.Visibility = Visibility.Collapsed;

        var projectPath = _projectPath;
        var filter = _searchFilter;
        var expandedSnapshot = new Dictionary<string, bool>(_expandedFolders);
        var selectedPath = _selectedFilePath;
        var scrollOffset = _scrollOffset;

        try
        {
            var totalCount = await System.Threading.Tasks.Task.Run(() =>
            {
                try
                {
                    // Limit enumeration to avoid UI freeze on huge workspaces
                    const int maxEntries = 10000;
                    var files = Directory.EnumerateFiles(projectPath, "*.*", SearchOption.AllDirectories).Take(maxEntries).Count();
                    var dirs = Directory.EnumerateDirectories(projectPath, "*.*", SearchOption.AllDirectories).Take(maxEntries).Count();
                    int total = files + dirs;
                    return total;
                }
                catch { return 0; }
            });

            TxtFileCount.Text = string.Format(Strings.Workspace_Items, totalCount);

            FileTree.Items.Clear();
            var root = BuildTreeNode(projectPath, isRoot: true, depth: 0);
            if (root != null)
                FileTree.Items.Add(root);

            // Restore state from snapshot
            foreach (var kv in expandedSnapshot) _expandedFolders[kv.Key] = kv.Value;
            _selectedFilePath = selectedPath;
            _scrollOffset = scrollOffset;

            RestoreExpandedState(FileTree.Items);
            RestoreSelectedFile(FileTree.Items);

            LoadingState.Visibility = Visibility.Collapsed;
            FileTree.Visibility = Visibility.Visible;

            _ = Dispatcher.BeginInvoke(new Action(() =>
            {
                var sv = FindScrollViewer(FileTree);
                if (sv != null)
                    sv.ScrollToVerticalOffset(_scrollOffset);
            }), DispatcherPriority.Loaded);
        }
        catch (Exception ex)
        {
            LoadingState.Visibility = Visibility.Collapsed;
            TxtLoading.Text = string.Format(Strings.Workspace_Error, ex.Message);
            LoadingState.Visibility = Visibility.Visible;
        }
    }

    private TreeViewItem? BuildTreeNode(string path, bool isRoot = false, int depth = 0)
    {
        if (depth > 64) return null; // prevent StackOverflow on deep/junctioned trees
        var name = Path.GetFileName(path);
        if (string.IsNullOrEmpty(name))
            name = path;

        if (!isRoot && ShouldIgnore(name, isFolder: true))
            return null;

        var node = new TreeViewItem
        {
            Header = CreateNodeHeader(name, isFolder: true),
            Tag = path,
            FontWeight = isRoot ? FontWeights.SemiBold : FontWeights.Normal
        };

        if (_expandedFolders.TryGetValue(path, out var expanded))
            node.IsExpanded = expanded;
        else if (isRoot || name == Path.GetFileName(_projectPath))
            node.IsExpanded = true;

        try
        {
            // Limit per-folder entries to avoid UI freeze
            var dirs = Directory.EnumerateDirectories(path)
                .Select(d => Path.GetFileName(d))
                .Where(n => !ShouldIgnore(n, true))
                .OrderBy(n => n, StringComparer.OrdinalIgnoreCase)
                .Take(500)
                .ToList();

            foreach (var dir in dirs)
            {
                var fullPath = Path.Combine(path, dir);
                if (!MatchesFilter(dir, true))
                    continue;

                var childNode = BuildTreeNode(fullPath, depth: depth + 1);
                if (childNode != null)
                    node.Items.Add(childNode);
            }

            var files = Directory.EnumerateFiles(path)
                .Select(f => Path.GetFileName(f))
                .Where(n => !ShouldIgnore(n, false))
                .OrderBy(n => n, StringComparer.OrdinalIgnoreCase)
                .Take(500)
                .ToList();

            foreach (var file in files)
            {
                if (!MatchesFilter(file, false))
                    continue;

                var fullPath = Path.Combine(path, file);
                var fileNode = new TreeViewItem
                {
                    Header = CreateNodeHeader(file, isFolder: false),
                    Tag = fullPath,
                    FontWeight = FontWeights.Normal
                };
                node.Items.Add(fileNode);
            }

            if (node.Items.Count > 0 && !_expandedFolders.ContainsKey(path))
                node.IsExpanded = true;
        }
        catch (Exception ex)
        {
            App.LogService.Log(LogCategory.UI, $"Error loading workspace: {ex.Message}");
        }

        return node;
    }

    private bool ShouldIgnore(string name, bool isFolder)
    {
        if (isFolder)
            return IgnoredFolders.Contains(name);
        return IgnoredFiles.Contains(name) || name.StartsWith(".");
    }

    private bool MatchesFilter(string name, bool isFolder)
    {
        if (string.IsNullOrEmpty(_searchFilter))
            return true;

        return name.ToLowerInvariant().Contains(_searchFilter);
    }

    private StackPanel CreateNodeHeader(string name, bool isFolder)
    {
        var sp = new StackPanel { Orientation = Orientation.Horizontal };

        var icon = new TextBlock
        {
            FontFamily = new FontFamily("Segoe MDL2 Assets"),
            FontSize = 13,
            Foreground = (isFolder
                ? TryFindResource("AccentBrush")
                : TryFindResource("MutedForeground")) as Brush ?? System.Windows.Media.Brushes.Gray,
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(0, 0, 6, 0),
            Text = isFolder ? "\uE8B7" : GetFileIcon(name)
        };

        var label = new TextBlock
        {
            Text = name,
            FontSize = 12.5,
            Foreground = TryFindResource("PrimaryForeground") as Brush ?? System.Windows.Media.Brushes.Black,
            VerticalAlignment = VerticalAlignment.Center
        };

        sp.Children.Add(icon);
        sp.Children.Add(label);
        return sp;
    }

    private string GetFileIcon(string fileName)
    {
        var ext = Path.GetExtension(fileName).ToLowerInvariant();
        return ext switch
        {
            ".cs" or ".rs" or ".py" or ".js" or ".ts" => "\uE735",
            ".xaml" or ".xml" or ".json" or ".toml" or ".yaml" or ".yml" => "\uE7C3",
            ".md" or ".txt" or ".log" => "\uE8A5",
            ".png" or ".jpg" or ".jpeg" or ".gif" or ".bmp" or ".ico" => "\uE91B",
            ".exe" or ".dll" or ".so" => "\uE7AC",
            ".zip" or ".tar" or ".gz" or ".7z" => "\uE74D",
            _ => "\uE7C3"
        };
    }
}
