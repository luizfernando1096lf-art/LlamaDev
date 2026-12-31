using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using LlamaDev.UI.Core.Helpers;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public class GgufModel
{
    public string Name { get; set; } = "";
    public string FileName { get; set; } = "";
    public string FullPath { get; set; } = "";
    public string Architecture { get; set; } = "";
    public string Quantization { get; set; } = "";
    public long SizeBytes { get; set; }
    public string SizeDisplay { get; set; } = "";
    public DateTime Modified { get; set; }
    public string ModifiedDisplay { get; set; } = "";
    public bool IsDefault { get; set; }
    public Visibility IsDefaultVisibility { get; set; } = Visibility.Collapsed;
}

public enum CompatLevel
{
    Compatible,
    Partial,
    Incompatible
}

public class CompatCheck
{
    public string Label { get; set; } = "";
    public CompatLevel Level { get; set; }
    public string Status { get; set; } = "";
    public string Description { get; set; } = "";
}

public class CompatResult
{
    public CompatLevel Overall { get; set; }
    public string Summary { get; set; } = "";
    public List<CompatCheck> Checks { get; set; } = new();
}

public partial class ModelsView : UserControl
{
    private readonly List<GgufModel> _allModels = new();
    private List<GgufModel> _filteredModels = new();
    private string _searchText = "";
    private string? _computedHash;
    private string? _lastSelectedPath;
    private string _modelsFolder = "";
    private FileSystemWatcher? _watcher;
    private System.Threading.Timer? _refreshTimer;
    private int _loadVersion;

    private static readonly HashSet<string> SupportedArchitectures = new(StringComparer.OrdinalIgnoreCase)
    {
        "LLaMA", "Mistral", "Phi", "Gemma", "Qwen", "CodeLLaMA",
        "DeepSeek", "Yi", "Vicuna", "Orca", "Starling", "OpenChat",
        "Dolphin", "Solar", "Neural"
    };

    private static readonly HashSet<string> SupportedQuantizations = new(StringComparer.OrdinalIgnoreCase)
    {
        "Q2_K", "Q3_K_S", "Q3_K_M", "Q3_K_L",
        "Q4_0", "Q4_K_S", "Q4_K_M",
        "Q5_0", "Q5_K_S", "Q5_K_M",
        "Q6_K", "Q8_0", "F16", "F32",
        "IQ1", "IQ2", "IQ3", "IQ4"
    };

    public ModelsView()
    {
        InitializeComponent();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += RefreshLocalization;
        RefreshLocalization();

        var config = App.ConfigService.Load();
        if (_allModels.Count == 0)
        {
            LoadModels();
        }
        else if (_modelsFolder != config.ModelsFolder)
        {
            _modelsFolder = config.ModelsFolder;
            LoadModels();
        }
        else if (_watcher == null)
        {
            StartWatcher(_modelsFolder);
        }
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _loadVersion++;
        StopWatcher();
        Strings.LanguageChanged -= RefreshLocalization;
    }

    private void LoadModels()
    {
        _ = LoadModelsAsync();
    }

    private async Task LoadModelsAsync()
    {
        var version = ++_loadVersion;
        var config = App.ConfigService.Load();

        if (string.IsNullOrEmpty(config.ModelsFolder) || !Directory.Exists(config.ModelsFolder))
        {
            StopWatcher();
            EmptyState.Visibility = Visibility.Collapsed;
            NoFolderState.Visibility = Visibility.Visible;
            ModelList.Visibility = Visibility.Collapsed;
            TxtModelCount.Text = string.Format(Strings.Models_ModelCount, 0);
            return;
        }

        EmptyState.Visibility = Visibility.Collapsed;
        NoFolderState.Visibility = Visibility.Collapsed;
        LoadingState.Visibility = Visibility.Visible;

        var folder = config.ModelsFolder;
        var defaultModel = config.DefaultModel;
        _allModels.Clear();
        _computedHash = null;
        _lastSelectedPath = null;

        List<GgufModel> scanned;
        try
        {
            scanned = await Task.Run(() => ScanModels(folder, defaultModel));
        }
        catch (Exception ex)
        {
            App.LogService.Log(LogCategory.UI, $"Failed to scan models: {ex.Message}");
            scanned = new List<GgufModel>();
        }

        if (version != _loadVersion) return;

        _allModels.Clear();
        _allModels.AddRange(scanned);
        _modelsFolder = folder;
        LoadingState.Visibility = Visibility.Collapsed;
        ApplyFilter();
        StartWatcher(_modelsFolder);
    }

