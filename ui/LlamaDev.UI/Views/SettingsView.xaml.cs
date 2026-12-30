using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.Win32;
using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public partial class SettingsView : UserControl
{
    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush WarningBrush = CreateFrozen(0xFF, 0x98, 0x00);
    private static readonly SolidColorBrush ErrorBrush = CreateFrozen(0xFF, 0x57, 0x22);
    private readonly ConfigService _config = App.ConfigService;
    private AppConfig _original = new();
    private bool _isDirty;
    private string _currentCategory = "All";
    private string _searchQuery = "";
    private readonly Dictionary<string, Control> _paramControls = new();
    private readonly List<LlamaParam> _allParams;
    private double _scrollOffset;
    private bool _configLoaded;

    public SettingsView()
    {
        InitializeComponent();
        _allParams = LlamaParamCatalog.GetAll();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        BuildCategoryPills();
        if (!_configLoaded)
        {
            LoadConfig();
            _configLoaded = true;
        }
        RefreshLocalization();
        Strings.LanguageChanged += OnLanguageRefresh;

        Dispatcher.BeginInvoke(new Action(() =>
        {
            var sv = FindScrollViewer(this);
            if (sv != null)
                sv.ScrollToVerticalOffset(_scrollOffset);
        }), DispatcherPriority.Loaded);
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        var sv = FindScrollViewer(this);
        if (sv != null)
            _scrollOffset = sv.VerticalOffset;
        Strings.LanguageChanged -= OnLanguageRefresh;
    }

    private void OnLanguageRefresh()
    {
        Dispatcher.BeginInvoke(new Action(() =>
        {
            RefreshLocalization();
            BuildCategoryPills();
            RefreshCategoryButtons();
            RefreshParamList();
        }));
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
        LblTitle.Text = Strings.Settings_Title;
        LblSubtitle.Text = Strings.Settings_Subtitle;
        LblCoreSection.Text = Strings.Settings_BackendConfig;
        LblBackendLabel.Text = Strings.Settings_llamaExecutable;
        LblBackendHint.Text = Strings.Settings_llamaExecutableHint;
        LblModelsLabel.Text = Strings.Settings_ModelsFolder;
        LblModelsHint.Text = Strings.Settings_ModelsFolderHint;
        LblModelLabel.Text = Strings.Settings_DefaultModel;
        LblModelHint.Text = Strings.Settings_DefaultModelHint;
        LblWorkspaceLabel.Text = Strings.Settings_WorkspacePath;
        LblWorkspaceHint.Text = Strings.Settings_WorkspacePathHint;
        LblLlamaSection.Text = Strings.Settings_BackendConfig + " — llama.cpp";
        _suppressSearch = true;
        TxtSearch.Text = string.IsNullOrEmpty(_searchQuery)
            ? Strings.Settings_SearchPlaceholder
            : _searchQuery;
        _suppressSearch = false;
        TxtDirtyIndicator.Text = Strings.Settings_UnsavedChanges;
        BtnSave.Content = Strings.Settings_Save;
        BtnCancel.Content = Strings.Settings_Cancel;
        BtnRestoreDefaults.Content = Strings.Settings_RestoreDefaults;
        BtnTestConnection.Content = Strings.Settings_TestConnection;
        BtnCatAll.Content = Strings.Settings_AllCategories;
    }

    private void BuildCategoryPills()
    {
        CategoryPills.Children.Clear();

        var allBtn = new Button
        {
            Content = Strings.Settings_AllCategories,
            Tag = "All",
            Padding = new Thickness(12, 5, 12, 5),
            Margin = new Thickness(0, 0, 6, 0),
            FontSize = 11,
            Cursor = Cursors.Hand,
            Background = (Brush)FindResource("AccentBrush"),
            Foreground = Brushes.White,
            BorderThickness = new Thickness(0),
        };
        allBtn.Click += OnCategoryPillClick;
        CategoryPills.Children.Add(allBtn);

        foreach (LlamaParamCategory cat in Enum.GetValues(typeof(LlamaParamCategory)))
        {
            var btn = new Button
            {
                Content = LlamaParamCatalog.CategoryDisplayName(cat),
                Tag = cat.ToString(),
                Padding = new Thickness(12, 5, 12, 5),
                Margin = new Thickness(0, 0, 6, 0),
                FontSize = 11,
                Cursor = Cursors.Hand,
                Background = (Brush)FindResource("CardBackground"),
                Foreground = (Brush)FindResource("PrimaryForeground"),
                BorderBrush = (Brush)FindResource("BorderBrush"),
                BorderThickness = new Thickness(1),
            };
            btn.Click += OnCategoryPillClick;
            CategoryPills.Children.Add(btn);
        }
    }

    private void OnCategoryPillClick(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string tag)
        {
            _currentCategory = tag;
            RefreshCategoryButtons();
            SaveParamValues();
            RefreshParamList();
        }
    }

    private void RefreshCategoryButtons()
    {
        foreach (var child in CategoryPills.Children)
        {
            if (child is Button btn && btn.Tag is string tag)
            {
                var isActive = tag == _currentCategory;
                btn.Background = isActive
                    ? (Brush)FindResource("AccentBrush")
                    : (Brush)FindResource("CardBackground");
                btn.Foreground = isActive
                    ? Brushes.White
                    : (Brush)FindResource("PrimaryForeground");
                btn.BorderBrush = isActive
                    ? (Brush)FindResource("AccentBrush")
                    : (Brush)FindResource("BorderBrush");
            }
        }
    }

    private void OnCategoryClick(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string tag)
        {
            _currentCategory = tag;
            RefreshCategoryButtons();
            SaveParamValues();
            RefreshParamList();
        }
    }

    private bool _suppressSearch;

    private void OnSearchChanged(object sender, TextChangedEventArgs e)
    {
        if (_suppressSearch) return;
        var text = TxtSearch.Text;
        if (text == Strings.Settings_SearchPlaceholder || string.IsNullOrWhiteSpace(text))
            _searchQuery = "";
        else
            _searchQuery = text;

        SaveParamValues();
        RefreshParamList();
    }

    private void LoadConfig()
    {
        _original = _config.Load();
        TxtBackendPath.Text = _original.BackendPath;
        TxtModelsFolder.Text = _original.ModelsFolder;
        TxtDefaultModel.Text = _original.DefaultModel;
        TxtWorkspacePath.Text = _original.WorkspacePath;

        foreach (var param in _allParams)
        {
            var stored = _original.GetParam<object>(param.Id);
            param.CurrentValue = stored ?? param.DefaultValue;
        }

        _isDirty = false;
        UpdateDirtyIndicator();
        HideStatus();
        RefreshParamList();
    }

    private void RefreshParamList()
    {
        ParamList.Children.Clear();
        _paramControls.Clear();

        List<LlamaParam> filtered;
        if (_currentCategory == "All")
            filtered = string.IsNullOrEmpty(_searchQuery)
                ? _allParams
                : LlamaParamCatalog.Search(_searchQuery);
        else if (Enum.TryParse<LlamaParamCategory>(_currentCategory, out var cat))
            filtered = string.IsNullOrEmpty(_searchQuery)
                ? _allParams.Where(p => p.Category == cat).ToList()
                : LlamaParamCatalog.Search(_searchQuery).Where(p => p.Category == cat).ToList();
        else
            filtered = _allParams;

        TxtParamCount.Text = string.Format(Strings.Settings_ParamCount, filtered.Count);

        if (filtered.Count == 0)
        {
            var empty = new TextBlock
            {
                Text = Strings.Settings_NoParamsFound,
                FontSize = 12,
                Foreground = (Brush)FindResource("MutedForeground"),
                Margin = new Thickness(0, 20, 0, 0),
                HorizontalAlignment = HorizontalAlignment.Center
            };
            ParamList.Children.Add(empty);
            return;
        }

        var grouped = filtered.GroupBy(p => p.Category).OrderBy(g => g.Key);
        foreach (var group in grouped)
        {
            var header = new TextBlock
            {
                Text = LlamaParamCatalog.CategoryDisplayName(group.Key),
                FontSize = 11,
                FontWeight = FontWeights.SemiBold,
                Foreground = (Brush)FindResource("AccentBrush"),
                Margin = new Thickness(0, 16, 0, 8)
            };
            ParamList.Children.Add(header);

            foreach (var param in group)
            {
                var card = CreateParamCard(param);
                ParamList.Children.Add(card);
            }
        }
    }

    private Border CreateParamCard(LlamaParam param)
    {
        var card = new Border
        {
            Style = (Style)FindResource("CardBorder"),
            Margin = new Thickness(0, 0, 0, 8),
            Padding = new Thickness(14, 12, 14, 12)
        };

        var grid = new Grid();
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        // Left column: info
        var infoStack = new StackPanel();

        // Row 1: Name + Flag + Restart badge
        var headerRow = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 4) };

        var nameBlock = new TextBlock
        {
            Text = param.DisplayName,
            FontSize = 12.5,
            FontWeight = FontWeights.SemiBold,
            Foreground = (Brush)FindResource("PrimaryForeground"),
            VerticalAlignment = VerticalAlignment.Center
        };
        headerRow.Children.Add(nameBlock);

        var flagBlock = new TextBlock
        {
            Text = $"  {param.Flag}",
            FontSize = 11,
            Foreground = (Brush)FindResource("AccentBrush"),
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(8, 0, 0, 0)
        };
        headerRow.Children.Add(flagBlock);

        if (param.RequiresRestart)
        {
            var restartBadge = new Border
            {
                Background = WarningBrush,
                CornerRadius = new CornerRadius(3),
                Padding = new Thickness(5, 2, 5, 2),
                Margin = new Thickness(8, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            var restartText = new TextBlock
            {
                Text = Strings.Settings_RestartRequired,
                FontSize = 9,
                Foreground = Brushes.White,
                FontWeight = FontWeights.SemiBold
            };
            restartBadge.Child = restartText;
            headerRow.Children.Add(restartBadge);
        }

        infoStack.Children.Add(headerRow);

        // Row 2: Description
        var descBlock = new TextBlock
        {
            Text = param.Description,
            FontSize = 10.5,
            Foreground = (Brush)FindResource("MutedForeground"),
            TextWrapping = TextWrapping.Wrap,
            Margin = new Thickness(0, 0, 0, 8),
            MaxWidth = 450
        };
        infoStack.Children.Add(descBlock);

        // Row 3: Default + Recommended + Impact
        var metaRow = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 4) };

        AddMetaLabel(metaRow, $"{Strings.Settings_DefaultValue}: {param.DefaultValue}");
        if (param.RecommendedValue != null)
            AddMetaLabel(metaRow, $"  |  {Strings.Settings_RecommendedValue}: {param.RecommendedValue}");

        infoStack.Children.Add(metaRow);

        // Row 4: Impacts
        var impactRow = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 4) };
        AddImpactLabel(impactRow, Strings.Settings_ImpactPerformance, param.ImpactPerformance);
        AddImpactLabel(impactRow, Strings.Settings_ImpactQuality, param.ImpactQuality);
        AddImpactLabel(impactRow, Strings.Settings_ImpactRam, param.ImpactRam);
        AddImpactLabel(impactRow, Strings.Settings_ImpactVram, param.ImpactVram);
        infoStack.Children.Add(impactRow);

        Grid.SetColumn(infoStack, 0);
        grid.Children.Add(infoStack);

        // Right column: value control + restore button
        var rightStack = new StackPanel
        {
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(12, 0, 0, 0)
        };

        Control valueControl = CreateValueControl(param);
        _paramControls[param.Id] = valueControl;
        rightStack.Children.Add(valueControl);

        var restoreBtn = new Button
        {
            Content = Strings.Settings_RestoreParamDefault,
            FontSize = 10,
            Padding = new Thickness(8, 3, 8, 3),
            Margin = new Thickness(0, 4, 0, 0),
            Cursor = Cursors.Hand,
            Background = (Brush)FindResource("CardBackground"),
            Foreground = (Brush)FindResource("MutedForeground"),
            BorderBrush = (Brush)FindResource("BorderBrush"),
            BorderThickness = new Thickness(1),
            Tag = param.Id
        };
        restoreBtn.Click += OnRestoreParamDefault;
        rightStack.Children.Add(restoreBtn);

        Grid.SetColumn(rightStack, 1);
        grid.Children.Add(rightStack);

        card.Child = grid;
        return card;
    }

    private void AddMetaLabel(StackPanel parent, string text)
    {
        var label = new TextBlock
        {
            Text = text,
            FontSize = 10,
            Foreground = (Brush)FindResource("MutedForeground"),
            Margin = new Thickness(0, 0, 8, 0),
            VerticalAlignment = VerticalAlignment.Center
        };
        parent.Children.Add(label);
    }

    private void AddImpactLabel(StackPanel parent, string category, string value)
    {
        if (string.IsNullOrEmpty(value)) return;

        var color = value.Contains("High", StringComparison.OrdinalIgnoreCase) || value.Contains("Very", StringComparison.OrdinalIgnoreCase)
            ? ErrorBrush
            : value.Contains("Medium", StringComparison.OrdinalIgnoreCase)
                ? WarningBrush
                : (Brush)FindResource("MutedForeground");

        var label = new TextBlock
        {
            Text = $"  {category}: {value}",
            FontSize = 9.5,
            Foreground = color,
            Margin = new Thickness(0, 0, 10, 0),
            VerticalAlignment = VerticalAlignment.Center
        };
        parent.Children.Add(label);
    }

    private Control CreateValueControl(LlamaParam param)
    {
        var currentVal = param.GetEffectiveValue();

        switch (param.DataType)
        {
            case LlamaParamDataType.Bool:
                var cb = new CheckBox
                {
                    IsChecked = currentVal is bool b ? b : false,
                    FontSize = 12,
                    VerticalContentAlignment = VerticalAlignment.Center,
                    Tag = param.Id
                };
                cb.Checked += OnParamValueChanged;
                cb.Unchecked += OnParamValueChanged;
                return cb;

            case LlamaParamDataType.Int:
            case LlamaParamDataType.Double:
                var txt = new TextBox
                {
                    Text = currentVal?.ToString() ?? "",
                    Width = 100,
                    Padding = new Thickness(8, 5, 8, 5),
                    FontSize = 12,
                    HorizontalContentAlignment = HorizontalAlignment.Right,
                    BorderBrush = (Brush)FindResource("BorderBrush"),
                    BorderThickness = new Thickness(1),
                    Background = (Brush)FindResource("CardBackground"),
                    Foreground = (Brush)FindResource("PrimaryForeground"),
                    Tag = param.Id
                };
                txt.TextChanged += OnParamValueChanged;
                return txt;

            case LlamaParamDataType.String:
                var stxt = new TextBox
                {
                    Text = currentVal?.ToString() ?? "",
                    Width = 160,
                    Padding = new Thickness(8, 5, 8, 5),
                    FontSize = 12,
                    BorderBrush = (Brush)FindResource("BorderBrush"),
                    BorderThickness = new Thickness(1),
                    Background = (Brush)FindResource("CardBackground"),
                    Foreground = (Brush)FindResource("PrimaryForeground"),
                    Tag = param.Id
                };
                stxt.TextChanged += OnParamValueChanged;
                return stxt;

            default:
                return new TextBox { Width = 100, IsEnabled = false };
        }
    }

    private void OnParamValueChanged(object sender, RoutedEventArgs e)
    {
        if (sender is Control control && control.Tag is string paramId)
        {
            var param = _allParams.FirstOrDefault(p => p.Id == paramId);
            if (param != null)
            {
                switch (control)
                {
                    case CheckBox cb:
                        param.CurrentValue = cb.IsChecked == true;
                        break;
                    case TextBox tb:
                        if (param.DataType == LlamaParamDataType.Int && int.TryParse(tb.Text, out int intVal))
                            param.CurrentValue = intVal;
                        else if (param.DataType == LlamaParamDataType.Double && double.TryParse(tb.Text, System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out double dblVal))
                            param.CurrentValue = dblVal;
                        else if (param.DataType == LlamaParamDataType.String)
                            param.CurrentValue = tb.Text;
                        break;
                }
            }
        }
        _isDirty = true;
        UpdateDirtyIndicator();
    }

    private void SaveParamValues()
    {
        foreach (var param in _allParams)
        {
            if (_paramControls.TryGetValue(param.Id, out var control))
            {
                switch (control)
                {
                    case CheckBox cb:
                        param.CurrentValue = cb.IsChecked == true;
                        break;
                    case TextBox tb:
                        if (param.DataType == LlamaParamDataType.Int && int.TryParse(tb.Text, out int intVal))
                            param.CurrentValue = intVal;
                        else if (param.DataType == LlamaParamDataType.Double && double.TryParse(tb.Text, System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out double dblVal))
                            param.CurrentValue = dblVal;
                        else if (param.DataType == LlamaParamDataType.String)
                            param.CurrentValue = tb.Text;
                        break;
                }
            }
        }
    }

    private void OnRestoreParamDefault(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && btn.Tag is string paramId)
        {
            var param = _allParams.FirstOrDefault(p => p.Id == paramId);
            if (param == null) return;

            param.CurrentValue = param.DefaultValue;

            if (_paramControls.TryGetValue(paramId, out var control))
            {
                switch (control)
                {
                    case CheckBox cb:
                        cb.IsChecked = param.DefaultValue is bool b ? b : false;
                        break;
                    case TextBox tb:
                        tb.Text = param.DefaultValue?.ToString() ?? "";
                        break;
                }
            }

            _isDirty = true;
            UpdateDirtyIndicator();
        }
    }

    private void OnFieldChanged(object sender, TextChangedEventArgs e)
    {
        _isDirty = true;
        UpdateDirtyIndicator();
    }

    private void UpdateDirtyIndicator()
    {
        TxtDirtyIndicator.Visibility = _isDirty ? Visibility.Visible : Visibility.Collapsed;
    }

    private void ShowStatus(string message, bool isError = false)
    {
        StatusBorder.Visibility = Visibility.Visible;
        StatusMessage.Text = message;
        StatusIcon.Text = isError ? "\uEA39" : "\uE73E";
        StatusIcon.Foreground = isError
            ? (Brush)FindResource("ErrorBrush")
            : (Brush)FindResource("AccentBrush");
        StatusBorder.Background = isError
            ? (Brush)FindResource("ErrorLight")
            : (Brush)FindResource("AccentLight");
    }

    private void HideStatus()
    {
        StatusBorder.Visibility = Visibility.Collapsed;
    }

    private bool ValidateInputs()
    {
        bool valid = true;

        if (string.IsNullOrWhiteSpace(TxtBackendPath.Text))
        {
            LblBackendHint.Text = Strings.Settings_HostEmpty;
            LblBackendHint.Foreground = (Brush)FindResource("ErrorBrush");
            valid = false;
        }
        else
        {
            LblBackendHint.Text = Strings.Settings_llamaExecutableHint;
            LblBackendHint.Foreground = (Brush)FindResource("MutedForeground");
        }

        return valid;
    }

    private AppConfig BuildConfig()
    {
        SaveParamValues();

        var config = new AppConfig
        {
            IsConfigured = true,
            BackendPath = TxtBackendPath.Text.Trim(),
            ModelsFolder = TxtModelsFolder.Text.Trim(),
            DefaultModel = TxtDefaultModel.Text.Trim(),
            WorkspacePath = TxtWorkspacePath.Text.Trim(),
            ServerHost = _original.ServerHost,
            ServerPort = _original.ServerPort,
            Timeout = _original.Timeout,
            Theme = _original.Theme,
            LlamaCppParams = new Dictionary<string, System.Text.Json.JsonElement>()
        };

        foreach (var param in _allParams)
        {
            var value = param.CurrentValue;
            if (value != null)
            {
                config.SetParam(param.Id, value);

                if (param.Id == "server_host" && value is string host)
                    config.ServerHost = host;
                else if (param.Id == "server_port" && value is int port)
                    config.ServerPort = port;
            }
        }

        return config;
    }

    private void OnBrowseBackend(object sender, RoutedEventArgs e)
    {
        var dialog = new OpenFileDialog
        {
            Title = "Select llama.cpp Server Executable",
            Filter = "Executable files (*.exe)|*.exe|All files (*.*)|*.*",
            FileName = "llama-server.exe"
        };

        if (!string.IsNullOrEmpty(TxtBackendPath.Text))
        {
            var dir = Path.GetDirectoryName(TxtBackendPath.Text);
            if (dir != null && Directory.Exists(dir))
                dialog.InitialDirectory = dir;
        }

        if (dialog.ShowDialog() == true)
        {
            TxtBackendPath.Text = dialog.FileName;
            LblBackendHint.Text = Path.GetFileName(dialog.FileName);
            LblBackendHint.Foreground = (Brush)FindResource("SuccessBrush");
            _isDirty = true;
            UpdateDirtyIndicator();
        }
    }

    private void OnBrowseModelsFolder(object sender, RoutedEventArgs e)
    {
        var dialog = new OpenFolderDialog { Title = "Select Models Folder" };

        if (!string.IsNullOrEmpty(TxtModelsFolder.Text) && Directory.Exists(TxtModelsFolder.Text))
            dialog.InitialDirectory = TxtModelsFolder.Text;

        if (dialog.ShowDialog() == true)
        {
            TxtModelsFolder.Text = dialog.FolderName;
            var count = Directory.GetFiles(dialog.FolderName, "*.gguf").Length;
            LblModelsHint.Text = count > 0
                ? $"{count} GGUF model(s) found"
                : "No GGUF models found in this folder";
            LblModelsHint.Foreground = count > 0
                ? (Brush)FindResource("SuccessBrush")
                : (Brush)FindResource("WarningBrush");
            _isDirty = true;
            UpdateDirtyIndicator();
        }
    }

    private void OnBrowseWorkspace(object sender, RoutedEventArgs e)
    {
        var dialog = new OpenFolderDialog { Title = "Select Workspace Folder" };

        if (!string.IsNullOrEmpty(TxtWorkspacePath.Text) && Directory.Exists(TxtWorkspacePath.Text))
            dialog.InitialDirectory = TxtWorkspacePath.Text;

        if (dialog.ShowDialog() == true)
        {
            TxtWorkspacePath.Text = dialog.FolderName;
            var fileCount = Directory.GetFiles(dialog.FolderName, "*.*", SearchOption.AllDirectories).Length;
            LblWorkspaceHint.Text = $"{fileCount} file(s) in workspace";
            LblWorkspaceHint.Foreground = (Brush)FindResource("SuccessBrush");
            _isDirty = true;
            UpdateDirtyIndicator();
        }
    }

    private async void OnTestConnection(object sender, RoutedEventArgs e)
    {
        BtnTestConnection.IsEnabled = false;
        BtnTestConnection.Content = Strings.Settings_Connecting;
        HideStatus();

        try
        {
            var host = string.IsNullOrWhiteSpace(_original.ServerHost) ? "127.0.0.1" : _original.ServerHost.Trim();
            if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$")
                || _original.ServerPort < 1 || _original.ServerPort > 65535)
            {
                ShowStatus(Strings.Settings_ConnectionFailed, true);
                return;
            }

            var url = $"http://{host}:{_original.ServerPort}/v1/models";
            using var client = new HttpClient { Timeout = TimeSpan.FromSeconds(5) };
            using var response = await client.GetAsync(url);
            if (response.IsSuccessStatusCode)
                ShowStatus($"{Strings.Settings_ConnectionSuccess} \u2014 {url}");
            else
                ShowStatus($"Server responded with {(int)response.StatusCode}", true);
        }
        catch (HttpRequestException)
        {
            ShowStatus(Strings.Settings_ConnectionFailed, true);
        }
        catch (TaskCanceledException)
        {
            ShowStatus(Strings.Settings_ConnectionTimeout, true);
        }
        catch (Exception ex)
        {
            ShowStatus($"Error: {ex.Message}", true);
        }
        finally
        {
            BtnTestConnection.IsEnabled = true;
            BtnTestConnection.Content = Strings.Settings_TestConnection;
        }
    }

    private void OnSave(object sender, RoutedEventArgs e)
    {
        if (!ValidateInputs())
        {
            ShowStatus(Strings.Settings_FixErrors, true);
            return;
        }

        var config = BuildConfig();
        _config.Save(config);
        _original = config;
        _isDirty = false;
        UpdateDirtyIndicator();
        ShowStatus(Strings.Settings_Saved);
        App.LogService.Log(LogCategory.UI, "Settings saved");
    }

    private void OnCancel(object sender, RoutedEventArgs e)
    {
        LoadConfig();
        HideStatus();
    }

    private void OnRestoreDefaults(object sender, RoutedEventArgs e)
    {
        var result = MessageBox.Show(
            Strings.Settings_RestoreConfirm,
            Strings.Settings_RestoreTitle,
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (result == MessageBoxResult.Yes)
        {
            var defaults = new AppConfig();
            TxtBackendPath.Text = defaults.BackendPath;
            TxtModelsFolder.Text = defaults.ModelsFolder;
            TxtDefaultModel.Text = defaults.DefaultModel;
            TxtWorkspacePath.Text = defaults.WorkspacePath;

            foreach (var param in _allParams)
            {
                param.CurrentValue = param.DefaultValue;
            }

            RefreshParamList();
            _isDirty = true;
            UpdateDirtyIndicator();
            ShowStatus(Strings.Settings_DefaultsRestored);
        }
    }
}
