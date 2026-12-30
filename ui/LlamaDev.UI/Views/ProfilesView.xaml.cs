using System.Windows;
using System.Windows.Controls;
using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Views;

public partial class ProfilesView : UserControl
{
    private ProfileStore _store = new();
    private string? _configPath;
    private string? _selectedProfileName;
    private bool _isEditing;

    public ProfilesView()
    {
        InitializeComponent();
        _configPath = ProfileService.GetDefaultPath();
        LoadProfiles();
    }

    private void LoadProfiles()
    {
        _store = ProfileService.Load(_configPath!);
        RefreshList();
        ClearDetail();
    }

    private void RefreshList()
    {
        ProfileList.ItemsSource = null;
        ProfileList.ItemsSource = _store.List().Select(p => p.Name).ToList();
    }

    private void ClearDetail()
    {
        _selectedProfileName = null;
        _isEditing = false;
        DetailPanel.IsEnabled = false;
        TxtName.Text = string.Empty;
        TxtLlamaCppPath.Text = string.Empty;
        TxtModelsDir.Text = string.Empty;
        TxtDefaultModel.Text = string.Empty;
        TxtUrl.Text = string.Empty;
        TxtPort.Text = string.Empty;
        TxtCtxSize.Text = string.Empty;
        TxtNGpuLayers.Text = string.Empty;
        TxtNThreads.Text = string.Empty;
        LblActive.Text = string.Empty;
        BtnDuplicate.IsEnabled = false;
        BtnDelete.IsEnabled = false;
        BtnSetActive.IsEnabled = false;
        BtnSave.IsEnabled = false;
        BtnCancel.IsEnabled = false;
        LblStatus.Text = string.Empty;
    }

    private void LoadDetail(ModelProfile profile)
    {
        _selectedProfileName = profile.Name;
        _isEditing = false; // reset stale flag from OnNew
        DetailPanel.IsEnabled = true;
        TxtName.Text = profile.Name;
        TxtLlamaCppPath.Text = profile.Backend.LlamaCppPath;
        TxtModelsDir.Text = profile.Backend.ModelsDir;
        TxtDefaultModel.Text = profile.Backend.DefaultModel;
        TxtUrl.Text = profile.Server.Url;
        TxtPort.Text = profile.Server.Port.ToString();
        TxtCtxSize.Text = profile.Inference.CtxSize.ToString();
        TxtNGpuLayers.Text = profile.Inference.NGpuLayers.ToString();
        TxtNThreads.Text = profile.Inference.NThreads.ToString();
        LblActive.Text = _store.Active == profile.Name ? "Yes" : "No";
        BtnDuplicate.IsEnabled = true;
        BtnDelete.IsEnabled = true;
        BtnSetActive.IsEnabled = _store.Active != profile.Name;
        // Allow editing existing profiles
        BtnSave.IsEnabled = true;
        BtnCancel.IsEnabled = true;
        LblStatus.Text = string.Empty;
    }