    private static List<GgufModel> ScanModels(string folder, string defaultModel)
    {
        var models = new List<GgufModel>();
        var files = Directory.GetFiles(folder, "*.gguf", SearchOption.AllDirectories);

        foreach (var file in files)
        {
            var info = new FileInfo(file);
            var name = Path.GetFileNameWithoutExtension(file);
            var isDefault = file.Equals(defaultModel, StringComparison.OrdinalIgnoreCase);

            models.Add(new GgufModel
            {
                Name = name,
                FileName = Path.GetFileName(file),
                FullPath = file,
                Architecture = ExtractArchitecture(name),
                Quantization = ExtractQuantization(name),
                SizeBytes = info.Length,
                SizeDisplay = AppHelpers.FormatFileSize(info.Length),
                Modified = info.LastWriteTime,
                ModifiedDisplay = info.LastWriteTime.ToString("MMM dd, yyyy"),
                IsDefault = isDefault,
                IsDefaultVisibility = isDefault ? Visibility.Visible : Visibility.Collapsed
            });
        }

        models.Sort((a, b) => b.Modified.CompareTo(a.Modified));
        return models;
    }

    private static string ExtractArchitecture(string filename)
    {
        var lower = filename.ToLowerInvariant();
        if (lower.Contains("codellama")) return "CodeLLaMA";
        if (lower.Contains("llama")) return "LLaMA";
        if (lower.Contains("mistral")) return "Mistral";
        if (lower.Contains("phi")) return "Phi";
        if (lower.Contains("gemma")) return "Gemma";
        if (lower.Contains("qwen")) return "Qwen";
        if (lower.Contains("deepseek")) return "DeepSeek";
        if (lower.Contains("yi")) return "Yi";
        if (lower.Contains("neural")) return "Neural";
        if (lower.Contains("openchat")) return "OpenChat";
        if (lower.Contains("vicuna")) return "Vicuna";
        if (lower.Contains("orca")) return "Orca";
        if (lower.Contains("starling")) return "Starling";
        if (lower.Contains("dolphin")) return "Dolphin";
        if (lower.Contains("solar")) return "Solar";
        if (lower.Contains("mini")) return "Mini";
        if (lower.Contains("tiny")) return "Tiny";
        if (lower.Contains("base")) return "Base";
        if (lower.Contains("small")) return "Small";
        if (lower.Contains("medium")) return "Medium";
        if (lower.Contains("large")) return "Large";
        if (lower.Contains("xl")) return "XL";
        return "Unknown";
    }

