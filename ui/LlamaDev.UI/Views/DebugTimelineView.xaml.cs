using System;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Views;

public partial class DebugTimelineView : UserControl
{
    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush ColorRunning = CreateFrozen(0x4F, 0x6B, 0xED);
    private static readonly SolidColorBrush ColorComplete = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush ColorError = CreateFrozen(0xE7, 0x4C, 0x3C);

    private readonly ObservableCollection<DebugStepDisplay> _steps = new();
    private readonly Stopwatch _pipelineSw = new();

    public ObservableCollection<DebugStepDisplay> Steps => _steps;
    public event Action? CloseRequested;

    public DebugTimelineView()
    {
        InitializeComponent();
        StepsList.ItemsSource = _steps;
    }

    public void OnPipelineStart()
    {
        _steps.Clear();
        _pipelineSw.Restart();
        TxtDebugSubtitle.Text = "Running...";
        TxtDebugStepsCount.Text = "0 steps";
        TxtDebugTotalTime.Text = "";
        Visibility = Visibility.Visible;
    }

    public void OnStepStart(int step, string name)
    {
        var existing = FindStep(step);
        if (existing != null)
        {
            existing.Status = "running";
            existing.StatusIcon = "\u25B6";
            existing.StatusColor = ColorRunning;
            existing.Elapsed = "...";
        }
        else
        {
            _steps.Add(new DebugStepDisplay
            {
                Step = step,
                Name = FormatStepName(name),
                Status = "running",
                StatusIcon = "\u25B6",
                StatusColor = ColorRunning,
                Elapsed = "..."
            });
        }
        TxtDebugStepsCount.Text = $"{_steps.Count} steps";
    }

    public void OnStepComplete(int step, string name, double elapsedMs)
    {
        var existing = FindStep(step);
        if (existing != null)
        {
            existing.Status = "completed";
            existing.StatusIcon = "\u2713";
            existing.StatusColor = ColorComplete;
            existing.Elapsed = FormatElapsed(elapsedMs);
        }
        else
        {
            _steps.Add(new DebugStepDisplay
            {
                Step = step,
                Name = FormatStepName(name),
                Status = "completed",
                StatusIcon = "\u2713",
                StatusColor = ColorComplete,
                Elapsed = FormatElapsed(elapsedMs)
            });
        }
        TxtDebugStepsCount.Text = $"{_steps.Count} steps";
    }

    public void OnStepError(int step, string name, string error, double elapsedMs)
    {
        var existing = FindStep(step);
        if (existing != null)
        {
            existing.Status = "error";
            existing.StatusIcon = "\u2717";
            existing.StatusColor = ColorError;
            existing.Elapsed = FormatElapsed(elapsedMs);
            existing.Error = error;
        }
        else
        {
            _steps.Add(new DebugStepDisplay
            {
                Step = step,
                Name = FormatStepName(name),
                Status = "error",
                StatusIcon = "\u2717",
                StatusColor = ColorError,
                Elapsed = FormatElapsed(elapsedMs),
                Error = error
            });
        }
        TxtDebugStepsCount.Text = $"{_steps.Count} steps";
    }

    public void OnPipelineComplete(double totalMs, bool success)
    {
        _pipelineSw.Stop();
        TxtDebugSubtitle.Text = success ? "Completed" : "Failed";
        TxtDebugTotalTime.Text = $"Total: {FormatElapsed(totalMs)}";
    }

    private DebugStepDisplay? FindStep(int step)
    {
        foreach (var s in _steps)
        {
            if (s.Step == step) return s;
        }
        return null;
    }

    private static string FormatStepName(string name) => name switch
    {
        "open_workspace" => "Open Workspace",
        "create_plan" => "Create Plan",
        "execute_plan" => "Execute Plan",
        "build_context" => "Build Context",
        "build_prompt" => "Build Prompt",
        "call_llm" => "Call LLM",
        "apply_patches" => "Apply Patches",
        "build" => "Build",
        _ => name
    };

    private static string FormatElapsed(double ms) => ms switch
    {
        < 1 => "<1ms",
        < 1000 => $"{ms:F0}ms",
        < 60000 => $"{ms / 1000:F1}s",
        _ => $"{ms / 60000:F1}min"
    };

    private void OnDebugClose(object sender, RoutedEventArgs e)
    {
        Visibility = Visibility.Collapsed;
        CloseRequested?.Invoke();
    }
}

public class DebugStepDisplay
{
    public int Step { get; set; }
    public string Name { get; set; } = "";
    public string Status { get; set; } = "pending";
    public string StatusIcon { get; set; } = "\u25CB";
    public SolidColorBrush StatusColor { get; set; } = new(Colors.Gray);
    public string Elapsed { get; set; } = "";
    public string Error { get; set; } = "";
}
