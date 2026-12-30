using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;
using LlamaDev.UI.Localization;

namespace LlamaDev.UI.Views;

public class PipelineStep
{
    private static readonly SolidColorBrush DefaultStatusColor = CreateFrozen(0x99, 0x99, 0x99);

    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    public int Number { get; set; }
    public string Name { get; set; } = "";
    public string Details { get; set; } = "";
    public string Duration { get; set; } = "";
    public string Icon { get; set; } = "\uE714";
    public SolidColorBrush StatusColor { get; set; } = DefaultStatusColor;
}

public partial class AgentView : UserControl
{
    private readonly ObservableCollection<PipelineStep> _steps = new();
    private readonly ConfigService _config = App.ConfigService;
    private readonly SessionService _sessions = new();
    private CancellationTokenSource? _cts;
    private Process? _currentProcess;
    private bool _isRunning;
    private string _sessionId = "";
    private Stopwatch? _pipelineStopwatch;

    private readonly DispatcherTimer _autoSaveTimer;
    private readonly DispatcherTimer _elapsedTimer;
    private readonly Dictionary<int, DateTime> _stepStarted = new();
    private readonly List<string> _modifiedFiles = new();
    private readonly List<string> _failedFiles = new();
    private int _runningStepNumber = -1;
    private string _runningStepName = "";
    private bool _isLoadingHistory;
    private string _currentTask = "";

    private const string StepIconPending = "\uE714";
    private const string StepIconRunning = "\uE895";
    private const string StepIconComplete = "\uE73E";
    private const string StepIconError = "\uEA39";
    private const string StepIconSkipped = "\uE711";

    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private static readonly SolidColorBrush ColorPending = CreateFrozen(0x99, 0x99, 0x99);
    private static readonly SolidColorBrush ColorRunning = CreateFrozen(0x4F, 0x6B, 0xED);
    private static readonly SolidColorBrush ColorComplete = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush ColorError = CreateFrozen(0xE7, 0x4C, 0x3C);
    private static readonly SolidColorBrush ColorSkipped = CreateFrozen(0x95, 0xA5, 0xA6);

    public AgentView()
    {
        InitializeComponent();
        StepsList.ItemsSource = _steps;
        _autoSaveTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(30) };
        _autoSaveTimer.Tick += OnAutoSaveTick;
        _elapsedTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
        _elapsedTimer.Tick += OnElapsedTick;
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    private void OnAutoSaveTick(object? sender, EventArgs e) => SaveSession();

    private static string FormatDuration(double ms)
    {
        if (ms < 1000) return $"{ms:F0}ms";
        var totalSecs = (long)Math.Round(ms / 1000.0);
        if (totalSecs < 60) return $"{totalSecs}s";
        return $"{totalSecs / 60}m {totalSecs % 60}s";
    }

    private static string FormatDuration(TimeSpan span)
        => FormatDuration(span.TotalMilliseconds);

    private void OnElapsedTick(object? sender, EventArgs e)
    {
        if (_pipelineStopwatch == null || !_isRunning) return;

        TxtElapsed.Text = FormatDuration(_pipelineStopwatch.Elapsed);

        if (_runningStepNumber > 0)
        {
            var elapsedMs = _pipelineStopwatch.Elapsed.TotalMilliseconds;
            if (_stepStarted.TryGetValue(_runningStepNumber, out var started))
                elapsedMs = (DateTime.UtcNow - started).TotalMilliseconds;
            var live = FormatDuration(elapsedMs);
            UpdateStepDuration(_runningStepNumber, live);
            TxtStatus.Text = $"Step {_runningStepNumber}/8: {_runningStepName} ({live})";
        }
    }

    public void RestoreSession(string sessionId)
    {
        var data = _sessions.LoadAgentSession(sessionId);
        if (data == null) return;

        _steps.Clear();

        _sessionId = data.SessionId;
        _currentTask = data.LastTask ?? "";
        ReportSessionId();

        if (!string.IsNullOrEmpty(data.LastTask))
            TxtInput.Text = data.LastTask;

        foreach (var stepName in data.CompletedSteps)
        {
            var details = "Completed";
            if (stepName == "Create Plan" && !string.IsNullOrEmpty(data.PlanText))
                details = data.PlanText;
            _steps.Add(new PipelineStep
            {
                Number = _steps.Count + 1,
                Name = stepName,
                Details = details,
                Icon = StepIconComplete,
                StatusColor = ColorComplete
            });
        }

        if (!string.IsNullOrEmpty(data.CurrentStep))
        {
            TxtStatus.Text = data.CurrentStep;
            if (!string.IsNullOrEmpty(data.LastError))
            {
                TxtStatus.Text = $"Error: {data.LastError}";
                StatusDot.Fill = ColorError;
            }
            else
            {
                StatusDot.Fill = ColorComplete;
                ResultPanel.Visibility = Visibility.Visible;
                EmptyState.Visibility = Visibility.Collapsed;
                TxtTotalTime.Text = data.CurrentStep;
            }
        }

        App.LogService.Log(LogCategory.UI, $"Agent session restored: {sessionId}, steps={data.CompletedSteps.Count}");
    }