    private static string ExtractQuantization(string filename)
    {
        var lower = filename.ToLowerInvariant();
        if (lower.Contains("iq4_xs")) return "IQ4_XS";
        if (lower.Contains("iq4_nl")) return "IQ4_NL";
        if (lower.Contains("iq3_xxs")) return "IQ3_XXS";
        if (lower.Contains("iq3_xs")) return "IQ3_XS";
        if (lower.Contains("iq3_s")) return "IQ3_S";
        if (lower.Contains("iq3")) return "IQ3";
        if (lower.Contains("iq2_xxs")) return "IQ2_XXS";
        if (lower.Contains("iq2_xs")) return "IQ2_XS";
        if (lower.Contains("iq2_s")) return "IQ2_S";
        if (lower.Contains("iq2")) return "IQ2";
        if (lower.Contains("iq1")) return "IQ1";
        if (lower.Contains("q2_k")) return "Q2_K";
        if (lower.Contains("q3_k_s")) return "Q3_K_S";
        if (lower.Contains("q3_k_m")) return "Q3_K_M";
        if (lower.Contains("q3_k_l")) return "Q3_K_L";
        if (lower.Contains("q4_0")) return "Q4_0";
        if (lower.Contains("q4_k_s")) return "Q4_K_S";
        if (lower.Contains("q4_k_m")) return "Q4_K_M";
        if (lower.Contains("q5_0")) return "Q5_0";
        if (lower.Contains("q5_k_s")) return "Q5_K_S";
        if (lower.Contains("q5_k_m")) return "Q5_K_M";
        if (lower.Contains("q6_k")) return "Q6_K";
        if (lower.Contains("q8_0")) return "Q8_0";
        if (lower.Contains("f16")) return "F16";
        if (lower.Contains("f32")) return "F32";
        return "Unknown";
    }

    private string FormatSizeBytes(long bytes)
    {
        return bytes.ToString("N0") + " bytes";
    }

    private void StartWatcher(string? folder)
    {
        StopWatcher();

        if (string.IsNullOrEmpty(folder) || !Directory.Exists(folder)) return;

        try
        {
            _watcher = new FileSystemWatcher(folder, "*.gguf")
            {
                IncludeSubdirectories = true,
                NotifyFilter = NotifyFilters.FileName | NotifyFilters.CreationTime | NotifyFilters.LastWrite | NotifyFilters.Size
            };

            _watcher.Created += OnFolderChanged;
            _watcher.Deleted += OnFolderChanged;
            _watcher.Renamed += OnFolderChanged;
            _watcher.Changed += OnFolderChanged;
            _watcher.EnableRaisingEvents = true;
        }
        catch (Exception ex)
        {
            App.LogService.Log(LogCategory.UI, $"Failed to start model watcher: {ex.Message}");
        }
    }

    private void StopWatcher()
    {
        if (_watcher != null)
        {
            _watcher.EnableRaisingEvents = false;
            _watcher.Created -= OnFolderChanged;
            _watcher.Deleted -= OnFolderChanged;
            _watcher.Renamed -= OnFolderChanged;
            _watcher.Changed -= OnFolderChanged;
            _watcher.Dispose();
            _watcher = null;
        }

        var timer = System.Threading.Interlocked.Exchange(ref _refreshTimer, null);
        timer?.Dispose();
    }

    private void OnFolderChanged(object sender, FileSystemEventArgs e)
    {
        var newTimer = new System.Threading.Timer(_ =>
        {
            Dispatcher.BeginInvoke(new Action(() => LoadModels()));
        }, null, 500, System.Threading.Timeout.Infinite);
        var old = System.Threading.Interlocked.Exchange(ref _refreshTimer, newTimer);
        old?.Dispose();
    }

    private void ApplyFilter()
    {
        if (string.IsNullOrWhiteSpace(_searchText))
        {
            _filteredModels = _allModels.ToList();
        }
        else
        {
            var search = _searchText.ToLowerInvariant();
            _filteredModels = _allModels.Where(m =>
                m.Name.ToLowerInvariant().Contains(search) ||
                m.Architecture.ToLowerInvariant().Contains(search) ||
                m.Quantization.ToLowerInvariant().Contains(search) ||
                m.FileName.ToLowerInvariant().Contains(search)
            ).ToList();
        }

        ModelList.ItemsSource = _filteredModels;
        TxtModelCount.Text = string.Format(Strings.Models_ModelCount, _filteredModels.Count);

        var hasModels = _allModels.Count > 0;
        EmptyState.Visibility = hasModels ? Visibility.Collapsed : Visibility.Visible;
        ModelList.Visibility = hasModels ? Visibility.Visible : Visibility.Collapsed;

        var selected = ModelList.SelectedItem as GgufModel;
        UpdateButtons(selected);
    }

