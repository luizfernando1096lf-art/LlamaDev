using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Views;

public partial class ConfigurationAdvisorView : UserControl
{
    public ConfigurationAdvisorView()
    {
        InitializeComponent();
        Loaded += OnLoaded;
    }

    private async void OnLoaded(object sender, RoutedEventArgs e)
    {
        try
        {
            var profile = await Task.Run(() => HardwareProfiler.Collect());
            var report = ConfigurationAdvisor.Analyze(profile);

            TxtHardwareSummary.Text = report.HardwareSummary;
            RecommendationsList.ItemsSource = report.Recommendations;
        }
        catch
        {
            // Keep previous UI state on error
        }
    }
}