    private void ReportSessionId()
    {
        if (Window.GetWindow(this) is MainWindow mainWindow)
            mainWindow.SetAgentSessionId(_sessionId);
    }

    private void RefreshHistory()
    {
        try
        {
            _isLoadingHistory = true;
            var sessions = _sessions.ListSessions()
                .Where(s => s.SessionType == "agent")
                .OrderByDescending(s => s.UpdatedAt)
                .Take(50)
                .ToList();
            // Ensure titles are not empty (fallback to LastTask)
            foreach (var s in sessions)
            {
                if (string.IsNullOrWhiteSpace(s.Title))
                {
                    var data = _sessions.LoadAgentSession(s.SessionId);
                    if (data != null && !string.IsNullOrWhiteSpace(data.LastTask))
                        s.Title = data.LastTask.Length > 60 ? data.LastTask.Substring(0, 60) + "…" : data.LastTask;
                    else if (string.IsNullOrWhiteSpace(s.Title))
                        s.Title = "(sem título)";
                }
            }
            HistoryList.ItemsSource = sessions;
            TxtHistoryCount.Text = $"{sessions.Count} solicitações";
            // Select current
            var current = sessions.FirstOrDefault(s => s.SessionId == _sessionId);
            if (current != null)
                HistoryList.SelectedItem = current;
        }
        finally { _isLoadingHistory = false; }
    }

    private void OnNewTask(object sender, RoutedEventArgs e)
    {
        if (_isRunning) return;
        SaveSession();
        _currentTask = "";
        _sessionId = _sessions.CreateNewSession("agent");
        var configInit = _config.Current ?? _config.Load();
        _sessions.SaveAgentSession(new AgentSessionData
        {
            SessionId = _sessionId,
            Title = "Nova tarefa",
            ModelName = configInit.DefaultModel,
            WorkspacePath = configInit.WorkspacePath
        });
        _steps.Clear();
        TxtInput.Text = "";
        TxtStatus.Text = "Ready";
        StatusDot.Fill = ColorPending;
        TxtElapsed.Text = "";
        ResultPanel.Visibility = Visibility.Collapsed;
        EmptyState.Visibility = Visibility.Visible;
        ReportSessionId();
        RefreshHistory();
        TxtInput.Focus();
    }

