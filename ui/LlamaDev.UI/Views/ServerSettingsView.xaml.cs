using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Microsoft.Win32;
using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Views;

public partial class ServerSettingsView : UserControl
{
    private readonly Dictionary<string, TextBox> _editFields = new();
    private readonly Dictionary<string, ServerArg> _argMap = new();
    private readonly Dictionary<string, Border> _rowBorders = new();
    private List<Expander> _expanders = new();
    private string? _selectedArgName;

    private static readonly Brush NormalBorderBrush = Brushes.LightGray;
    private static readonly Brush SelectedBorderBrush = CreateFrozenBrush(0x33, 0x99, 0xFF);
    private static readonly Brush HoverBorderBrush = CreateFrozenBrush(0x99, 0xCC, 0xFF);

    private static Brush CreateFrozenBrush(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    public ServerSettingsView()
    {
        InitializeComponent();
        BuildUI();
        RefreshCommand();
    }

    private void BuildUI()
    {
        ParametersPanel.Children.Clear();
        _editFields.Clear();
        _argMap.Clear();
        _rowBorders.Clear();
        _expanders.Clear();

        foreach (var cat in ServerArgCatalog.Categories())
        {
            var args = ServerArgCatalog.ByCategory(cat);
            if (args.Count == 0) continue;

            var expander = new Expander
            {
                Header = $"{cat} ({args.Count})",
                IsExpanded = cat == ArgCategory.Common,
                Margin = new Thickness(0, 0, 0, 4),
            };

            var stack = new StackPanel { Margin = new Thickness(4, 4, 4, 4) };

            foreach (var arg in args)
            {
                _argMap[arg.Name] = arg;
                var (row, border) = BuildRow(arg);
                _rowBorders[arg.Name] = border;
                stack.Children.Add(row);
            }

            expander.Content = stack;
            _expanders.Add(expander);
            ParametersPanel.Children.Add(expander);
        }
    }

    private (Border row, Border border) BuildRow(ServerArg arg)
    {
        var border = new Border
        {
            BorderBrush = NormalBorderBrush,
            BorderThickness = new Thickness(1),
            Padding = new Thickness(4, 6, 4, 6),
            Margin = new Thickness(0, 0, 0, 2),
            Cursor = System.Windows.Input.Cursors.Hand,
            Tag = arg.Name,
        };

        border.MouseLeftButtonDown += OnRowClick;
        border.MouseEnter += (_, _) =>
        {
            if (arg.Name != _selectedArgName)
                border.BorderBrush = HoverBorderBrush;
        };
        border.MouseLeave += (_, _) =>
        {
            if (arg.Name != _selectedArgName)
                border.BorderBrush = NormalBorderBrush;
        };

        var grid = new Grid();
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var leftPanel = new StackPanel { Margin = new Thickness(0, 0, 8, 0) };

        var nameRow = new StackPanel { Orientation = Orientation.Horizontal };
        nameRow.Children.Add(new TextBlock
        {
            Text = arg.Name,
            FontWeight = FontWeights.SemiBold,
            Margin = new Thickness(0, 0, 8, 0),
            VerticalAlignment = VerticalAlignment.Center,
        });

        if (arg.IsAdvanced)
        {
            nameRow.Children.Add(new TextBlock
            {
                Text = "[advanced]",
                Foreground = Brushes.Gray,
                FontSize = 10,
                VerticalAlignment = VerticalAlignment.Center,
            });
        }

        if (arg.RequiresRestart)
        {
            nameRow.Children.Add(new TextBlock
            {
                Text = "[restart]",
                Foreground = Brushes.OrangeRed,
                FontSize = 10,
                Margin = new Thickness(8, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center,
            });
        }

        leftPanel.Children.Add(nameRow);

        leftPanel.Children.Add(new TextBlock
        {
            Text = arg.Description,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Brushes.DimGray,
            FontSize = 11,
            Margin = new Thickness(0, 2, 0, 4),
        });

        var editRow = new StackPanel { Orientation = Orientation.Horizontal };

        var txtBox = new TextBox
        {
            Width = 220,
            Text = arg.DefaultValue,
            Margin = new Thickness(0, 0, 6, 0),
            VerticalContentAlignment = VerticalAlignment.Center,
        };
        txtBox.TextChanged += OnSettingChanged;
        _editFields[arg.Name] = txtBox;
        editRow.Children.Add(txtBox);

        editRow.Children.Add(new TextBlock
        {
            Text = $"default: {arg.DefaultValue}",
            Foreground = Brushes.Gray,
            FontSize = 10,
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(0, 0, 8, 0),
        });

        var btnRestore = new Button
        {
            Content = "Restore",
            Tag = arg.Name,
            Padding = new Thickness(6, 2, 6, 2),
            Margin = new Thickness(0, 0, 4, 0),
        };
        btnRestore.Click += OnRestoreClick;
        editRow.Children.Add(btnRestore);

        var btnExplain = new Button
        {
            Content = "Explain",
            Tag = arg.Name,
            Padding = new Thickness(6, 2, 6, 2),
        };
        btnExplain.Click += OnExplainClick;
        editRow.Children.Add(btnExplain);

        leftPanel.Children.Add(editRow);
        Grid.SetColumn(leftPanel, 0);
        grid.Children.Add(leftPanel);

        border.Child = grid;
        return (border, border);
    }

    private void SelectArg(string? argName)
    {
        if (_selectedArgName != null && _rowBorders.TryGetValue(_selectedArgName, out var oldBorder))
            oldBorder.BorderBrush = NormalBorderBrush;

        _selectedArgName = argName;

        if (argName != null && _rowBorders.TryGetValue(argName, out var newBorder))
            newBorder.BorderBrush = SelectedBorderBrush;

        UpdateExplainPanel(argName);
    }

    private void OnRowClick(object sender, System.Windows.Input.MouseButtonEventArgs e)
    {
        if (sender is not Border border || border.Tag is not string name) return;
        SelectArg(name);
    }

    private void OnRestoreClick(object sender, RoutedEventArgs e)
    {
        if (sender is not Button btn || btn.Tag is not string name) return;
        if (!_argMap.TryGetValue(name, out var arg)) return;
        if (_editFields.TryGetValue(name, out var txt))
            txt.Text = arg.DefaultValue;
    }

    private void OnExplainClick(object sender, RoutedEventArgs e)
    {
        if (sender is not Button btn || btn.Tag is not string name) return;
        SelectArg(name);
    }

    private void OnSettingChanged(object sender, TextChangedEventArgs e)
    {
        RefreshCommand();
    }

    private void RefreshCommand()
    {
        var profile = new ModelProfile
        {
            Name = "current",
            Backend = new BackendConfig
            {
                LlamaCppPath = "llama-server",
                ModelsDir = "models",
                DefaultModel = "",
            },
            Server = new ServerConfig
            {
                Url = "http://localhost",
                Port = 8080,
            },
            Inference = new InferenceConfig
            {
                CtxSize = 4096,
                NGpuLayers = 0,
                NThreads = 4,
            },
        };

        var settings = new Dictionary<string, string>();
        foreach (var kvp in _editFields)
        {
            var value = kvp.Value.Text?.Trim() ?? "";
            var defaultValue = _argMap.TryGetValue(kvp.Key, out var arg) ? arg.DefaultValue : "";
            if (value != defaultValue)
            {
                settings[kvp.Key] = value;
            }
        }

        TxtCommand.Text = CommandBuilder.BuildString(profile, settings);
    }

    private void OnCopyClick(object sender, RoutedEventArgs e)
    {
        if (!string.IsNullOrEmpty(TxtCommand.Text))
        {
            Clipboard.SetText(TxtCommand.Text);
        }
    }

    private void OnSaveClick(object sender, RoutedEventArgs e)
    {
        var dialog = new SaveFileDialog
        {
            Filter = "Shell script (*.sh)|*.sh|Batch file (*.bat)|*.bat|All files (*.*)|*.*",
            DefaultExt = ".sh",
            FileName = "start_llama",
        };

        if (dialog.ShowDialog() == true)
        {
            var content = IsBatchFile(dialog.FileName)
                ? $"@echo off\n{TxtCommand.Text}\n"
                : $"#!/bin/bash\n{TxtCommand.Text}\n";

            File.WriteAllText(dialog.FileName, content);
        }
    }

    private void OnExportClick(object sender, RoutedEventArgs e)
    {
        var dialog = new SaveFileDialog
        {
            Filter = "Text file (*.txt)|*.txt|Shell script (*.sh)|*.sh|Batch file (*.bat)|*.bat|All files (*.*)|*.*",
            DefaultExt = ".txt",
            FileName = "llama_command",
        };

        if (dialog.ShowDialog() == true)
        {
            File.WriteAllText(dialog.FileName, TxtCommand.Text);
        }
    }

    private static bool IsBatchFile(string path)
    {
        return path.EndsWith(".bat", StringComparison.OrdinalIgnoreCase)
            || path.EndsWith(".cmd", StringComparison.OrdinalIgnoreCase);
    }

    private void UpdateExplainPanel(string? argName)
    {
        if (argName == null || !_argMap.TryGetValue(argName, out var arg))
        {
            ExplainPanelBorder.Visibility = Visibility.Collapsed;
            return;
        }

        var desc = ArgDescriptionCatalog.Get(argName);
        ExplainPanelBorder.Visibility = Visibility.Visible;
        ExplainContent.Children.Clear();

        var title = new TextBlock
        {
            Text = arg.Name,
            FontWeight = FontWeights.Bold,
            FontSize = 14,
            Margin = new Thickness(0, 0, 0, 6),
        };
        ExplainContent.Children.Add(title);

        var typeInfo = arg.ArgType switch
        {
            ArgType.Bool => "Boolean (true/false)",
            ArgType.Int => "Integer",
            ArgType.Float => "Float",
            ArgType.Path => "Path",
            ArgType.List => "List",
            _ => "String",
        };
        var flags = $"Type: {typeInfo}  |  Default: {arg.DefaultValue}  |  Category: {arg.Category}";
        if (arg.IsAdvanced) flags += "  |  Advanced";
        if (arg.RequiresRestart) flags += "  |  Requires restart";

        ExplainContent.Children.Add(new TextBlock
        {
            Text = flags,
            Foreground = Brushes.Gray,
            FontSize = 10,
            Margin = new Thickness(0, 0, 0, 8),
        });

        if (desc == null)
        {
            ExplainContent.Children.Add(new TextBlock
            {
                Text = arg.Description,
                TextWrapping = TextWrapping.Wrap,
                Foreground = Brushes.DimGray,
                Margin = new Thickness(0, 0, 0, 4),
            });
            return;
        }

        AddSection("Description", desc.Description);
        AddSection("Best Practices", desc.WhenUse);
        AddSection("Recommendations", desc.WhenAvoid);
        AddImpactSection(desc);
        AddObservations(arg);
    }

    private void AddSection(string header, string text)
    {
        ExplainContent.Children.Add(new TextBlock
        {
            Text = header,
            FontWeight = FontWeights.SemiBold,
            FontSize = 12,
            Margin = new Thickness(0, 0, 0, 2),
        });
        ExplainContent.Children.Add(new TextBlock
        {
            Text = text,
            TextWrapping = TextWrapping.Wrap,
            Foreground = Brushes.DimGray,
            FontSize = 11,
            Margin = new Thickness(0, 0, 0, 8),
        });
    }

    private void AddImpactSection(ArgDescription desc)
    {
        ExplainContent.Children.Add(new TextBlock
        {
            Text = "Impact",
            FontWeight = FontWeights.SemiBold,
            FontSize = 12,
            Margin = new Thickness(0, 0, 0, 4),
        });

        var grid = new Grid();
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

        var leftStack = new StackPanel();
        leftStack.Children.Add(BuildImpactRow("CPU", desc.ImpactCpu));
        leftStack.Children.Add(BuildImpactRow("GPU", desc.ImpactGpu));
        leftStack.Children.Add(BuildImpactRow("RAM", desc.ImpactRam));
        Grid.SetColumn(leftStack, 0);
        grid.Children.Add(leftStack);

        var rightStack = new StackPanel();
        rightStack.Children.Add(BuildImpactRow("VRAM", desc.ImpactVram));
        rightStack.Children.Add(BuildImpactRow("Speed", desc.ImpactSpeed));
        rightStack.Children.Add(BuildImpactRow("Quality", desc.ImpactQuality));
        Grid.SetColumn(rightStack, 1);
        grid.Children.Add(rightStack);

        ExplainContent.Children.Add(grid);
        ExplainContent.Children.Add(new Border { Height = 8 });
    }

    private static StackPanel BuildImpactRow(string label, ImpactLevel level)
    {
        var brush = level switch
        {
            ImpactLevel.None => Brushes.Gray,
            ImpactLevel.Low => Brushes.Green,
            ImpactLevel.Medium => Brushes.DarkOrange,
            ImpactLevel.High => Brushes.Red,
            _ => Brushes.Gray,
        };

        var row = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 2) };
        row.Children.Add(new TextBlock
        {
            Text = $"{label}:",
            Width = 50,
            FontSize = 11,
            VerticalAlignment = VerticalAlignment.Center,
        });
        row.Children.Add(new TextBlock
        {
            Text = level.ToString(),
            Foreground = brush,
            FontWeight = FontWeights.SemiBold,
            FontSize = 11,
            VerticalAlignment = VerticalAlignment.Center,
        });
        return row;
    }