    private void OnSelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (ProfileList.SelectedItem is not string name) return;
        var profile = _store.Profiles.GetValueOrDefault(name);
        if (profile != null)
            LoadDetail(profile);
    }

    private void OnNew(object sender, RoutedEventArgs e)
    {
        _selectedProfileName = null;
        _isEditing = true;
        DetailPanel.IsEnabled = true;
        TxtName.Text = $"Profile {_store.Profiles.Count + 1}";
        TxtLlamaCppPath.Text = "llama.cpp";
        TxtModelsDir.Text = "models";
        TxtDefaultModel.Text = string.Empty;
        TxtUrl.Text = "http://localhost";
        TxtPort.Text = "8080";
        TxtCtxSize.Text = "4096";
        TxtNGpuLayers.Text = "0";
        TxtNThreads.Text = "4";
        LblActive.Text = "No";
        BtnDuplicate.IsEnabled = false;
        BtnDelete.IsEnabled = false;
        BtnSetActive.IsEnabled = false;
        BtnSave.IsEnabled = true;
        BtnCancel.IsEnabled = true;
        LblStatus.Text = string.Empty;
        TxtName.Focus();
        TxtName.SelectAll();
    }

    private void OnDuplicate(object sender, RoutedEventArgs e)
    {
        if (_selectedProfileName == null) return;
        var source = _store.Profiles.GetValueOrDefault(_selectedProfileName);
        if (source == null) return;

        var newName = _selectedProfileName + " (copy)";
        var clone = source.Clone();
        clone.Name = newName;

        if (!_store.Create(clone))
        {
            LblStatus.Text = $"Profile '{newName}' already exists.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }

        SaveStore();
        RefreshList();
        ProfileList.SelectedItem = newName;
        LblStatus.Text = $"Duplicated as '{newName}'.";
        LblStatus.Foreground = System.Windows.Media.Brushes.Green;
    }

    private void OnDelete(object sender, RoutedEventArgs e)
    {
        if (_selectedProfileName == null) return;
        var result = MessageBox.Show(
            $"Delete profile '{_selectedProfileName}'?",
            "Confirm Delete",
            MessageBoxButton.YesNo,
            MessageBoxImage.Warning);

        if (result != MessageBoxResult.Yes) return;

        _store.Remove(_selectedProfileName);
        SaveStore();
        RefreshList();
        ClearDetail();
        LblStatus.Text = "Profile deleted.";
        LblStatus.Foreground = System.Windows.Media.Brushes.Green;
    }

    private void OnSetActive(object sender, RoutedEventArgs e)
    {
        if (_selectedProfileName == null) return;
        if (!_store.SetActive(_selectedProfileName))
        {
            LblStatus.Text = "Failed to set active.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }

        SaveStore();
        LblActive.Text = "Yes";
        BtnSetActive.IsEnabled = false;
        LblStatus.Text = $"'{_selectedProfileName}' is now active.";
        LblStatus.Foreground = System.Windows.Media.Brushes.Green;
    }

    private void OnSave(object sender, RoutedEventArgs e)
    {
        if (!int.TryParse(TxtPort.Text, out var port) || port <= 0 || port > 65535)
        {
            LblStatus.Text = "Port must be between 1 and 65535.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }
        if (!int.TryParse(TxtCtxSize.Text, out var ctxSize) || ctxSize <= 0)
        {
            LblStatus.Text = "Context size must be a positive integer.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }
        if (!int.TryParse(TxtNGpuLayers.Text, out var gpuLayers) || gpuLayers < 0)
        {
            LblStatus.Text = "GPU layers must be a non-negative integer.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }
        if (!int.TryParse(TxtNThreads.Text, out var threads) || threads <= 0)
        {
            LblStatus.Text = "Threads must be a positive integer.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }
        // Validate name charset (TOML section injection guard)
        if (!ProfileService.IsValidProfileName(TxtName.Text.Trim()))
        {
            LblStatus.Text = "Profile name must be 1-64 chars: letters, digits, space, '-', '_'.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }
        // Validate backend path is not empty
        if (string.IsNullOrWhiteSpace(TxtLlamaCppPath.Text))
        {
            LblStatus.Text = "llama.cpp path cannot be empty.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }

        var profile = new ModelProfile
        {
            Name = TxtName.Text.Trim(),
            Backend = new BackendConfig
            {
                LlamaCppPath = TxtLlamaCppPath.Text.Trim(),
                ModelsDir = TxtModelsDir.Text.Trim(),
                DefaultModel = TxtDefaultModel.Text.Trim()
            },
            Server = new ServerConfig
            {
                Url = TxtUrl.Text,
                Port = port
            },
            Inference = new InferenceConfig
            {
                CtxSize = ctxSize,
                NGpuLayers = gpuLayers,
                NThreads = threads
            }
        };

        bool ok;
        if (_isEditing)
            ok = _store.Create(profile);
        else
            ok = _store.Edit(_selectedProfileName!, profile);

        if (!ok)
        {
            LblStatus.Text = $"Profile '{profile.Name}' already exists or original not found.";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
            return;
        }

        SaveStore();
        _isEditing = false;
        RefreshList();
        ProfileList.SelectedItem = profile.Name;
        LblStatus.Text = "Saved.";
        LblStatus.Foreground = System.Windows.Media.Brushes.Green;
    }

    private void OnCancel(object sender, RoutedEventArgs e)
    {
        _isEditing = false;
        if (_selectedProfileName != null)
        {
            var profile = _store.Profiles.GetValueOrDefault(_selectedProfileName);
            if (profile != null)
            {
                LoadDetail(profile);
                return;
            }
        }
        ClearDetail();
    }

    private void SaveStore()
    {
        try
        {
            ProfileService.Save(_store, _configPath!);
        }
        catch (Exception ex)
        {
            LblStatus.Text = $"Save failed: {ex.Message}";
            LblStatus.Foreground = System.Windows.Media.Brushes.Red;
        }
    }
}
