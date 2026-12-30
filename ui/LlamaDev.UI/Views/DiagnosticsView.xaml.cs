using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public partial class DiagnosticsView : UserControl
{
    public DiagnosticsView()
    {
        InitializeComponent();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += RefreshLocalization;
        RefreshLocalization();
        _ = LoadInfoAsync();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged -= RefreshLocalization;
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Diagnostics_Title;
        TxtSubtitle.Text = Strings.Diagnostics_Subtitle;
        TxtLabelProcessor.Text = Strings.Diagnostics_Processor;
        TxtLabelArch.Text = Strings.Diagnostics_Architecture;
        TxtLabelCores.Text = Strings.Diagnostics_Cores;
        TxtLabelThreads.Text = Strings.Diagnostics_Threads;
        TxtLabelTotalRam.Text = Strings.Diagnostics_TotalRam;
        TxtLabelAvailRam.Text = Strings.Diagnostics_AvailableRam;
        TxtLabelGpuName.Text = Strings.Diagnostics_GpuName;
        TxtLabelManufacturer.Text = Strings.Diagnostics_Manufacturer;
        TxtLabelVram.Text = Strings.Diagnostics_VRAM;
        TxtLabelDriver.Text = Strings.Diagnostics_DriverVersion;
        TxtLabelCuda.Text = Strings.Diagnostics_Cuda;
        TxtLabelDirectX.Text = Strings.Diagnostics_Directx;
        TxtLabelOpenCl.Text = Strings.Diagnostics_OpenCl;
        TxtLabelDisk.Text = Strings.Diagnostics_Disk;
        TxtLabelOs.Text = Strings.Diagnostics_OsLabel;
        TxtLabelOsArch.Text = Strings.Diagnostics_OsArchLabel;
        TxtLabelOsVersion.Text = Strings.Diagnostics_OsVersionLabel;
        TxtLabelDotNet.Text = Strings.Diagnostics_DotNetRuntime;
        TxtLabelBackend.Text = Strings.Diagnostics_Backend;
        TxtLabelActiveModel.Text = Strings.Diagnostics_ActiveModel;
        TxtLabelLlamadevVersion.Text = Strings.Diagnostics_LlamadevVersion;
        TxtLabelCollectedAt.Text = Strings.Diagnostics_CollectedAt;
        TxtLabelValidation.Text = Strings.Diagnostics_Validation;
    }

    private async Task LoadInfoAsync()
    {
        try
        {
            // Collect hardware on background thread — Collect() runs multiple wmic processes
            var profile = await System.Threading.Tasks.Task.Run(() => HardwareProfiler.Collect());

            TxtCpuName.Text = profile.CpuName;
        TxtCpuArch.Text = profile.CpuArchitecture;
        TxtCpuCores.Text = profile.CpuCores.ToString();
        TxtCpuThreads.Text = profile.CpuThreads.ToString();

        TxtRamTotal.Text = profile.RamTotal;
        TxtRamAvailable.Text = profile.RamAvailable;

        TxtGpuName.Text = profile.GpuName;
        TxtGpuManufacturer.Text = profile.GpuManufacturer;
        TxtGpuVram.Text = profile.GpuVram;
        TxtGpuDriver.Text = profile.GpuDriver;
        TxtCuda.Text = profile.CudaAvailable;
        TxtDirectX.Text = profile.DirectXVersion;
        TxtOpenCl.Text = profile.OpenClAvailable;

        TxtOsName.Text = profile.OsName;
        TxtOsArch.Text = profile.OsArchitecture;
        TxtOsVersion.Text = profile.OsVersion;
        TxtDotNet.Text = profile.DotNetVersion;

        TxtDiskFree.Text = profile.DiskFree;
        TxtDiskTotal.Text = profile.DiskTotal;

        TxtVersion.Text = profile.LlamaDevVersion;
        TxtCollectedAt.Text = profile.CollectedAt;

        var config = App.ConfigService.Load();
        TxtBackend.Text = string.IsNullOrEmpty(config.BackendPath) ? Strings.Diagnostics_NotConfigured : config.BackendPath;
        TxtModel.Text = string.IsNullOrEmpty(config.DefaultModel) ? Strings.Diagnostics_NoneSelected : System.IO.Path.GetFileNameWithoutExtension(config.DefaultModel);

        var checks = await LlamaCppValidator.ValidateAsync(config);
        ValidationItems.ItemsSource = checks;
        }
        catch (Exception)
        {
            // Keep previous UI state on error
        }
    }
}
