using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.Net.Http;
using System.Net.Http.Json;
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

public class ChatMessage : System.ComponentModel.INotifyPropertyChanged
{
    private static readonly SolidColorBrush UserAvatarBg = CreateFrozen(0x4F, 0x6B, 0xED);
    private static readonly SolidColorBrush AssistantAvatarBg = CreateFrozen(0x2E, 0xCC, 0x71);
    private static readonly SolidColorBrush UserBubbleBg = CreateFrozen(0xE8, 0xEC, 0xFE);
    private static readonly SolidColorBrush AssistantBubbleBg = CreateFrozen(0xF0, 0xF2, 0xF5);
    private static readonly SolidColorBrush DefaultContentColor = CreateFrozen(0x1A, 0x1A, 0x2E);

    private static SolidColorBrush CreateFrozen(byte r, byte g, byte b)
    {
        var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
        brush.Freeze();
        return brush;
    }

    private string _role = "";
    private string _content = "";
    private string _thinking = "";
    private string _timestamp = "";

    public event System.ComponentModel.PropertyChangedEventHandler? PropertyChanged;

    private void OnPropertyChanged(string name) =>
        PropertyChanged?.Invoke(this, new System.ComponentModel.PropertyChangedEventArgs(name));

    public string Role
    {
        get => _role;
        set { _role = value; OnPropertyChanged(nameof(RoleLabel)); OnPropertyChanged(nameof(AvatarIcon)); OnPropertyChanged(nameof(AvatarBg)); OnPropertyChanged(nameof(RoleColor)); OnPropertyChanged(nameof(BubbleBg)); }
    }

    public string Content
    {
        get => _content;
        set { _content = value; OnPropertyChanged(nameof(Content)); }
    }

    private bool _thinkingExpanded = true;
    private bool _thinkingStreaming;

    public string Thinking
    {
        get => _thinking;
        set
        {
            if (_thinking == value) return;
            _thinking = value;
            OnPropertyChanged(nameof(Thinking));
            OnPropertyChanged(nameof(ThinkingVisibility));
            OnPropertyChanged(nameof(ThinkingContentVisibility));
        }
    }

    public bool ThinkingExpanded
    {
        get => _thinkingExpanded;
        set
        {
            if (_thinkingExpanded == value) return;
            _thinkingExpanded = value;
            OnPropertyChanged(nameof(ThinkingExpanded));
            OnPropertyChanged(nameof(ThinkingContentVisibility));
            OnPropertyChanged(nameof(ThinkingChevron));
        }
    }

    public bool IsThinkingStreaming
    {
        get => _thinkingStreaming;
        set
        {
            if (_thinkingStreaming == value) return;
            _thinkingStreaming = value;
            OnPropertyChanged(nameof(IsThinkingStreaming));
            OnPropertyChanged(nameof(ThinkingHeader));
            OnPropertyChanged(nameof(ThinkingChevron));
        }
    }

    public string Timestamp
    {
        get => _timestamp;
        set { _timestamp = value; OnPropertyChanged(nameof(Timestamp)); }
    }

    public string ThinkingLabel => Strings.Chat_ThinkingLabel;
    public Visibility ThinkingVisibility => string.IsNullOrEmpty(_thinking) ? Visibility.Collapsed : Visibility.Visible;
    public Visibility ThinkingContentVisibility => ThinkingExpanded ? Visibility.Visible : Visibility.Collapsed;
    public string ThinkingChevron => ThinkingExpanded ? "\uE70D" : "\uE70E"; // ChevronUp / ChevronDown
    public string ThinkingHeader => IsThinkingStreaming ? Strings.Chat_ThinkingLabel : $"{Strings.Chat_ThinkingLabel} \u2713";

    public string RoleLabel => Role == "user" ? Strings.Chat_You : Strings.Chat_Assistant;
    public string AvatarIcon => Role == "user" ? "\uE77B" : "\uE99A";
    public SolidColorBrush AvatarBg => Role == "user" ? UserAvatarBg : AssistantAvatarBg;
    public SolidColorBrush RoleColor => Role == "user" ? UserAvatarBg : AssistantAvatarBg;
    public SolidColorBrush BubbleBg => Role == "user" ? UserBubbleBg : AssistantBubbleBg;
    public SolidColorBrush ContentColor => DefaultContentColor;
}

public partial class ChatView : UserControl
{
    private readonly ObservableCollection<ChatMessage> _messages = new();
    private readonly List<Dictionary<string, string>> _history = new();
    private readonly ConfigService _config = App.ConfigService;
    private readonly SessionService _sessions = new();
    private readonly DispatcherTimer _autoSaveTimer;
    private readonly DispatcherTimer _liveMetricsTimer;
    private DispatcherTimer? _copyTimer;
    private int _streamTokenCount;
    private Stopwatch? _streamStopwatch;
    private int _lastPromptTokens;
    private int _lastCompletionTokens;
    private double _lastPromptMs;
    private double _lastGenerationMs;
    private double _lastPromptTps;
    private double _lastGenerationTps;
    private string _lastFinishReason = "";
    private HttpClient? _http;
    private CancellationTokenSource? _cts;
    private bool _isGenerating;
    private string _sessionId = "";