    private void UpdateButtons(GgufModel? selected)
    {
        BtnSetDefault.IsEnabled = selected != null && !selected.IsDefault;
        BtnRemove.IsEnabled = selected != null;
        TxtSelectedInfo.Text = selected != null
            ? string.Format(Strings.Models_SelectedFormat, selected.Name, selected.SizeDisplay)
            : Strings.Models_SelectToManage;
    }

    private CompatResult CheckCompatibility(GgufModel model)
    {
        var result = new CompatResult();
        var config = App.ConfigService.Load();
        var scores = new List<CompatLevel>();

        // Backend check
        var backendCheck = new CompatCheck { Label = "Backend" };
        var backendExists = !string.IsNullOrEmpty(config.BackendPath) && File.Exists(config.BackendPath);

        if (backendExists)
        {
            var backendName = Path.GetFileNameWithoutExtension(config.BackendPath).ToLowerInvariant();
            if (backendName.Contains("llama-server") || backendName.Contains("llama-cli") ||
                backendName.Contains("server") || backendName.Contains("llama"))
            {
                backendCheck.Level = CompatLevel.Compatible;
                backendCheck.Status = Strings.Models_CompatCompatible;
                backendCheck.Description = string.Format(Strings.Models_CompatBackendFound, Path.GetFileName(config.BackendPath));
            }
            else
            {
                backendCheck.Level = CompatLevel.Partial;
                backendCheck.Status = Strings.Models_CompatPartiallyCompatible;
                backendCheck.Description = string.Format(Strings.Models_CompatBackendPartial, Path.GetFileName(config.BackendPath));
            }
        }
        else
        {
            backendCheck.Level = CompatLevel.Partial;
            backendCheck.Status = Strings.Models_CompatUnknown;
            backendCheck.Description = Strings.Models_CompatBackendNotConfigured;
        }
        scores.Add(backendCheck.Level);
        result.Checks.Add(backendCheck);

        // Format check
        var formatCheck = new CompatCheck { Label = "Format" };
        var ext = Path.GetExtension(model.FileName).ToLowerInvariant();

        if (ext == ".gguf")
        {
            formatCheck.Level = CompatLevel.Compatible;
            formatCheck.Status = Strings.Models_CompatCompatible;
            formatCheck.Description = Strings.Models_CompatFormatNative;
        }
        else
        {
            formatCheck.Level = CompatLevel.Incompatible;
            formatCheck.Status = Strings.Models_CompatIncompatible;
            formatCheck.Description = string.Format(Strings.Models_CompatFormatUnsupported, ext);
        }
        scores.Add(formatCheck.Level);
        result.Checks.Add(formatCheck);

        // Architecture check
        var archCheck = new CompatCheck { Label = "Architecture" };
        if (model.Architecture == "Unknown")
        {
            archCheck.Level = CompatLevel.Partial;
            archCheck.Status = Strings.Models_CompatUnknown;
            archCheck.Description = Strings.Models_CompatArchUnknown;
        }
        else if (SupportedArchitectures.Contains(model.Architecture))
        {
            archCheck.Level = CompatLevel.Compatible;
            archCheck.Status = Strings.Models_CompatCompatible;
            archCheck.Description = string.Format(Strings.Models_CompatArchSupported, model.Architecture);
        }
        else
        {
            archCheck.Level = CompatLevel.Partial;
            archCheck.Status = Strings.Models_CompatPartialSupport;
            archCheck.Description = string.Format(Strings.Models_CompatArchPartial, model.Architecture);
        }
        scores.Add(archCheck.Level);
        result.Checks.Add(archCheck);

        // Version check (quantization as proxy for generation)
        var versionCheck = new CompatCheck { Label = "Version" };
        if (model.Quantization == "Unknown")
        {
            versionCheck.Level = CompatLevel.Partial;
            versionCheck.Status = Strings.Models_CompatUnknown;
            versionCheck.Description = Strings.Models_CompatQuantUnknown;
        }
        else if (SupportedQuantizations.Contains(model.Quantization))
        {
            versionCheck.Level = CompatLevel.Compatible;
            versionCheck.Status = Strings.Models_CompatCompatible;
            versionCheck.Description = string.Format(Strings.Models_CompatQuantSupported, model.Quantization);
        }
        else
        {
            versionCheck.Level = CompatLevel.Partial;
            versionCheck.Status = Strings.Models_CompatPartialSupport;
            versionCheck.Description = string.Format(Strings.Models_CompatQuantPartial, model.Quantization);
        }
        scores.Add(versionCheck.Level);
        result.Checks.Add(versionCheck);

        // Overall score
        if (scores.All(s => s == CompatLevel.Compatible))
        {
            result.Overall = CompatLevel.Compatible;
            result.Summary = Strings.Models_CompatSummaryGood;
        }
        else if (scores.Any(s => s == CompatLevel.Incompatible))
        {
            result.Overall = CompatLevel.Incompatible;
            result.Summary = Strings.Models_CompatSummaryBad;
        }
        else
        {
            result.Overall = CompatLevel.Partial;
            result.Summary = Strings.Models_CompatSummaryPartial;
        }

        return result;
    }