    private void OnHistorySelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_isLoadingHistory) return;
        if (HistoryList.SelectedItem is SessionIndexEntry entry)
        {
            if (entry.SessionId == _sessionId) return;
            if (_isRunning)
            {
                // Don't switch while running
                _isLoadingHistory = true;
                HistoryList.SelectedItem = HistoryList.Items.Cast<SessionIndexEntry>().FirstOrDefault(s => s.SessionId == _sessionId);
                _isLoadingHistory = false;
                return;
            }
            SaveSession();
            RestoreSession(entry.SessionId);
            RefreshHistory();
        }
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += OnLanguageChanged;

        if (Window.GetWindow(this) is MainWindow mainWindow)
        {
            var pendingId = mainWindow.GetPendingAgentSessionId();
            if (!string.IsNullOrEmpty(pendingId))
            {
                RestoreSession(pendingId);
            }
        }

        if (string.IsNullOrEmpty(_sessionId))
        {
            _sessionId = _sessions.CreateNewSession("agent");
            _currentTask = "";
            var configInit = _config.Current ?? _config.Load();
            _sessions.SaveAgentSession(new AgentSessionData
            {
                SessionId = _sessionId,
                Title = "Nova tarefa",
                ModelName = configInit.DefaultModel,
                WorkspacePath = configInit.WorkspacePath
            });
        }

        ReportSessionId();
        _autoSaveTimer.Start();
        RefreshHistory();

        var config = _config.Load();
        var model = config.DefaultModel;
        var workspace = config.WorkspacePath;

        if (string.IsNullOrEmpty(model))
        {
            TxtModelInfo.Text = "Configure a model in Settings";
            TxtInput.IsEnabled = false;
        }
        else if (string.IsNullOrEmpty(workspace) || !Directory.Exists(workspace))
        {
            TxtModelInfo.Text = $"Model: {model} | Configure a workspace in Settings";
            TxtInput.IsEnabled = false;
        }
        else
        {
            TxtModelInfo.Text = $"Model: {model} | Workspace: {Path.GetFileName(workspace)}";
            TxtInput.IsEnabled = true;
            TxtInput.Focus();
        }
    }

    private void OnLanguageChanged()
    {
        Dispatcher.BeginInvoke(new Action(() =>
        {
            var config = _config.Load();
            var model = config.DefaultModel;
            var workspace = config.WorkspacePath;

            if (string.IsNullOrEmpty(model))
                TxtModelInfo.Text = "Configure a model in Settings";
            else if (string.IsNullOrEmpty(workspace) || !Directory.Exists(workspace))
                TxtModelInfo.Text = $"Model: {model} | Configure a workspace in Settings";
            else
                TxtModelInfo.Text = $"Model: {model} | Workspace: {Path.GetFileName(workspace)}";
        }));
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _autoSaveTimer.Stop();
        _autoSaveTimer.Tick -= OnAutoSaveTick;
        _elapsedTimer.Stop();
        _elapsedTimer.Tick -= OnElapsedTick;
        SaveSession();
        Strings.LanguageChanged -= OnLanguageChanged;
    }

    private void OnInputKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter && Keyboard.Modifiers != ModifierKeys.Shift)
        {
            e.Handled = true;
            OnRun(sender, new RoutedEventArgs());
        }
    }

    private void OnInputChanged(object sender, TextChangedEventArgs e)
    {
        var hasText = TxtInput.Text.Trim().Length > 0;
        TxtCharCount.Text = $"{TxtInput.Text.Trim().Length} chars";
        BtnRun.IsEnabled = hasText && !_isRunning;
    }

    private void OnRun(object sender, RoutedEventArgs e)
    {
        var text = TxtInput.Text.Trim();
        if (string.IsNullOrEmpty(text) || _isRunning) return;

        _ = RunAgentAsync(text);
    }

    private async Task RunAgentAsync(string taskDescription)
    {
        if (_isRunning) return;

        var config = _config.Current ?? _config.Load();
        var workspacePath = config.WorkspacePath;

        var exeDir = AppDomain.CurrentDomain.BaseDirectory;
        var exePath = Path.Combine(exeDir, "llamadev.exe");

        if (!File.Exists(exePath))
        {
            ShowResult("Error", "Agent CLI not found. Build llamadev.exe first.", false);
            return;
        }

        if (string.IsNullOrEmpty(workspacePath) || !Directory.Exists(workspacePath))
        {
            ShowResult("Error", "No workspace configured. Set WorkspacePath in Settings.", false);
            return;
        }

        var serverOnline = await ServerProcessService.Instance.ProbeAsync(config);
        if (!serverOnline)
        {
            ShowResult("Error",
                $"LLM server is not reachable at {config.ServerHost}:{config.ServerPort}. Start the server in the Server tab and try again.",
                false);
            return;
        }

        _isRunning = true;
        _currentTask = taskDescription;
        UpdateUiState();
        // Update history immediately with the new task
        try { SaveSession(); RefreshHistory(); } catch { }

        _modifiedFiles.Clear();
        _failedFiles.Clear();
        _stepStarted.Clear();
        _runningStepNumber = -1;
        _runningStepName = "";
        TxtElapsed.Text = "";

        var cts = new CancellationTokenSource();
        _cts = cts;
        _pipelineStopwatch = Stopwatch.StartNew();
        _elapsedTimer.Start();

        Process? process = null;

        try
        {
            App.LogService.Log(LogCategory.UI, $"Agent start len={taskDescription.Length} workspace='{System.IO.Path.GetFileName(workspacePath.TrimEnd(System.IO.Path.DirectorySeparatorChar, System.IO.Path.AltDirectorySeparatorChar))}'");

            var host = string.IsNullOrWhiteSpace(config.ServerHost) ? "127.0.0.1" : config.ServerHost.Trim();
            if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$"))
                host = "127.0.0.1";
            var timeoutSecs = config.Timeout > 0 ? config.Timeout : 120;

            TxtStatus.Text = "Executing pipeline...";
            StatusDot.Fill = ColorRunning;

            var psi = new ProcessStartInfo
            {
                FileName = exePath,
                UseShellExecute = false,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                CreateNoWindow = true,
                WorkingDirectory = workspacePath
            };
            psi.ArgumentList.Add("--task");
            psi.ArgumentList.Add(taskDescription);
            psi.ArgumentList.Add("--workspace");
            psi.ArgumentList.Add(workspacePath);
            psi.ArgumentList.Add("--host");
            psi.ArgumentList.Add(host);
            psi.ArgumentList.Add("--port");
            psi.ArgumentList.Add(config.ServerPort.ToString());
            psi.ArgumentList.Add("--model");
            psi.ArgumentList.Add(config.DefaultModel ?? "");
            psi.ArgumentList.Add("--timeout");
            psi.ArgumentList.Add(timeoutSecs.ToString());
            psi.ArgumentList.Add("--debug");

            process = new Process { StartInfo = psi };
            process.Start();
            _currentProcess = process;

            var stdoutBuilder = new StringBuilder();
            var stderrBuilder = new StringBuilder();

            // Start stderr reader concurrently to avoid pipe deadlock
            var stderrTask = System.Threading.Tasks.Task.Run(async () =>
            {
                try
                {
                    var text = await process.StandardError.ReadToEndAsync(CancellationToken.None);
                    lock (stderrBuilder) stderrBuilder.Append(text);
                }
                catch (ObjectDisposedException) { }
                catch (OperationCanceledException) { }
                catch { }
            });

            string? line2;
            while (!cts.IsCancellationRequested)
            {
                try
                {
                    line2 = await process.StandardOutput.ReadLineAsync(cts.Token);
                }
                catch (OperationCanceledException) { break; }
                catch (ObjectDisposedException) { break; }
                if (line2 == null) break;

                if (line2.StartsWith("__DEBUG__"))
                {
                    var jsonStr = line2.Substring("__DEBUG__".Length);
                    try
                    {
                        using var doc = JsonDocument.Parse(jsonStr);
                        ProcessDebugEvent(doc.RootElement);
                    }
                    catch { /* ignore malformed debug lines */ }
                }
                else
                {
                    stdoutBuilder.AppendLine(line2);
                }
            }

            if (cts.IsCancellationRequested)
                try { KillProcessTree(process); } catch { }

            try { await stderrTask.WaitAsync(TimeSpan.FromSeconds(2)); } catch { }

            try { await process.WaitForExitAsync(cts.Token); } catch (OperationCanceledException) { try { if (!process.HasExited) process.Kill(entireProcessTree: true); } catch { } } catch (ObjectDisposedException) { }

            if (cts.IsCancellationRequested)
                throw new OperationCanceledException(cts.Token);

            _pipelineStopwatch.Stop();

            var success = process.ExitCode == 0;
            var resultText = stdoutBuilder.ToString();

            if (success)
            {
                ShowResult("Completed", resultText, true);
            }
            else
            {
                var errorText = stderrBuilder.ToString();
                ShowResult("Failed", $"Exit code {process.ExitCode}\n{errorText}", false);
            }
        }
        catch (OperationCanceledException)
        {
            try { KillProcessTree(process); } catch { }
            ShowResult("Cancelled", "Pipeline was cancelled.", false);
        }
        catch (ObjectDisposedException ex)
        {
            ShowResult("Error", $"Disposed: {ex.Message}", false);
        }
        catch (Exception ex)
        {
            try { KillProcessTree(process); } catch { }
            ShowResult("Error", ex.ToString(), false);
        }
        finally
        {
            try { _elapsedTimer.Stop(); } catch { }
            _runningStepNumber = -1;
            try { KillProcessTree(process); } catch { }
            try { if (process != null) process.Dispose(); } catch (ObjectDisposedException) { } catch { }
            _currentProcess = null;
            try { cts.Dispose(); } catch (ObjectDisposedException) { } catch { }
            if (ReferenceEquals(_cts, cts))
                _cts = null;
            _isRunning = false;
            try { UpdateUiState(); } catch { }
        }
    }

    private static void KillProcessTree(Process? process)
    {
        if (process == null) return;
        try
        {
            try
            {
                if (!process.HasExited)
                    process.Kill(entireProcessTree: true);
            }
            catch (ObjectDisposedException) { }
            catch (InvalidOperationException) { /* never started */ }
        }
        catch { /* process already exited */ }
    }

    private void ProcessDebugEvent(JsonElement evt)
    {
        if (!evt.TryGetProperty("step_number", out var stepEl)) return;
        var stepNum = stepEl.GetInt32();

        if (!evt.TryGetProperty("details", out var detailsEl)) return;
        if (!detailsEl.TryGetProperty("kind", out var kindEl)) return;
        var kind = kindEl.GetString() ?? "";

        var status = evt.TryGetProperty("status", out var statusEl) ? statusEl.GetString() ?? "" : "";
        var elapsedMs = evt.TryGetProperty("duration_ms", out var durEl) && durEl.ValueKind != JsonValueKind.Null
            ? durEl.GetDouble() : 0;

        try
        {
            if (Dispatcher.HasShutdownStarted || Dispatcher.HasShutdownFinished) return;
            Dispatcher.BeginInvoke(new Action(() =>
            {
                try
                {
                    var stepName = FormatStepName(kind);
                    var details = FormatStepDetails(kind, detailsEl, status);

            if (kind == "PipelineComplete")
            {
                if (status == "completed")
                {
                    TxtStatus.Text = "Pipeline complete";
                    StatusDot.Fill = ColorComplete;
                    TxtElapsed.Text = FormatDuration(elapsedMs);
                }
                else if (status == "error")
                {
                    var error = evt.TryGetProperty("error", out var errEl) && errEl.ValueKind != JsonValueKind.Null
                        ? errEl.GetString() ?? "Unknown error" : "Unknown error";
                    TxtStatus.Text = $"Error: {error}";
                    StatusDot.Fill = ColorError;
                }
                return;
            }

            if (status == "started")
            {
                _stepStarted[stepNum] = DateTime.UtcNow;
                _runningStepNumber = stepNum;
                _runningStepName = stepName;
                TxtStatus.Text = $"Step {stepNum}/8: {stepName}";
                UpdateStep(stepNum, stepName, "Running...", StepIconRunning, ColorRunning, "");
            }
            else if (status == "running")
            {
                var live = FormatDuration(elapsedMs);
                UpdateStepDuration(stepNum, live);
                TxtStatus.Text = $"Step {stepNum}/8: {stepName} ({live})";
            }
            else if (status == "completed")
            {
                _runningStepNumber = -1;
                var duration = FormatDuration(elapsedMs);
                var icon = kind == "Build" && detailsEl.TryGetProperty("command", out var cmdEl) && cmdEl.ValueKind == JsonValueKind.Null
                    ? StepIconSkipped : StepIconComplete;
                var color = icon == StepIconSkipped ? ColorSkipped : ColorComplete;
                UpdateStep(stepNum, stepName, details, icon, color, duration);

                if (kind == "CallLlm")
                {
                    var chars = detailsEl.TryGetProperty("response_chars", out var rcEl) ? rcEl.GetInt32() : 0;
                    TxtThinking.Text = $"Response received: {chars} chars in {duration}";
                }
                else if (kind == "ApplyPatches")
                {
                    _modifiedFiles.Clear();
                    _failedFiles.Clear();
                    if (detailsEl.TryGetProperty("files_modified", out var fmEl) && fmEl.ValueKind == JsonValueKind.Array)
                        foreach (var f in fmEl.EnumerateArray()) _modifiedFiles.Add(f.GetString() ?? "");
                    if (detailsEl.TryGetProperty("files_failed", out var ffEl) && ffEl.ValueKind == JsonValueKind.Array)
                        foreach (var f in ffEl.EnumerateArray()) _failedFiles.Add(f.GetString() ?? "");
                }
            }
            else if (status == "error")
            {
                _runningStepNumber = -1;
                var error = evt.TryGetProperty("error", out var errEl) && errEl.ValueKind != JsonValueKind.Null
                    ? errEl.GetString() ?? "" : "Unknown error";
                var duration = FormatDuration(elapsedMs);
                UpdateStep(stepNum, stepName, error, StepIconError, ColorError, duration);
            }
            else if (status == "skipped")
            {
                _runningStepNumber = -1;
                UpdateStep(stepNum, stepName, "Skipped", StepIconSkipped, ColorSkipped, "");
            }
                } catch { }
            }));
        } catch { }
    }

    private void UpdateStep(int number, string name, string details, string icon, SolidColorBrush color, string duration)
    {
        var existing = false;
        for (int i = 0; i < _steps.Count; i++)
        {
            if (_steps[i].Number == number)
            {
                _steps[i] = new PipelineStep
                {
                    Number = number,
                    Name = name,
                    Details = details,
                    Duration = duration,
                    Icon = icon,
                    StatusColor = color
                };
                existing = true;
                break;
            }
        }

        if (!existing)
        {
            _steps.Add(new PipelineStep
            {
                Number = number,
                Name = name,
                Details = details,
                Duration = duration,
                Icon = icon,
                StatusColor = color
            });
        }

        StepsScroller.ScrollToEnd();
    }

    private void UpdateStepDuration(int number, string duration)
    {
        for (int i = 0; i < _steps.Count; i++)
        {
            if (_steps[i].Number == number)
            {
                var step = _steps[i];
                _steps[i] = new PipelineStep
                {
                    Number = step.Number,
                    Name = step.Name,
                    Details = step.Details,
                    Duration = duration,
                    Icon = step.Icon,
                    StatusColor = step.StatusColor
                };
                return;
            }
        }
    }

    private string FormatStepName(string kind)
    {
        return kind switch
        {
            "OpenWorkspace" => "Open Workspace",
            "CreatePlan" => "Create Plan",
            "ExecutePlan" => "Execute Plan",
            "BuildContext" => "Build Context",
            "BuildPrompt" => "Build Prompt",
            "CallLlm" => "Call LLM",
            "ApplyPatches" => "Apply Patches",
            "Build" => "Build",
            "PipelineComplete" => "Pipeline Complete",
            _ => kind
        };
    }

    private string FormatStepDetails(string kind, JsonElement data, string status)
    {
        try
        {
            return kind switch
            {
                "OpenWorkspace" => data.TryGetProperty("files_found", out var ff) && ff.ValueKind != JsonValueKind.Null
                    ? $"{ff.GetInt32()} files found" : "Opened",
                "CreatePlan" => data.TryGetProperty("task_count", out var tc)
                    ? $"{tc.GetInt32()} tasks" : "",
                "ExecutePlan" => data.TryGetProperty("completed_tasks", out var ct) && data.TryGetProperty("failed_tasks", out var ft)
                    ? $"{ct.GetInt32()}/{ct.GetInt32() + ft.GetInt32()} completed" : "",
                "BuildContext" => data.TryGetProperty("loaded_files", out var lf)
                    ? $"{lf.GetInt32()} files loaded" : "",
                "BuildPrompt" => data.TryGetProperty("estimated_tokens", out var et)
                    ? $"~{et.GetInt32()} tokens" : "",
                "CallLlm" => FormatCallLlmDetails(data, status),
                "ApplyPatches" => FormatApplyPatchesDetails(data, status),
                "Build" => data.TryGetProperty("command", out var cmd) && cmd.ValueKind != JsonValueKind.Null
                    ? (data.TryGetProperty("exit_code", out var ec) ? $"Exit code {ec.GetInt32()}" : "Running")
                    : "Skipped (no command)",
                _ => ""
            };
        }
        catch
        {
            return "";
        }
    }

    private static string FormatCallLlmDetails(JsonElement data, string status)
    {
        var isMock = data.TryGetProperty("is_mock", out var im) && im.GetBoolean();
        if (status == "running" || status == "started")
            return isMock ? "Mock mode" : "Generating response...";
        if (status == "completed")
        {
            var chars = data.TryGetProperty("response_chars", out var rc) ? rc.GetInt32() : 0;
            return isMock ? "Mock response" : $"{chars} chars generated";
        }
        return isMock ? "Mock mode" : "Real LLM";
    }

    private static string FormatApplyPatchesDetails(JsonElement data, string status)
    {
        if (status == "running" || status == "started")
            return "Applying patches...";
        var parsed = data.TryGetProperty("parsed_count", out var pc) ? pc.GetInt32() : 0;
        if (parsed == 0)
            return "No patches generated";
        var applied = data.TryGetProperty("applied_count", out var ac) ? ac.GetInt32() : 0;
        var failed = data.TryGetProperty("failed_count", out var fc) ? fc.GetInt32() : 0;
        return $"{applied} applied, {failed} failed";
    }

    private void ShowResult(string title, string details, bool success)
    {
        TxtStatus.Text = title;
        StatusDot.Fill = success ? ColorComplete : ColorError;
        LoadingIndicator.Visibility = Visibility.Collapsed;

        if (success)
        {
            ResultPanel.Visibility = Visibility.Visible;
            EmptyState.Visibility = Visibility.Collapsed;

            var files = _modifiedFiles.Count > 0
                ? _modifiedFiles
                : new List<string> { "None" };
            FilesList.ItemsSource = files;

            if (_failedFiles.Count > 0)
            {
                var failedItems = files.Count == 1 && files[0] == "None"
                    ? new List<string>()
                    : new List<string>(files);
                failedItems.AddRange(_failedFiles.Select(f => $"FAILED: {f}"));
                FilesList.ItemsSource = failedItems;
            }

            var buildStep = _steps.FirstOrDefault(s => s.Name == "Build");
            if (buildStep != null)
            {
                TxtBuildResult.Text = $"Build: {buildStep.Details}";
            }
            else
            {
                TxtBuildResult.Text = "Build: Not configured";
            }

            TxtTotalTime.Text = $"Total time: {_pipelineStopwatch?.Elapsed.TotalSeconds.ToString("F1") ?? "0"}s";
        }
        else
        {
            ResultPanel.Visibility = Visibility.Collapsed;
            TxtStatus.Text = $"Error: {title}";
        }

        SaveSession();
        try { RefreshHistory(); } catch { }
    }

    private void UpdateUiState()
    {
        BtnRun.IsEnabled = !_isRunning && TxtInput.Text.Trim().Length > 0;
        TxtInput.IsEnabled = !_isRunning;
        BtnNewTask.IsEnabled = !_isRunning;
        HistoryList.IsEnabled = !_isRunning;
        HistoryList.Opacity = _isRunning ? 0.6 : 1.0;

        if (_isRunning)
        {
            BtnRun.Visibility = Visibility.Collapsed;
            BtnCancel.Visibility = Visibility.Visible;
            LoadingIndicator.Visibility = Visibility.Visible;
            EmptyState.Visibility = Visibility.Collapsed;
            ResultPanel.Visibility = Visibility.Collapsed;
            TxtInput.Text = "";
        }
        else
        {
            BtnRun.Visibility = Visibility.Visible;
            BtnCancel.Visibility = Visibility.Collapsed;
            LoadingIndicator.Visibility = Visibility.Collapsed;
            TxtInput.Focus();
        }
    }

    public void SaveSession()
    {
        if (string.IsNullOrEmpty(_sessionId)) return;

        var completedSteps = new List<string>();
        foreach (var step in _steps)
            if (step.StatusColor == ColorComplete || step.StatusColor == ColorSkipped)
                completedSteps.Add(step.Name);

        var planStep = _steps.FirstOrDefault(s => s.Name == "Create Plan");
        var config = _config.Current ?? _config.Load();
        var taskForTitle = !string.IsNullOrWhiteSpace(_currentTask) ? _currentTask : TxtInput.Text;
        if (string.IsNullOrWhiteSpace(taskForTitle))
            taskForTitle = planStep?.Details ?? "";
        var title = string.IsNullOrWhiteSpace(taskForTitle) ? "Nova tarefa" : taskForTitle;
        if (title.Length > 60) title = title.Substring(0, 60) + "…";
        var data = new AgentSessionData
        {
            SessionId = _sessionId,
            SessionType = "agent",
            Title = title,
            ModelName = config.DefaultModel,
            WorkspacePath = config.WorkspacePath,
            History = new List<SessionMessage>(),
            MessageCount = 0,
            PlanText = planStep?.Details ?? "",
            CurrentStep = TxtStatus.Text,
            CompletedSteps = completedSteps,
            LastTask = !string.IsNullOrWhiteSpace(_currentTask) ? _currentTask : TxtInput.Text,
            LastError = StatusDot.Fill == ColorError ? TxtStatus.Text.Replace("Error: ", "") : ""
        };

        _sessions.SaveAgentSession(data);
    }

    public bool IsRunning => _isRunning;

    public void CancelExecution()
    {
        try { _cts?.Cancel(); } catch (ObjectDisposedException) { } catch { }
        try { KillProcessTree(_currentProcess); } catch { }
    }

    private void OnCancel(object sender, RoutedEventArgs e) => CancelExecution();

    private void OnDebugTimelineClose()
    {
        DebugTimeline.Visibility = Visibility.Collapsed;
    }
}
