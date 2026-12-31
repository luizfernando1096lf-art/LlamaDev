using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using LlamaDev.UI.Core.Helpers;
using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Services;

public class ServerProcessService
{
    private static readonly Lazy<ServerProcessService> _instance = new(() => new ServerProcessService());
    public static ServerProcessService Instance => _instance.Value;

    private Process? _serverProcess;
    private DateTime? _startTime;
    private readonly StringBuilder _logBuffer = new();
    private readonly object _logLock = new();
    private readonly object _processLock = new();
    private static readonly HttpClient _probeClient = new() { Timeout = TimeSpan.FromSeconds(2) };
    private static readonly Regex HostRegex = new(@"^[a-zA-Z0-9\-.]+$", RegexOptions.Compiled);
    private readonly Lazy<Task<int?>> _vramProbe = new(() => Task.Run(DetectCudaVramMb), LazyThreadSafetyMode.ExecutionAndPublication);

    public ServerProcessService()
    {
        // Warm up the nvidia-smi probe in the background so Start() never blocks the UI thread.
        _ = _vramProbe.Value;
    }

    public event Action? StatusChanged;

    public bool IsRunning
    {
        get { lock (_processLock) return _serverProcess != null && !_serverProcess.HasExited; }
    }
    public int? ProcessId
    {
        get { lock (_processLock) return _serverProcess?.Id; }
    }
    public DateTime? StartTime => _startTime;
    public string Logs
    {
        get { lock (_logLock) return _logBuffer.ToString(); }
    }

    public void Start(AppConfig config)
    {
        lock (_processLock)
        {
            if (_serverProcess != null && !_serverProcess.HasExited) return;

            var backendPath = config.BackendPath?.Trim() ?? "";
            if (string.IsNullOrWhiteSpace(backendPath) || !File.Exists(backendPath))
            {
                AppendLog($"Backend not found: {backendPath}");
                StatusChanged?.Invoke();
                return;
            }
            if (!backendPath.EndsWith(".exe", StringComparison.OrdinalIgnoreCase))
            {
                AppendLog($"Backend must be .exe: {backendPath}");
                StatusChanged?.Invoke();
                return;
            }

            var host = ValidateHost(config.ServerHost);
            var port = ValidatePort(config.ServerPort);
            if (host == null || port == null)
            {
                AppendLog($"Invalid host/port: {config.ServerHost}:{config.ServerPort}");
                StatusChanged?.Invoke();
                return;
            }

            var args = BuildArgs(config, host, port.Value);
            var modelPathForLog = ResolveModelPath(config);
            // Validate model path if present
            if (!string.IsNullOrEmpty(modelPathForLog) && !IsModelPathSafe(config, modelPathForLog))
            {
                AppendLog($"Model path rejected (outside models folder): {modelPathForLog}");
                StatusChanged?.Invoke();
                return;
            }

            var process = new Process
            {
                StartInfo = new ProcessStartInfo
                {
                    FileName = backendPath,
                    UseShellExecute = false,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true,
                    CreateNoWindow = true,
                    WorkingDirectory = Path.GetDirectoryName(backendPath) ?? ""
                },
                EnableRaisingEvents = true
            };
            // Use ArgumentList to avoid shell injection
            foreach (var a in args)
                process.StartInfo.ArgumentList.Add(a);

            process.OutputDataReceived += OnProcessOutput;
            process.ErrorDataReceived += OnProcessError;
            process.Exited += OnProcessExited;
            _serverProcess = process;

            try
            {
                if (!process.Start())
                {
                    AppendLog("Failed to start server process.");
                    _serverProcess = null;
                    process.Dispose();
                    StatusChanged?.Invoke();
                    return;
                }

                process.BeginOutputReadLine();
                process.BeginErrorReadLine();

                _startTime = DateTime.Now;
                lock (_logLock) _logBuffer.Clear();

                AppendLog($"Starting on {host}:{port}");
                AppendLog($"Executable: {System.IO.Path.GetFileName(backendPath)}");
                AppendLog($"Args count: {args.Count}");

                StatusChanged?.Invoke();
            }
            catch (Exception ex)
            {
                AppendLog($"Error starting server: {ex.Message}");
                try { process.Dispose(); } catch { }
                if (ReferenceEquals(_serverProcess, process))
                    _serverProcess = null;
                _startTime = null;
                StatusChanged?.Invoke();
            }
        }
    }