    private int _totalPromptTokens;
    private int _totalCompletionTokens;
    private int _totalTokens;
    private int _requestCount;

    private InferenceInspectorModel? _lastInspector;
    private bool _inspectorVisible;

    public ChatView()
    {
        InitializeComponent();
        MsgList.ItemsSource = _messages;
        _autoSaveTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(30) };
        _autoSaveTimer.Tick += (_, _) => SaveSession();
        _liveMetricsTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(250) };
        _liveMetricsTimer.Tick += (_, _) => UpdateLiveMetrics();
        Loaded += OnLoaded;
        Unloaded += OnUnloaded;
    }

    public void RestoreSession(string sessionId)
    {
        var data = _sessions.LoadChatSession(sessionId);
        if (data == null) return;

        _messages.Clear();
        _history.Clear();

        _sessionId = data.SessionId;
        _totalPromptTokens = data.TotalPromptTokens;
        _totalCompletionTokens = data.TotalCompletionTokens;
        _totalTokens = data.TotalTokens;
        _requestCount = data.RequestCount;
        _lastInspector = data.LastInspector;

        foreach (var msg in data.History)
        {
            _messages.Add(new ChatMessage
            {
                Role = msg.Role,
                Content = msg.Content,
                Thinking = msg.Thinking,
                Timestamp = msg.Timestamp
            });
            _history.Add(new Dictionary<string, string> { { "role", msg.Role }, { "content", msg.Content } });
        }

        if (_messages.Count > 0)
        {
            EmptyState.Visibility = Visibility.Collapsed;
            BtnClear.IsEnabled = true;
            BtnCopyAll.IsEnabled = true;
        }

        if (_totalTokens > 0)
            UpdateMetrics(0, 0, _totalTokens, 0, TimeSpan.Zero);

        if (_lastInspector != null)
            UpdateInspector(_lastInspector);

        ReportSessionId();
        App.LogService.Log(LogCategory.UI, $"Chat session restored: {sessionId} ({_messages.Count} messages)");
    }

    private void ReportSessionId()
    {
        if (Window.GetWindow(this) is MainWindow mainWindow)
            mainWindow.SetChatSessionId(_sessionId);
    }

    private void OnLoaded(object sender, RoutedEventArgs e)
    {
        Strings.LanguageChanged += RefreshLocalization;
        _autoSaveTimer.Start();

        if (Window.GetWindow(this) is MainWindow mainWindow)
        {
            var pendingId = mainWindow.GetPendingChatSessionId();
            if (!string.IsNullOrEmpty(pendingId))
                RestoreSession(pendingId);
        }

        if (string.IsNullOrEmpty(_sessionId))
        {
            _sessionId = _sessions.CreateNewSession("chat");
            var configInit = _config.Current ?? _config.Load();
            _sessions.SaveChatSession(new ChatSessionData
            {
                SessionId = _sessionId,
                ServerHost = configInit.ServerHost,
                ServerPort = configInit.ServerPort
            });
        }

        ReportSessionId();

        if (_inspectorVisible && _lastInspector != null)
            InspectorPanel.Visibility = Visibility.Visible;

        var config = _config.Load();
        var model = config.DefaultModel;
        if (string.IsNullOrEmpty(model))
        {
            TxtModelInfo.Text = Strings.Chat_ConfigureModelHint;
            TxtInput.IsEnabled = false;
        }
        else
        {
            TxtModelInfo.Text = string.Format(Strings.Chat_UsingModel, model);
            TxtInput.IsEnabled = true;
            TxtInput.Focus();
        }
    }

    private void OnUnloaded(object sender, RoutedEventArgs e)
    {
        _autoSaveTimer.Stop();
        _liveMetricsTimer.Stop();
        _copyTimer?.Stop();
        _copyTimer = null;
        SaveSession();
        Strings.LanguageChanged -= RefreshLocalization;
        var cts = System.Threading.Interlocked.Exchange(ref _cts, null);
        try { cts?.Cancel(); } catch { }
        // The generation task owns disposal of its CTS; keep _http for reuse.
    }

    private void RefreshLocalization()
    {
        TxtTitle.Text = Strings.Chat_Title;
        TxtEmptyTitle.Text = Strings.Chat_StartConversation;
        TxtEmptyHint.Text = Strings.Chat_TypeMessageHint;
        TxtLoadingLabel.Text = Strings.Chat_Assistant;
        TxtThinking.Text = Strings.Chat_Thinking;
        TxtCharCount.Text = string.Format(Strings.Chat_Chars, TxtInput.Text.Trim().Length);
        BtnClear.Content = Strings.Chat_Clear;
        BtnCancel.Content = Strings.Chat_Cancel;
        BtnSend.Content = Strings.Chat_Send;
        BtnCopyAll.Content = Strings.Chat_CopyAll;

        TxtInspectorTitle.Text = Strings.Inspector_Title;
        TxtInspectorToggle.Text = Strings.Inspector_Title;
        LblInspectorModel.Text = Strings.Inspector_Model;
        LblInspectorServer.Text = Strings.Inspector_Server;
        LblInspectorBackend.Text = Strings.Inspector_Backend;
        LblInspectorStopReason.Text = Strings.Inspector_StopReason;
        LblInspectorContextSize.Text = Strings.Inspector_ContextSize;
        LblInspectorRequests.Text = Strings.Inspector_RequestsSent;
        LblInspectorPromptTime.Text = Strings.Inspector_PromptTime;
        LblInspectorGenTime.Text = Strings.Inspector_GenerationTime;
        LblInspectorTotalTime.Text = Strings.Inspector_TotalTime;
        LblInspectorPromptTps.Text = Strings.Inspector_PromptTps;
        LblInspectorGenTps.Text = Strings.Inspector_GenerationTps;
        LblInspectorPromptTokens.Text = Strings.Inspector_PromptTokens;
        LblInspectorCompletionTokens.Text = Strings.Inspector_CompletionTokens;
        LblInspectorTotalTokens.Text = Strings.Inspector_TotalTokens;
        LblInspectorThreads.Text = Strings.Inspector_NThreads;
        LblInspectorGpuLayers.Text = Strings.Inspector_NGpuLayers;
        LblInspectorBatchSize.Text = Strings.Inspector_BatchSize;
        LblInspectorUBatch.Text = Strings.Inspector_UBatch;
        LblInspectorFlashAttn.Text = Strings.Inspector_FlashAttention;
        LblInspectorSeed.Text = Strings.Inspector_Seed;
        LblInspectorTemperature.Text = Strings.Inspector_Temperature;
        LblInspectorTopK.Text = Strings.Inspector_TopK;
        LblInspectorTopP.Text = Strings.Inspector_TopP;
        LblInspectorMinP.Text = Strings.Inspector_MinP;
    }

    private string GetBaseUrl()
    {
        var config = _config.Current ?? _config.Load();
        var host = string.IsNullOrWhiteSpace(config.ServerHost) ? "127.0.0.1" : config.ServerHost.Trim();
        if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$"))
            host = "127.0.0.1";
        var port = config.ServerPort >= 1 && config.ServerPort <= 65535 ? config.ServerPort : 8080;
        return $"http://{host}:{port}";
    }

    private void OnInputKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter && Keyboard.Modifiers != ModifierKeys.Shift)
        {
            e.Handled = true;
            OnSend(sender, new RoutedEventArgs());
        }
    }

    private void OnInputChanged(object sender, TextChangedEventArgs e)
    {
        var hasText = TxtInput.Text.Trim().Length > 0;
        TxtCharCount.Text = string.Format(Strings.Chat_Chars, TxtInput.Text.Trim().Length);
        BtnSend.IsEnabled = hasText && !_isGenerating;
    }

    private void OnSend(object sender, RoutedEventArgs e)
    {
        var text = TxtInput.Text.Trim();
        if (string.IsNullOrEmpty(text) || _isGenerating) return;

        AddMessage("user", text);
        TxtInput.Text = "";
        _ = GenerateResponseAsync();
    }

    private async Task GenerateResponseAsync()
    {
        if (_isGenerating) return;

        _isGenerating = true;
        UpdateUiState();

        var configTimeout = _config.Current?.Timeout ?? 30;
        if (configTimeout <= 0) configTimeout = 30;
        var generationCts = new CancellationTokenSource();
        _cts = generationCts;
        using var timeoutCts = new CancellationTokenSource(TimeSpan.FromSeconds(configTimeout));
        using var linkedCts = CancellationTokenSource.CreateLinkedTokenSource(generationCts.Token, timeoutCts.Token);
        var ct = linkedCts.Token;

        // Single reused HttpClient with infinite timeout; per-request timeout via linked CTS
        _http ??= new HttpClient { Timeout = Timeout.InfiniteTimeSpan };
        _streamTokenCount = 0;
        _streamStopwatch = null;
        _lastPromptTokens = 0;
        _lastCompletionTokens = 0;
        _lastPromptMs = 0;
        _lastGenerationMs = 0;
        _lastPromptTps = 0;
        _lastGenerationTps = 0;
        _lastFinishReason = "";

        ChatMessage? streamMsg = null;
        var thinkingSb = new System.Text.StringBuilder();
        var contentSb = new System.Text.StringBuilder();
        var sw = Stopwatch.StartNew();

        try
        {
            var config = _config.Current ?? _config.Load();
            var url = $"{GetBaseUrl()}/v1/chat/completions";

            var request = new
            {
                model = config.DefaultModel,
                messages = _history.ToArray(),
                stream = true,
                stream_options = new { include_usage = true },
                temperature = 0.7,
                top_k = 40,
                top_p = 0.9,
                min_p = 0.05,
                seed = -1
            };

            using var response = await _http.PostAsJsonAsync(url, request, ct);
            response.EnsureSuccessStatusCode();

            using var body = await response.Content.ReadAsStreamAsync(ct);
            using var reader = new System.IO.StreamReader(body);

            _liveMetricsTimer.Start();

            string? line;
            while ((line = await reader.ReadLineAsync(ct)) != null)
            {
                if (!line.StartsWith("data:", StringComparison.Ordinal)) continue;
                var data = line.Substring(5).Trim();
                if (data == "[DONE]") break;

                using var doc = JsonDocument.Parse(data);
                var root = doc.RootElement;

                if (root.TryGetProperty("usage", out _))
                {
                    HandleFinalChunk(root);
                    continue;
                }

                if (!root.TryGetProperty("choices", out var choices) || choices.GetArrayLength() == 0) continue;
                var choice = choices[0];

                var finishReason = choice.TryGetProperty("finish_reason", out var fr) && fr.ValueKind == JsonValueKind.String
                    ? fr.GetString() ?? ""
                    : "";

                if (choice.TryGetProperty("delta", out var delta))
                {
                    var hasContent = false;

                    if (delta.TryGetProperty("content", out var cc) && cc.ValueKind == JsonValueKind.String)
                    {
                        var chunk = cc.GetString();
                        if (!string.IsNullOrEmpty(chunk))
                        {
                            contentSb.Append(chunk);
                            _streamTokenCount++;
                            hasContent = true;
                        }
                    }

                    // Thinking may come in several fields (qwen: reasoning_content, deepseek: reasoning, others: thought)
                    string? thinkingChunk = null;
                    if (delta.TryGetProperty("reasoning_content", out var rc) && rc.ValueKind == JsonValueKind.String)
                        thinkingChunk = rc.GetString();
                    else if (delta.TryGetProperty("reasoning", out var rc2) && rc2.ValueKind == JsonValueKind.String)
                        thinkingChunk = rc2.GetString();
                    else if (delta.TryGetProperty("thought", out var th) && th.ValueKind == JsonValueKind.String)
                        thinkingChunk = th.GetString();
                    else if (delta.TryGetProperty("thinking", out var tk) && tk.ValueKind == JsonValueKind.String)
                        thinkingChunk = tk.GetString();

                    if (!string.IsNullOrEmpty(thinkingChunk))
                        thinkingSb.Append(thinkingChunk);

                    // Also handle <think> tags inside content (some models embed thinking in content)
                    if (hasContent)
                    {
                        var currentContent = contentSb.ToString();
                        var thinkStart = currentContent.IndexOf("<think>", StringComparison.OrdinalIgnoreCase);
                        var thinkEnd = currentContent.IndexOf("</think>", StringComparison.OrdinalIgnoreCase);
                        if (thinkStart >= 0 && thinkEnd > thinkStart)
                        {
                            var extracted = currentContent.Substring(thinkStart + 7, thinkEnd - thinkStart - 7);
                            if (thinkingSb.Length == 0)
                                thinkingSb.Append(extracted);
                            contentSb.Clear();
                            contentSb.Append(currentContent.Substring(thinkEnd + 8).TrimStart());
                            hasContent = contentSb.Length > 0;
                        }
                        else if (thinkStart >= 0 && thinkEnd < 0)
                        {
                            // Still inside <think> block — treat upcoming content as thinking until closing tag
                            var afterThink = currentContent.Substring(thinkStart + 7);
                            thinkingSb.Append(afterThink);
                            contentSb.Clear();
                            contentSb.Append(currentContent.Substring(0, thinkStart));
                            hasContent = false;
                        }
                    }

                    if (hasContent && _streamStopwatch == null)
                        _streamStopwatch = Stopwatch.StartNew();

                    if (streamMsg == null && (_streamTokenCount > 0 || thinkingSb.Length > 0))
                    {
                        streamMsg = AddMessage("assistant", "", "", addToHistory: false);
                        streamMsg.ThinkingExpanded = true;
                        LoadingIndicator.Visibility = Visibility.Collapsed;
                    }

                    if (streamMsg != null)
                    {
                        // Extract final think tags for display
                        var rawThinking = thinkingSb.ToString();
                        var rawContent = contentSb.ToString();
                        // Check if content still has think tags on final update
                        var tStart = rawContent.IndexOf("<think>", StringComparison.OrdinalIgnoreCase);
                        var tEnd = rawContent.IndexOf("</think>", StringComparison.OrdinalIgnoreCase);
                        if (tStart >= 0 && tEnd > tStart)
                        {
                            rawThinking = rawContent.Substring(tStart + 7, tEnd - tStart - 7);
                            rawContent = rawContent.Substring(tEnd + 8).TrimStart();
                        }
                        streamMsg.IsThinkingStreaming = thinkingSb.Length > 0 && hasContent == false;
                        streamMsg.Content = rawContent;
                        streamMsg.Thinking = rawThinking;
                        if (!string.IsNullOrEmpty(rawThinking) && streamMsg.ThinkingExpanded == false && hasContent == false)
                            streamMsg.ThinkingExpanded = true;
                    }
                }

                if (!string.IsNullOrEmpty(finishReason) && _lastFinishReason.Length == 0)
                {
                    _lastFinishReason = finishReason;
                    if (streamMsg == null && (contentSb.Length > 0 || thinkingSb.Length > 0))
                    {
                        streamMsg = AddMessage("assistant", "", "", addToHistory: false);
                        streamMsg.ThinkingExpanded = true;
                        LoadingIndicator.Visibility = Visibility.Collapsed;
                    }
                    if (streamMsg != null)
                    {
                        var finalContent = contentSb.ToString();
                        var finalThinking = thinkingSb.ToString();
                        // Handle <think> tags in final content
                        var ts = finalContent.IndexOf("<think>", StringComparison.OrdinalIgnoreCase);
                        var te = finalContent.IndexOf("</think>", StringComparison.OrdinalIgnoreCase);
                        if (ts >= 0 && te > ts)
                        {
                            finalThinking = finalContent.Substring(ts + 7, te - ts - 7);
                            finalContent = finalContent.Substring(te + 8).TrimStart();
                        }
                        streamMsg.IsThinkingStreaming = false;
                        streamMsg.Content = finalContent;
                        streamMsg.Thinking = finalThinking;
                    }
                }

                UpdateLiveMetrics();
            }

            sw.Stop();
            // Finalize thinking: mark streaming done
            if (streamMsg != null)
                streamMsg.IsThinkingStreaming = false;

            if (streamMsg != null || contentSb.Length > 0 || thinkingSb.Length > 0)
            {
                if (streamMsg == null)
                    streamMsg = AddMessage("assistant", "", "", addToHistory: false);

                var finalContent = contentSb.ToString();
                var finalThinking = thinkingSb.ToString();
                var ts = finalContent.IndexOf("<think>", StringComparison.OrdinalIgnoreCase);
                var te = finalContent.IndexOf("</think>", StringComparison.OrdinalIgnoreCase);
                if (ts >= 0 && te > ts)
                {
                    finalThinking = finalContent.Substring(ts + 7, te - ts - 7);
                    finalContent = finalContent.Substring(te + 8).TrimStart();
                }
                streamMsg.IsThinkingStreaming = false;
                streamMsg.Content = finalContent;
                streamMsg.Thinking = finalThinking;
                _history.Add(new Dictionary<string, string> { { "role", "assistant" }, { "content", finalContent } });
                BtnClear.IsEnabled = true;
                BtnCopyAll.IsEnabled = true;
                SaveSession();
            }
            else
            {
                AddMessage("assistant", Strings.Chat_NoResponse);
            }

            FinalizeMetrics(sw, contentSb.Length);
        }
        catch (OperationCanceledException)
        {
            if (timeoutCts.IsCancellationRequested && !generationCts.IsCancellationRequested)
            {
                AddMessage("assistant", string.Format(Strings.Chat_ErrorMsg, $"Timeout after {configTimeout}s"));
            }
            else if (streamMsg != null && contentSb.Length > 0)
            {
                streamMsg.Content = contentSb.ToString();
                streamMsg.Thinking = thinkingSb.ToString();
                _history.Add(new Dictionary<string, string> { { "role", "assistant" }, { "content", contentSb.ToString() } });
                SaveSession();
            }
            else
            {
                AddMessage("assistant", Strings.Chat_GenerationCancelled);
            }
        }
        catch (HttpRequestException ex)
        {
            AddMessage("assistant", string.Format(Strings.Chat_ConnectionError, ex.Message, GetBaseUrl()));
        }
        catch (Exception ex)
        {
            AddMessage("assistant", string.Format(Strings.Chat_ErrorMsg, ex.Message));
        }
        finally
        {
            _liveMetricsTimer.Stop();
            _streamStopwatch = null;
            if (ReferenceEquals(_cts, generationCts))
                _cts = null;
            try { generationCts.Dispose(); } catch { }
            _isGenerating = false;
            UpdateUiState();
        }
    }

    private void HandleFinalChunk(JsonElement root)
    {
        if (root.TryGetProperty("usage", out var usage))
        {
            if (usage.TryGetProperty("prompt_tokens", out var pt)) _lastPromptTokens = pt.GetInt32();
            if (usage.TryGetProperty("completion_tokens", out var ct)) _lastCompletionTokens = ct.GetInt32();
        }

        if (root.TryGetProperty("timings", out var timings))
        {
            if (timings.TryGetProperty("prompt_ms", out var pms)) _lastPromptMs = pms.GetDouble();
            if (timings.TryGetProperty("predicted_ms", out var gms)) _lastGenerationMs = gms.GetDouble();
            if (timings.TryGetProperty("prompt_per_second", out var pps)) _lastPromptTps = pps.GetDouble();
            if (timings.TryGetProperty("predicted_per_second", out var gps)) _lastGenerationTps = gps.GetDouble();
            if (timings.TryGetProperty("prompt_n", out var pn)) _lastPromptTokens = pn.GetInt32();
            if (timings.TryGetProperty("predicted_n", out var gn)) _lastCompletionTokens = gn.GetInt32();
        }

        if (root.TryGetProperty("choices", out var choices) && choices.GetArrayLength() > 0 &&
            choices[0].TryGetProperty("finish_reason", out var fr) && fr.ValueKind == JsonValueKind.String)
        {
            var value = fr.GetString() ?? "";
            if (_lastFinishReason.Length == 0 && !string.IsNullOrEmpty(value))
                _lastFinishReason = value;
        }
    }

    private void FinalizeMetrics(Stopwatch sw, int streamedTokens)
    {
        var config = _config.Current ?? _config.Load();

        var completionTokens = _lastCompletionTokens > 0 ? _lastCompletionTokens : streamedTokens;
        var promptTokens = _lastPromptTokens;
        var totalTokens = promptTokens + completionTokens;

        _totalPromptTokens += promptTokens;
        _totalCompletionTokens += completionTokens;
        _totalTokens += totalTokens;
        _requestCount++;

        var genMs = _lastGenerationMs > 0
            ? _lastGenerationMs
            : (_streamStopwatch?.Elapsed.TotalMilliseconds ?? sw.Elapsed.TotalMilliseconds);
        var genTps = _lastGenerationTps > 0
            ? _lastGenerationTps
            : (genMs > 0 ? completionTokens / (genMs / 1000.0) : 0);
        var promptMs = _lastPromptMs;
        var promptTps = _lastPromptTps > 0
            ? _lastPromptTps
            : (promptMs > 0 ? promptTokens / (promptMs / 1000.0) : 0);

        var metrics = new InferenceInspectorModel
        {
            ModelName = config.DefaultModel,
            Backend = "llama.cpp",
            ServerEndpoint = GetBaseUrl(),
            ContextSize = config.Timeout > 0 ? $"{config.Timeout}s timeout" : Strings.Inspector_NotAvailable,
            StopReason = string.IsNullOrEmpty(_lastFinishReason) ? "stop" : _lastFinishReason,
            NThreads = 4,
            NGpuLayers = 0,
            BatchSize = 512,
            UBatch = 512,
            FlashAttention = false,
            Temperature = 0.7,
            TopK = 40,
            TopP = 0.9,
            MinP = 0.05,
            Seed = -1,
            RequestsSent = _requestCount,
            PromptTokens = promptTokens,
            CompletionTokens = completionTokens,
            TotalTokens = totalTokens,
            PromptTimeMs = promptMs,
            GenerationTimeMs = genMs,
            TotalTimeMs = promptMs + genMs,
            PromptTokensPerSec = promptTps,
            GenerationTokensPerSec = genTps
        };

        var elapsed = sw.Elapsed.TotalSeconds;
        var tps = elapsed > 0 ? completionTokens / elapsed : 0;
        UpdateMetrics(promptTokens, completionTokens, totalTokens, tps, sw.Elapsed);

        _lastInspector = metrics;
        UpdateInspector(metrics);

        if (_inspectorVisible)
            InspectorPanel.Visibility = Visibility.Visible;
    }

    private void UpdateLiveMetrics()
    {
        if (_streamStopwatch == null) return;

        MetricsBar.Visibility = Visibility.Visible;
        TxtMetricPromptTokens.Text = string.Format(Strings.Chat_MetricPrompt, _totalPromptTokens);
        TxtMetricCompletionTokens.Text = string.Format(Strings.Chat_MetricCompletion, _streamTokenCount);
        TxtMetricTotalTokens.Text = string.Format(Strings.Chat_MetricTotal, _totalTokens + _streamTokenCount);
        var elapsed = _streamStopwatch.Elapsed.TotalSeconds;
        var tps = elapsed > 0 ? _streamTokenCount / elapsed : 0;
        TxtMetricTokensPerSec.Text = string.Format(Strings.Chat_MetricTps, tps.ToString("F1"));
        TxtMetricDuration.Text = string.Format(Strings.Chat_MetricDuration, elapsed.ToString("F1"));
    }

    private ChatMessage AddMessage(string role, string content, string thinking = "", bool addToHistory = true)
    {
        var time = DateTime.Now.ToString("HH:mm");
        var msg = new ChatMessage { Role = role, Content = content, Thinking = thinking, Timestamp = time };
        if (!Dispatcher.CheckAccess())
            Dispatcher.BeginInvoke(new Action(() => _messages.Add(msg)));
        else
            _messages.Add(msg);

        if (addToHistory)
            _history.Add(new Dictionary<string, string> { { "role", role }, { "content", content } });

        EmptyState.Visibility = Visibility.Collapsed;

        if (content.Length > 0)
        {
            BtnClear.IsEnabled = true;
            BtnCopyAll.IsEnabled = true;
        }

        if (addToHistory)
            SaveSession();

        if (Window.GetWindow(this) is MainWindow mainWindow)
        {
            mainWindow.IncrementMessageCount();
        }

        Dispatcher.BeginInvoke(new Action(() =>
        {
            MsgScroller.ScrollToEnd();
        }));

        return msg;
    }

    private void UpdateUiState()
    {
        BtnSend.IsEnabled = !_isGenerating && TxtInput.Text.Trim().Length > 0;
        BtnClear.IsEnabled = !_isGenerating && _messages.Count > 0;
        BtnCopyAll.IsEnabled = !_isGenerating && _messages.Count > 0;
        TxtInput.IsEnabled = !_isGenerating;

        if (_isGenerating)
        {
            BtnSend.Visibility = Visibility.Collapsed;
            BtnCancel.Visibility = Visibility.Visible;
            LoadingIndicator.Visibility = Visibility.Visible;
            TxtInput.Text = "";
        }
        else
        {
            BtnSend.Visibility = Visibility.Visible;
            BtnCancel.Visibility = Visibility.Collapsed;
            LoadingIndicator.Visibility = Visibility.Collapsed;
            TxtInput.Focus();
        }
    }

    private void OnCancel(object sender, RoutedEventArgs e)
    {
        _cts?.Cancel();
    }

    private void OnCopyAll(object sender, RoutedEventArgs e)
    {
        if (_messages.Count == 0) return;

        var sb = new System.Text.StringBuilder();
        foreach (var msg in _messages)
        {
            var role = msg.RoleLabel;
            if (!string.IsNullOrEmpty(msg.Timestamp))
                sb.AppendLine($"{role} ({msg.Timestamp})");
            else
                sb.AppendLine(role);
            sb.AppendLine(msg.Content);
            sb.AppendLine();
        }

        try
        {
            Clipboard.SetText(sb.ToString().TrimEnd());
            App.LogService.Log(LogCategory.UI, $"Chat copied to clipboard ({_messages.Count} messages)");
        }
        catch (Exception ex)
        {
            App.LogService.Log(LogCategory.Error, $"Failed to copy chat to clipboard: {ex.Message}");
            return;
        }

        var original = BtnCopyAll.Content;
        BtnCopyAll.Content = Strings.Chat_CopyAllCopied;
        _copyTimer?.Stop();
        _copyTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
        _copyTimer.Tick += (_, _) =>
        {
            _copyTimer?.Stop();
            try { BtnCopyAll.Content = original; } catch { }
        };
        _copyTimer.Start();
    }

    private void OnClear(object sender, RoutedEventArgs e)
    {
        if (_isGenerating) return;

        var result = MessageBox.Show(
            Strings.Chat_ClearConfirm,
            Strings.Chat_ClearTitle,
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (result == MessageBoxResult.Yes)
        {
            _messages.Clear();
            _history.Clear();
            _totalPromptTokens = 0;
            _totalCompletionTokens = 0;
            _totalTokens = 0;
            _requestCount = 0;
            _lastInspector = null;
            _sessionId = _sessions.CreateNewSession("chat");
            _sessions.SaveChatSession(new ChatSessionData
            {
                SessionId = _sessionId,
                ServerHost = (_config.Current ?? _config.Load()).ServerHost,
                ServerPort = (_config.Current ?? _config.Load()).ServerPort
            });
            ReportSessionId();
            EmptyState.Visibility = Visibility.Visible;
            MetricsBar.Visibility = Visibility.Collapsed;
            InspectorPanel.Visibility = Visibility.Collapsed;
            _inspectorVisible = false;
            BtnClear.IsEnabled = false;
            BtnCopyAll.IsEnabled = false;
            App.LogService.Log(LogCategory.UI, "Chat history cleared");
        }
    }

    private void SaveSession()
    {
        if (string.IsNullOrEmpty(_sessionId)) return;

        var history = new List<SessionMessage>();
        foreach (var msg in _messages)
            history.Add(new SessionMessage { Role = msg.Role, Content = msg.Content, Thinking = msg.Thinking, Timestamp = msg.Timestamp });

        var config = _config.Current ?? _config.Load();
        var data = new ChatSessionData
        {
            SessionId = _sessionId,
            History = history,
            ModelName = config.DefaultModel,
            WorkspacePath = config.WorkspacePath,
            ServerHost = config.ServerHost,
            ServerPort = config.ServerPort,
            TotalPromptTokens = _totalPromptTokens,
            TotalCompletionTokens = _totalCompletionTokens,
            TotalTokens = _totalTokens,
            RequestCount = _requestCount,
            LastInspector = _lastInspector,
            MessageCount = _messages.Count
        };

        _sessions.SaveChatSession(data);
    }

    private void UpdateMetrics(int promptTokens, int completionTokens, int totalTokens, double tokensPerSec, TimeSpan duration)
    {
        MetricsBar.Visibility = Visibility.Visible;

        TxtMetricPromptTokens.Text = string.Format(Strings.Chat_MetricPrompt, promptTokens);
        TxtMetricCompletionTokens.Text = string.Format(Strings.Chat_MetricCompletion, completionTokens);
        TxtMetricTotalTokens.Text = string.Format(Strings.Chat_MetricTotal, _totalTokens);
        TxtMetricTokensPerSec.Text = string.Format(Strings.Chat_MetricTps, tokensPerSec.ToString("F1"));
        TxtMetricDuration.Text = string.Format(Strings.Chat_MetricDuration, duration.TotalSeconds.ToString("F1"));
    }

    private void UpdateInspector(InferenceInspectorModel m)
    {
        var na = Strings.Inspector_NotAvailable;

        TxtInspectorSubtitle.Text = m.ModelName;

        ValInspectorModel.Text = string.IsNullOrEmpty(m.ModelName) ? na : m.ModelName;
        ValInspectorServer.Text = string.IsNullOrEmpty(m.ServerEndpoint) ? na : m.ServerEndpoint;
        ValInspectorBackend.Text = string.IsNullOrEmpty(m.Backend) ? na : m.Backend;
        ValInspectorStopReason.Text = string.IsNullOrEmpty(m.StopReason) ? na : m.StopReason;
        ValInspectorContextSize.Text = string.IsNullOrEmpty(m.ContextSize) ? na : m.ContextSize;
        ValInspectorRequests.Text = m.RequestsSent.ToString();

        ValInspectorPromptTime.Text = m.PromptTimeMs > 0 ? $"{m.PromptTimeMs:F1} ms" : na;
        ValInspectorGenTime.Text = m.GenerationTimeMs > 0 ? $"{m.GenerationTimeMs:F1} ms" : na;
        ValInspectorTotalTime.Text = m.TotalTimeMs > 0 ? $"{m.TotalTimeMs:F1} ms" : na;
        ValInspectorPromptTps.Text = m.PromptTokensPerSec > 0 ? $"{m.PromptTokensPerSec:F1} tok/s" : na;
        ValInspectorGenTps.Text = m.GenerationTokensPerSec > 0 ? $"{m.GenerationTokensPerSec:F1} tok/s" : na;

        ValInspectorPromptTokens.Text = m.PromptTokens > 0 ? m.PromptTokens.ToString() : na;
        ValInspectorCompletionTokens.Text = m.CompletionTokens > 0 ? m.CompletionTokens.ToString() : na;
        ValInspectorTotalTokens.Text = m.TotalTokens > 0 ? m.TotalTokens.ToString() : na;

        ValInspectorThreads.Text = m.NThreads > 0 ? m.NThreads.ToString() : na;
        ValInspectorGpuLayers.Text = m.NGpuLayers >= 0 ? m.NGpuLayers.ToString() : na;
        ValInspectorBatchSize.Text = m.BatchSize > 0 ? m.BatchSize.ToString() : na;
        ValInspectorUBatch.Text = m.UBatch > 0 ? m.UBatch.ToString() : na;
        ValInspectorFlashAttn.Text = m.FlashAttention ? "ON" : "OFF";
        ValInspectorSeed.Text = m.Seed >= 0 ? m.Seed.ToString() : "-1 (random)";

        ValInspectorTemperature.Text = m.Temperature.ToString("F2");
        ValInspectorTopK.Text = m.TopK.ToString();
        ValInspectorTopP.Text = m.TopP.ToString("F2");
        ValInspectorMinP.Text = m.MinP.ToString("F2");
    }

    private void OnToggleInspector(object sender, RoutedEventArgs e)
    {
        _inspectorVisible = !_inspectorVisible;

        if (_inspectorVisible && _lastInspector != null)
        {
            InspectorPanel.Visibility = Visibility.Visible;
            TxtInspectorToggle.Text = Strings.Inspector_Title;
        }
        else
        {
            InspectorPanel.Visibility = Visibility.Collapsed;
        }
    }

    private void OnInspectorClose(object sender, RoutedEventArgs e)
    {
        _inspectorVisible = false;
        InspectorPanel.Visibility = Visibility.Collapsed;
    }

    private void OnToggleThinking(object sender, RoutedEventArgs e)
    {
        if (sender is FrameworkElement fe && fe.DataContext is ChatMessage msg)
            msg.ThinkingExpanded = !msg.ThinkingExpanded;
        else if (sender is Button btn && btn.DataContext is ChatMessage msg2)
            msg2.ThinkingExpanded = !msg2.ThinkingExpanded;
    }

    private void OnDebugTimelineClose()
    {
    }
}