    private void AddObservations(ServerArg arg)
    {
        var items = new List<string>();
        if (arg.RequiresRestart) items.Add("Changing this parameter requires restarting the llama.cpp server.");
        if (arg.IsAdvanced) items.Add("This is an advanced parameter. Modify only if you understand the implications.");
        if (arg.DefaultValue == "") items.Add("No default value — must be explicitly configured when used.");

        if (items.Count > 0)
        {
            ExplainContent.Children.Add(new TextBlock
            {
                Text = "Observations",
                FontWeight = FontWeights.SemiBold,
                FontSize = 12,
                Margin = new Thickness(0, 0, 0, 2),
            });
            foreach (var item in items)
            {
                ExplainContent.Children.Add(new TextBlock
                {
                    Text = $"  • {item}",
                    TextWrapping = TextWrapping.Wrap,
                    Foreground = Brushes.DimGray,
                    FontSize = 11,
                    Margin = new Thickness(0, 0, 0, 2),
                });
            }
        }
    }

    private void OnSearchChanged(object sender, TextChangedEventArgs e)
    {
        var query = TxtSearch.Text.Trim().ToLower();
        foreach (var expander in _expanders)
        {
            if (expander.Content is not StackPanel stack) continue;

            foreach (var child in stack.Children)
            {
                if (child is not Border border) continue;
                if (border.Child is not Grid grid) continue;
                if (grid.Children.Count == 0) continue;
                if (grid.Children[0] is not StackPanel leftPanel) continue;
                if (leftPanel.Children.Count == 0) continue;
                if (leftPanel.Children[0] is not StackPanel nameRow) continue;
                if (nameRow.Children.Count == 0) continue;
                if (nameRow.Children[0] is not TextBlock nameBlock) continue;

                var name = nameBlock.Text;
                var desc = leftPanel.Children.Count > 1 && leftPanel.Children[1] is TextBlock descBlock
                    ? descBlock.Text : "";

                bool match = string.IsNullOrEmpty(query)
                    || name.ToLower().Contains(query)
                    || desc.ToLower().Contains(query);

                border.Visibility = match ? Visibility.Visible : Visibility.Collapsed;
            }

            bool anyVisible = stack.Children.OfType<Border>()
                .Any(b => b.Visibility == Visibility.Visible);
            expander.Visibility = anyVisible ? Visibility.Visible : Visibility.Collapsed;
            if (!string.IsNullOrEmpty(query))
                expander.IsExpanded = anyVisible;
        }
    }
}