    public void Stop()
    {
        Process? toDispose = null;
        lock (_processLock)
        {
            if (_serverProcess == null) return;
            toDispose = _serverProcess;
            try
            {
                AppendLog("Stopping...");
                if (!toDispose.HasExited)
                    toDispose.Kill(entireProcessTree: true);
                AppendLog("Stopped");
            }
            catch (Exception ex)
            {
                AppendLog($"Error stopping: {ex.Message}");
            }
            finally
            {
                _serverProcess = null;
                _startTime = null;
            }
        }
        try { toDispose?.Dispose(); } catch { }
        StatusChanged?.Invoke();
    }

    public void Restart(AppConfig config)
    {
        Stop();
        Start(config);
    }

    public async Task<bool> ProbeAsync(AppConfig config)
    {
        if (IsRunning) return true;

        try
        {
            var host = ValidateHost(config.ServerHost);
            var port = ValidatePort(config.ServerPort);
            if (host == null || port == null) return false;
            // Only allow localhost probe to prevent SSRF
            if (!IsLocalHost(host)) return false;

            using var response = await _probeClient.GetAsync($"http://{host}:{port}/health");
            return response.IsSuccessStatusCode;
        }
        catch
        {
            return false;
        }
    }

    private static string? ValidateHost(string? host)
    {
        if (string.IsNullOrWhiteSpace(host)) return "127.0.0.1";
        host = host.Trim();
        if (host.Length > 253) return null;
        if (!HostRegex.IsMatch(host)) return null;
        return host;
    }

    private static int? ValidatePort(int port)
    {
        if (port < 1 || port > 65535) return null;
        return port;
    }

    private static bool IsLocalHost(string host)
    {
        return host.Equals("127.0.0.1", StringComparison.OrdinalIgnoreCase)
            || host.Equals("localhost", StringComparison.OrdinalIgnoreCase)
            || host.Equals("::1", StringComparison.OrdinalIgnoreCase);
    }

    private static bool IsModelPathSafe(AppConfig config, string modelPath)
    {
        if (string.IsNullOrWhiteSpace(config.ModelsFolder)) return true;
        return PathSafety.IsWithinDirectory(modelPath, config.ModelsFolder);
    }

    private List<string> BuildArgs(AppConfig config, string host, int port)
    {
        var args = new List<string>();

        args.Add("--host");
        args.Add(host);
        args.Add("--port");
        args.Add(port.ToString(CultureInfo.InvariantCulture));

        var modelPath = ResolveModelPath(config);
        if (!string.IsNullOrEmpty(modelPath) && IsModelPathSafe(config, modelPath))
        {
            args.Add("-m");
            args.Add(modelPath);
        }

        var byId = LlamaParamCatalog.GetAll().ToDictionary(p => p.Id);
        var skip = new HashSet<string>
        {
            "server_host", "server_port", "model_path", "timeout", "ctx_size"
        };

        var gpuLayersConfigured = config.LlamaCppParams?.ContainsKey("n_gpu_layers") == true;
        if (!gpuLayersConfigured)
            AddAutoGpuLayers(args, config.BackendPath);

        if (config.LlamaCppParams != null)
        {
            foreach (var (key, element) in config.LlamaCppParams)
            {
                if (skip.Contains(key)) continue;
                if (!byId.TryGetValue(key, out var param)) continue;
                // Validate param flag
                if (string.IsNullOrWhiteSpace(param.Flag) || !param.Flag.StartsWith("--")) continue;

                switch (element.ValueKind)
                {
                    case JsonValueKind.String:
                        var str = element.GetString();
                        if (!string.IsNullOrEmpty(str))
                        {
                            // Reject string values that look like flags (injection)
                            if (str.TrimStart().StartsWith("-")) continue;
                            args.Add(param.Flag);
                            args.Add(str);
                        }
                        break;
                    case JsonValueKind.Number:
                        args.Add(param.Flag);
                        args.Add(element.GetRawText());
                        break;
                    case JsonValueKind.True:
                    case JsonValueKind.False:
                        if (param.DataType == LlamaParamDataType.Bool)
                        {
                            if (element.GetBoolean())
                                args.Add(param.Flag);
                        }
                        else
                        {
                            args.Add(param.Flag);
                            args.Add(element.GetBoolean() ? "true" : "false");
                        }
                        break;
                }
            }
        }

        return args;
    }

