using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;
using Microsoft.Win32;

namespace LlamaDev.UI.Views;

public partial class LogsView : UserControl
{
    private readonly LogService _logService;
    private readonly EventHandler _entriesChangedHandler;
    private string _currentFilter = "All";
    private string _searchText = "";

    public LogsView(LogService logService)
    {
        InitializeComponent();
        _logService = logService;
        _entriesChangedHandler = (_, _) =>
        {
            try { Dispatcher.BeginInvoke(new Action(RefreshList)); }
            catch { }
        };
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
        RefreshList();
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        _logService.EntriesChanged += _entriesChangedHandler;
        Strings.LanguageChanged += RefreshLocalization;
        RefreshLocalization();
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _logService.EntriesChanged -= _entriesChangedHandler;
        Strings.LanguageChanged -= RefreshLocalization;
    }

    private void RefreshLocalization()
    {
        try
        {
            TxtTitle.Text = Strings.Logs_Title;
            TxtSubtitle.Text = Strings.Logs_Subtitle;
            TxtFilterLabel.Text = Strings.Logs_Filter;
            CmbItemAll.Content = Strings.Logs_AllCategories;
            TxtSearchLabel.Text = Strings.Logs_Search;
            BtnClear.Content = Strings.Logs_Clear;
            BtnExportCsv.Content = Strings.Logs_ExportCsv;
            BtnExportTxt.Content = Strings.Logs_ExportTxt;
            ColTime.Header = Strings.Logs_Time;
            ColCategory.Header = Strings.Logs_Category;
            ColMessage.Header = Strings.Logs_Message;
            RefreshList();
        }
        catch { }
    }

    private void RefreshList()
    {
        if (!Dispatcher.CheckAccess())
        {
            try { Dispatcher.BeginInvoke(new Action(RefreshList)); } catch { }
            return;
        }

        try
        {
            var snapshot = _logService.Entries.ToList();

            if (_currentFilter != "All" && Enum.TryParse<LogCategory>(_currentFilter, out var cat))
                snapshot = snapshot.Where(e => e.Category == cat).ToList();

            if (!string.IsNullOrWhiteSpace(_searchText))
                snapshot = snapshot.Where(e =>
                    e.Message.Contains(_searchText, StringComparison.OrdinalIgnoreCase)).ToList();

            LogList.ItemsSource = snapshot;
            TxtCount.Text = string.Format(Strings.Logs_EntriesFormat, snapshot.Count);
        }
        catch { }
    }

    private void OnFilterChanged(object sender, SelectionChangedEventArgs e)
    {
        if (CmbFilter.SelectedItem is ComboBoxItem item && item.Tag is string tag)
        {
            _currentFilter = tag;
            RefreshList();
        }
    }

    private void OnSearchChanged(object sender, TextChangedEventArgs e)
    {
        _searchText = TxtSearch.Text;
        RefreshList();
    }

    private void OnClear(object sender, RoutedEventArgs e)
    {
        _logService.Clear();
        RefreshList();
    }

    private void OnExportCsv(object sender, RoutedEventArgs e)
    {
        var path = ShowSaveDialog(Strings.Logs_CsvFilter);
        if (path != null)
        {
            try
            {
                File.WriteAllText(path, _logService.ExportCsv());
            }
            catch (Exception ex)
            {
                MessageBox.Show(string.Format(Strings.Logs_FailedExportCsv, ex.Message), Strings.Logs_ExportError,
                    MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }
    }

    private void OnExportTxt(object sender, RoutedEventArgs e)
    {
        var path = ShowSaveDialog(Strings.Logs_TxtFilter);
        if (path != null)
        {
            try
            {
                File.WriteAllText(path, _logService.ExportTxt());
            }
            catch (Exception ex)
            {
                MessageBox.Show(string.Format(Strings.Logs_FailedExportTxt, ex.Message), Strings.Logs_ExportError,
                    MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }
    }

    private static string? ShowSaveDialog(string filter)
    {
        var dlg = new SaveFileDialog { Filter = filter, FileName = "logs" };
        return dlg.ShowDialog() == true ? dlg.FileName : null;
    }
}