    private void ShowDetails(GgufModel? model)
    {
        if (model == null)
        {
            DetailsPanel.Visibility = Visibility.Collapsed;
            NoSelectionPanel.Visibility = Visibility.Visible;
            return;
        }

        NoSelectionPanel.Visibility = Visibility.Collapsed;
        DetailsPanel.Visibility = Visibility.Visible;

        if (model.FullPath != _lastSelectedPath)
        {
            _computedHash = null;
            _lastSelectedPath = model.FullPath;
        }

        DetailName.Text = model.Name;
        DetailFile.Text = model.FileName;
        DetailSize.Text = model.SizeDisplay;
        DetailSizeBytes.Text = FormatSizeBytes(model.SizeBytes);
        DetailArch.Text = model.Architecture;
        DetailQuant.Text = model.Quantization;
        DetailContext.Text = Strings.Models_NotAvailable;
        DetailBackend.Text = "llama.cpp";
        DetailPath.Text = model.FullPath;

        if (!string.IsNullOrEmpty(_computedHash))
        {
            DetailHash.Text = _computedHash;
            DetailHash.Foreground = (System.Windows.Media.Brush)FindResource("SecondaryForeground");
            DetailHash.Cursor = Cursors.Arrow;
        }
        else
        {
            DetailHash.Text = Strings.Models_ClickToCompute;
            DetailHash.Foreground = (System.Windows.Media.Brush)FindResource("AccentBrush");
            DetailHash.Cursor = Cursors.Hand;
            DetailHash.InputBindings.Clear();
        }

        if (model.IsDefault)
        {
            DetailDefaultBadge.Visibility = Visibility.Visible;
        }
        else
        {
            DetailDefaultBadge.Visibility = Visibility.Collapsed;
        }

        // Compatibility
        var compat = CheckCompatibility(model);
        CompatSection.Visibility = Visibility.Visible;

        // Overall
        switch (compat.Overall)
        {
            case CompatLevel.Compatible:
                CompatIcon.Text = "\uE73E";
                CompatIcon.Foreground = (System.Windows.Media.Brush)FindResource("SuccessBrush");
                CompatOverall.Background = (System.Windows.Media.Brush)FindResource("SuccessLight");
                CompatStatus.Text = Strings.Models_CompatCompatible;
                CompatStatus.Foreground = (System.Windows.Media.Brush)FindResource("SuccessBrush");
                break;
            case CompatLevel.Partial:
                CompatIcon.Text = "\uE7BA";
                CompatIcon.Foreground = (System.Windows.Media.Brush)FindResource("WarningBrush");
                CompatOverall.Background = (System.Windows.Media.Brush)FindResource("WarningLight");
                CompatStatus.Text = Strings.Models_CompatPartiallyCompatible;
                CompatStatus.Foreground = (System.Windows.Media.Brush)FindResource("WarningBrush");
                break;
            case CompatLevel.Incompatible:
                CompatIcon.Text = "\uEA39";
                CompatIcon.Foreground = (System.Windows.Media.Brush)FindResource("ErrorBrush");
                CompatOverall.Background = (System.Windows.Media.Brush)FindResource("ErrorLight");
                CompatStatus.Text = Strings.Models_CompatIncompatible;
                CompatStatus.Foreground = (System.Windows.Media.Brush)FindResource("ErrorBrush");
                break;
        }
        CompatSummary.Text = compat.Summary;

        // Individual checks
        foreach (var check in compat.Checks)
        {
            switch (check.Label)
            {
                case "Backend":
                    SetCheckVisuals(CompatBackend, CompatBackendDesc, check);
                    break;
                case "Format":
                    SetCheckVisuals(CompatFormat, CompatFormatDesc, check);
                    break;
                case "Architecture":
                    SetCheckVisuals(CompatArch, CompatArchDesc, check);
                    break;
                case "Version":
                    SetCheckVisuals(CompatVersion, CompatVersionDesc, check);
                    break;
            }
        }
    }

