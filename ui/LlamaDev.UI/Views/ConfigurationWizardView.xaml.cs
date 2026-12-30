using System.IO;
using System.Windows;
using System.Windows.Controls;
using LlamaDev.UI.Core.Services;
using Microsoft.Win32;

namespace LlamaDev.UI.Views;

public partial class ConfigurationWizardView : UserControl
{
    private readonly ConfigService _configService;
    private int _currentStep = 1;
    public event EventHandler? Completed;

    public ConfigurationWizardView(ConfigService configService)
    {
        InitializeComponent();
        _configService = configService;
    }

    private void OnBrowseBackend(object sender, RoutedEventArgs e)
    {
        var dlg = new OpenFileDialog
        {
            Title = "Select llama.cpp server executable",
            Filter = "Executable|*.exe;*.bat;*.cmd|All files|*.*"
        };
        if (dlg.ShowDialog() == true)
            TxtBackendPath.Text = dlg.FileName;
    }

    private void OnBrowseModel(object sender, RoutedEventArgs e)
    {
        var dlg = new OpenFileDialog
        {
            Title = "Select model file",
            Filter = "GGUF model|*.gguf|All files|*.*"
        };
        if (dlg.ShowDialog() == true)
            TxtModelPath.Text = dlg.FileName;
    }

    private void OnBack(object sender, RoutedEventArgs e)
    {
        if (_currentStep > 1)
        {
            SetStep(_currentStep - 1);
        }
    }

    private void OnNext(object sender, RoutedEventArgs e)
    {
        if (_currentStep < 3)
        {
            SetStep(_currentStep + 1);
        }
        else
        {
            Finish();
        }
    }

    private void SetStep(int step)
    {
        _currentStep = step;

        Step1.Visibility = step == 1 ? Visibility.Visible : Visibility.Collapsed;
        Step2.Visibility = step == 2 ? Visibility.Visible : Visibility.Collapsed;
        Step3.Visibility = step == 3 ? Visibility.Visible : Visibility.Collapsed;

        TxtStep.Text = $"Step {step} of 3";
        BtnBack.Visibility = step > 1 ? Visibility.Visible : Visibility.Collapsed;
        BtnNext.Content = step == 3 ? "Finish" : "Next";

        if (step == 3)
        {
            TxtSummary.Text = $"Backend: {TxtBackendPath.Text}\n"
                            + $"Model: {TxtModelPath.Text}\n"
                            + $"Server: {TxtHost.Text}:{TxtPort.Text}";
        }
    }

    private void Finish()
    {
        var config = new AppConfig
        {
            BackendPath = TxtBackendPath.Text.Trim(),
            DefaultModel = TxtModelPath.Text.Trim(),
            ServerHost = TxtHost.Text.Trim(),
            ServerPort = int.TryParse(TxtPort.Text, out var port) && port is >= 1 and <= 65535 ? port : 8080
        };

        _configService.Save(config);
        Completed?.Invoke(this, EventArgs.Empty);
    }
}