    private void AddAutoGpuLayers(List<string> args, string backendPath)
    {
        if (string.IsNullOrWhiteSpace(backendPath)) return;

        try
        {
            var dir = Path.GetDirectoryName(backendPath);
            if (string.IsNullOrEmpty(dir) || !File.Exists(Path.Combine(dir, "ggml-cuda.dll")))
                return;

            var probe = _vramProbe.Value;
            int? vramMb = null;
            if (probe.IsCompleted)
            {
                if (!probe.IsCompletedSuccessfully) return;
                vramMb = probe.Result;
            }
            else if (probe.Wait(TimeSpan.FromMilliseconds(300)) && probe.IsCompletedSuccessfully)
            {
                vramMb = probe.Result;
            }
            else
            {
                // Probe still running: skip auto-detection for this start instead of freezing the UI.
                return;
            }
            if (vramMb == null) return;

            var layers = vramMb >= 12288 ? "99" : vramMb >= 8192 ? "35" : vramMb >= 4096 ? "20" : "10";
            args.Add("-ngl");
            args.Add(layers);
        }
        catch
        {
            // auto-detection is best-effort; fall back to user config
        }
    }

    private static int? DetectCudaVramMb()
    {
        try
        {
            var system32 = Environment.GetFolderPath(Environment.SpecialFolder.System);
            var nvsmi = Path.Combine(system32, "nvidia-smi.exe");
            if (!File.Exists(nvsmi)) return null;

            var psi = new ProcessStartInfo(nvsmi, "--query-gpu=memory.total --format=csv,noheader,nounits")
            {
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true
            };
            using var proc = Process.Start(psi);
            if (proc == null) return null;

            // Read concurrently so the child can never block on a full pipe buffer.
            var outputTask = proc.StandardOutput.ReadToEndAsync();
            if (!proc.WaitForExit(5000))
            {
                try { proc.Kill(entireProcessTree: true); } catch { }
                return null;
            }
            if (!outputTask.Wait(TimeSpan.FromSeconds(1))) return null;

            var text = outputTask.Result.Trim();
            var line = text.Split('\n').FirstOrDefault()?.Trim();
            if (int.TryParse(line, out var mb) && mb > 0) return mb;
            return null;
        }
        catch
        {
            return null;
        }
    }

    internal static string ResolveModelPath(AppConfig config)
    {
        var model = config.DefaultModel;
        if (string.IsNullOrWhiteSpace(model)) return "";

        model = model.Trim();
        // If model contains path separators, treat as path — must be within ModelsFolder
        if (model.Contains(Path.DirectorySeparatorChar) || model.Contains('/'))
        {
            // If absolute, check within ModelsFolder
            if (Path.IsPathRooted(model))
            {
                if (!IsModelPathSafe(config, model)) return "";
                return File.Exists(model) ? model : "";
            }
            // Relative with subdir — combine and validate
            if (string.IsNullOrWhiteSpace(config.ModelsFolder)) return "";
            try
            {
                var full = Path.GetFullPath(Path.Combine(config.ModelsFolder, model));
                if (!PathSafety.IsWithinDirectory(full, config.ModelsFolder)) return "";
                return File.Exists(full) ? full : "";
            }
            catch { return ""; }
        }

        if (string.IsNullOrWhiteSpace(config.ModelsFolder)) return "";

        try
        {
            var full = Path.GetFullPath(Path.Combine(config.ModelsFolder, model));
            if (!PathSafety.IsWithinDirectory(full, config.ModelsFolder)) return "";
            return File.Exists(full) ? full : model;
        }
        catch { return model; }
    }

    public TimeSpan GetUptime()
    {
        if (_startTime == null) return TimeSpan.Zero;
        return DateTime.Now - _startTime.Value;
    }

    private void OnProcessOutput(object sender, DataReceivedEventArgs e)
    {
        if (!string.IsNullOrEmpty(e.Data))
            AppendLog(e.Data);
    }

    private void OnProcessError(object sender, DataReceivedEventArgs e)
    {
        if (!string.IsNullOrEmpty(e.Data))
            AppendLog($"[ERR] {e.Data}");
    }

    private void OnProcessExited(object? sender, EventArgs e)
    {
        Process? proc = null;
        lock (_processLock)
        {
            if (!ReferenceEquals(sender, _serverProcess)) return;
            proc = _serverProcess;
            AppendLog($"Exited with code {proc?.ExitCode}");
            _serverProcess = null;
            _startTime = null;
        }
        try { proc?.Dispose(); } catch { }
        StatusChanged?.Invoke();
    }

    private void AppendLog(string message)
    {
        lock (_logLock)
        {
            var timestamp = DateTime.Now.ToString("HH:mm:ss");
            _logBuffer.AppendLine($"[{timestamp}] {message}");

            // Keep last ~500 lines instead of char truncation (O(N) remove)
            if (_logBuffer.Length > 20000)
            {
                var text = _logBuffer.ToString();
                var lines = text.Split('\n');
                if (lines.Length > 500)
                {
                    _logBuffer.Clear();
                    _logBuffer.Append(string.Join("\n", lines.Skip(lines.Length - 500)));
                }
            }
        }
    }
}