    private void SetCheckVisuals(TextBlock statusText, TextBlock descText, CompatCheck check)
    {
        statusText.Text = check.Status;
        descText.Text = check.Description;

        switch (check.Level)
        {
            case CompatLevel.Compatible:
                statusText.Foreground = (System.Windows.Media.Brush)FindResource("SuccessBrush");
                break;
            case CompatLevel.Partial:
                statusText.Foreground = (System.Windows.Media.Brush)FindResource("WarningBrush");
                break;
            case CompatLevel.Incompatible:
                statusText.Foreground = (System.Windows.Media.Brush)FindResource("ErrorBrush");
                break;
        }
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Models_Title;
        TxtSubtitle.Text = Strings.Models_Subtitle;
        TxtAddModelLabel.Text = Strings.Models_AddModel;
        TxtEmptyTitle.Text = Strings.Models_NoModelsFound;
        TxtEmptyHint.Text = Strings.Models_NoModelsMessage;
        TxtHowToAdd.Text = Strings.Models_HowToAdd;
        RunStep1.Text = Strings.Models_Step1Download;
        RunStep2.Text = Strings.Models_Step2Place;
        RunStep3.Text = Strings.Models_Step3Refresh;
        TxtNoFolderTitle.Text = Strings.Models_NoFolderConfigured;
        TxtNoFolderHint.Text = Strings.Models_NoFolderMessage;
        TxtOpenSettingsLabel.Text = Strings.Models_OpenSettings;
        ColName.Header = Strings.Models_ColumnName;
        ColArch.Header = Strings.Models_ColumnArchitecture;
        ColQuant.Header = Strings.Models_ColumnQuant;
        ColSize.Header = Strings.Models_ColumnSize;
        ColModified.Header = Strings.Models_ColumnModified;
        TxtScanning.Text = Strings.Models_ScanningForModels;
        TxtDetailsTitle.Text = Strings.Models_ModelDetails;
        LblDetailName.Text = Strings.Models_ColumnName;
        TxtDetailNameDesc.Text = Strings.Models_DetailNameDesc;
        LblDetailFile.Text = "File";
        TxtDetailFileDesc.Text = Strings.Models_DetailFileDesc;
        LblDetailSize.Text = Strings.Models_ColumnSize;
        TxtDetailSizeDesc.Text = Strings.Models_DetailSizeDesc;
        LblDetailArch.Text = Strings.Models_ColumnArchitecture;
        TxtDetailArchDesc.Text = Strings.Models_DetailArchDesc;
        LblDetailQuant.Text = Strings.Models_ColumnQuant;
        TxtDetailQuantDesc.Text = Strings.Models_DetailQuantDesc;
        LblDetailContext.Text = "Max Context";
        TxtDetailContextDesc.Text = Strings.Models_DetailContextDesc;
        LblDetailBackend.Text = "Backend";
        TxtDetailBackendDesc.Text = Strings.Models_DetailBackendDesc;
        LblDetailLocation.Text = "Location";
        TxtDetailLocationDesc.Text = Strings.Models_DetailLocationDesc;
        LblDetailHash.Text = "Hash (SHA-256)";
        TxtDetailHashDesc.Text = Strings.Models_DetailHashDesc;
        TxtCompatTitle.Text = Strings.Models_Compatibility;
        TxtCompatBackendLabel.Text = Strings.Models_BackendLabel;
        TxtCompatFormatLabel.Text = Strings.Models_FormatLabel;
        TxtCompatArchLabel.Text = Strings.Models_ArchLabel;
        TxtCompatVersionLabel.Text = Strings.Models_VersionLabel;
        TxtDefaultBadge.Text = Strings.Models_DefaultModelTooltip;
        TxtSelectModel.Text = Strings.Models_SelectModel;
        TxtClickToView.Text = Strings.Models_ClickToView;
        TxtSetDefaultLabel.Text = Strings.Models_SetDefault;
        TxtOpenFolderLabel.Text = Strings.Models_OpenFolder;
        TxtRemoveLabel.Text = Strings.Models_Remove;
    }

    private void OnSearchChanged(object sender, TextChangedEventArgs e)
    {
        _searchText = TxtSearch.Text;
        ApplyFilter();
    }

    private void OnRefresh(object sender, RoutedEventArgs e)
    {
        LoadModels();
    }

    private void OnAddModel(object sender, RoutedEventArgs e)
    {
        var config = App.ConfigService.Load();

        if (string.IsNullOrEmpty(config.ModelsFolder) || !Directory.Exists(config.ModelsFolder))
        {
            MessageBox.Show(Strings.Models_FolderNotConfigured,
                Strings.Models_AddModel, MessageBoxButton.OK, MessageBoxImage.Warning);
            return;
        }

        var dialog = new Microsoft.Win32.OpenFileDialog
        {
            Title = Strings.Models_SelectGGUFFile,
            Filter = Strings.Models_GGUFFilter,
            InitialDirectory = config.ModelsFolder,
            Multiselect = false
        };

        if (dialog.ShowDialog() == true)
        {
            try
            {
                var destPath = Path.Combine(config.ModelsFolder, Path.GetFileName(dialog.FileName));

                if (File.Exists(destPath))
                {
                    var result = MessageBox.Show(
                        string.Format(Strings.Models_ModelExists, Path.GetFileName(dialog.FileName)),
                        Strings.Models_ModelExistsTitle,
                        MessageBoxButton.YesNo, MessageBoxImage.Warning);

                    if (result != MessageBoxResult.Yes) return;
                }

                File.Copy(dialog.FileName, destPath, true);
                App.LogService.Log(LogCategory.UI, $"Model added: {Path.GetFileName(dialog.FileName)}");
                LoadModels();
            }
            catch (Exception ex)
            {
                MessageBox.Show(string.Format(Strings.Models_FailedToAdd, ex.Message),
                    Strings.Common_Error, MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }
    }

    private void OnRemove(object sender, RoutedEventArgs e)
    {
        if (ModelList.SelectedItem is not GgufModel selected) return;

        var result = MessageBox.Show(
            string.Format(Strings.Models_RemoveConfirm, selected.FileName),
            Strings.Models_RemoveTitle,
            MessageBoxButton.YesNo, MessageBoxImage.Warning);

        if (result != MessageBoxResult.Yes) return;

        try
        {
            var config = App.ConfigService.Load();
            if (selected.FullPath.Equals(config.DefaultModel, StringComparison.OrdinalIgnoreCase))
            {
                config.DefaultModel = "";
                App.ConfigService.Save(config);
            }

            File.Delete(selected.FullPath);
            App.LogService.Log(LogCategory.UI, $"Model removed: {selected.FileName}");
            ShowDetails(null);
            LoadModels();
        }
        catch (Exception ex)
        {
            MessageBox.Show(string.Format(Strings.Models_FailedToRemove, ex.Message),
                Strings.Common_Error, MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private void OnSetDefault(object sender, RoutedEventArgs e)
    {
        if (ModelList.SelectedItem is not GgufModel selected) return;

        var config = App.ConfigService.Load();
        config.DefaultModel = selected.FullPath;
        App.ConfigService.Save(config);

        App.LogService.Log(LogCategory.UI, $"Default model set: {selected.FileName}");
        LoadModels();

        var newModel = _allModels.FirstOrDefault(m => m.FullPath == selected.FullPath);
        if (newModel != null)
        {
            ModelList.SelectedItem = newModel;
            ShowDetails(newModel);
        }

        MessageBox.Show(string.Format(Strings.Models_DefaultSetTitle, selected.Name),
            Strings.Models_DefaultSetTitleTitle, MessageBoxButton.OK, MessageBoxImage.Information);
    }

    private void OnOpenFolder(object sender, RoutedEventArgs e)
    {
        var config = App.ConfigService.Load();

        if (string.IsNullOrEmpty(config.ModelsFolder) || !Directory.Exists(config.ModelsFolder))
        {
            MessageBox.Show(Strings.Models_FolderNotConfigured,
                Strings.Models_OpenFolderTitle, MessageBoxButton.OK, MessageBoxImage.Warning);
            return;
        }

        try
        {
            Process.Start(new ProcessStartInfo
            {
                FileName = config.ModelsFolder,
                UseShellExecute = true,
                Verb = "open"
            });
        }
        catch (Exception ex)
        {
            MessageBox.Show(string.Format(Strings.Models_FailedToOpenFolder, ex.Message),
                Strings.Common_Error, MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    private void OnOpenSettings(object sender, RoutedEventArgs e)
    {
        var mainWindow = Window.GetWindow(this) as MainWindow;
        mainWindow?.NavigateTo("Settings");
    }

    private void ModelList_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        var selected = ModelList.SelectedItem as GgufModel;
        UpdateButtons(selected);
        ShowDetails(selected);
    }

    private async void OnHashClick(object sender, MouseButtonEventArgs e)
    {
        if (ModelList.SelectedItem is not GgufModel selected) return;
        if (_computedHash != null) return;

        DetailHash.Text = Strings.Models_Computing;
        DetailHash.Foreground = (System.Windows.Media.Brush)FindResource("MutedForeground");
        DetailHash.Cursor = Cursors.Wait;

        try
        {
            var hash = await ComputeSha256Async(selected.FullPath);
            _computedHash = hash;
            DetailHash.Text = hash;
            DetailHash.Foreground = (System.Windows.Media.Brush)FindResource("SecondaryForeground");
            DetailHash.Cursor = Cursors.Arrow;
        }
        catch (Exception ex)
        {
            DetailHash.Text = string.Format(Strings.Models_FailedToComputeHash, ex.Message);
            DetailHash.Foreground = (System.Windows.Media.Brush)FindResource("ErrorBrush");
            DetailHash.Cursor = Cursors.Arrow;
        }
    }

    private static async Task<string> ComputeSha256Async(string filePath)
    {
        using var cts = new System.Threading.CancellationTokenSource(TimeSpan.FromMinutes(5));
        return await Task.Run(() =>
        {
            using var sha256 = SHA256.Create();
            using var stream = new FileStream(filePath, FileMode.Open, FileAccess.Read, FileShare.Read, 1 << 16, FileOptions.SequentialScan);
            var hashBytes = sha256.ComputeHash(stream);
            cts.Token.ThrowIfCancellationRequested();
            return BitConverter.ToString(hashBytes).Replace("-", "").ToLowerInvariant();
        }, cts.Token);
    }
}
