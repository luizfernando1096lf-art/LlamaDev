using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Net.NetworkInformation;
using System.Threading.Tasks;
using LlamaDev.UI.Core.Helpers;

namespace LlamaDev.UI.Core.Services;

public enum ValidationStatus
{
    Pass,
    Fail,
    Warning,
    Skip
}

public class ValidationCheck
{
    public string Name { get; set; } = "";
    public string Description { get; set; } = "";
    public string Status { get; set; } = "";
    public ValidationStatus Result { get; set; }
    public string FixInstruction { get; set; } = "";
    public string Detail { get; set; } = "";
}

public class LlamaCppValidator
{
    private static readonly HttpClient Http = new() { Timeout = TimeSpan.FromSeconds(5) };

    public static async Task<List<ValidationCheck>> ValidateAsync(AppConfig config)
    {
        var checks = new List<ValidationCheck>();

        checks.Add(CheckExecutable(config.BackendPath));
        checks.Add(CheckPermissions(config.BackendPath));
        checks.Add(await CheckVersionAsync(config.BackendPath));
        checks.Add(CheckModel(config.ModelsFolder, config.DefaultModel));
        checks.Add(CheckPort(config.ServerHost, config.ServerPort));
        checks.Add(CheckBackendPath(config.BackendPath));
        checks.Add(await CheckApiAsync(config.ServerHost, config.ServerPort));

        return checks;
    }

    private static ValidationCheck CheckExecutable(string backendPath)
    {
        var check = new ValidationCheck
        {
            Name = "Executable",
            Description = "llama.cpp executable exists"
        };

        if (string.IsNullOrWhiteSpace(backendPath))
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "Configure the llama.cpp executable path in Settings > Backend Configuration.";
            check.Detail = "No backend path configured.";
            return check;
        }

        if (!File.Exists(backendPath))
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "The file does not exist at the configured path. Verify the path in Settings > Backend Configuration, or download llama.cpp from https://github.com/ggerganov/llama.cpp/releases";
            check.Detail = $"File not found: {Path.GetFileName(backendPath)}";
            return check;
        }

        if (!backendPath.EndsWith(".exe", StringComparison.OrdinalIgnoreCase))
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "Backend must be a .exe file.";
            check.Detail = Path.GetFileName(backendPath);
            return check;
        }

        check.Result = ValidationStatus.Pass;
        check.Status = "PASS";
        check.Detail = Path.GetFileName(backendPath);
        return check;
    }

    private static ValidationCheck CheckPermissions(string backendPath)
    {
        var check = new ValidationCheck
        {
            Name = "Permissions",
            Description = "Executable is readable"
        };

        if (string.IsNullOrWhiteSpace(backendPath) || !File.Exists(backendPath))
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "Cannot check permissions — executable not found.";
            return check;
        }

        try
        {
            using var fs = File.Open(backendPath, FileMode.Open, FileAccess.Read, FileShare.Read);
            check.Result = ValidationStatus.Pass;
            check.Status = "PASS";
            check.Detail = "File is readable.";
        }
        catch (UnauthorizedAccessException)
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "The file is not readable. Check file permissions and ensure your user has read access.";
            check.Detail = "Access denied.";
        }
        catch (Exception ex)
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.Detail = $"Could not verify permissions: {ex.Message}";
        }

        return check;
    }

    private static async System.Threading.Tasks.Task<ValidationCheck> CheckVersionAsync(string backendPath)
    {
        var check = new ValidationCheck
        {
            Name = "Version",
            Description = "Executable reports version"
        };

        if (string.IsNullOrWhiteSpace(backendPath) || !File.Exists(backendPath))
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "Cannot check version — executable not found.";
            return check;
        }

        if (!backendPath.EndsWith(".exe", StringComparison.OrdinalIgnoreCase))
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "Cannot check version — not an .exe file.";
            return check;
        }

        try
        {
            var psi = new ProcessStartInfo
            {
                FileName = backendPath,
                Arguments = "--version",
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                UseShellExecute = false,
                CreateNoWindow = true
            };

            using var process = Process.Start(psi);
            if (process == null)
            {
                check.Result = ValidationStatus.Warning;
                check.Status = "WARN";
                check.Detail = "Could not start process.";
                return check;
            }

            using var cts = new System.Threading.CancellationTokenSource(TimeSpan.FromSeconds(5));
            var stdoutTask = process.StandardOutput.ReadToEndAsync(cts.Token);
            var stderrTask = process.StandardError.ReadToEndAsync(cts.Token);
            try
            {
                await process.WaitForExitAsync(cts.Token);
            }
            catch (OperationCanceledException)
            {
                try { process.Kill(entireProcessTree: true); } catch { }
                check.Result = ValidationStatus.Warning;
                check.Status = "WARN";
                check.Detail = "Version check timed out after 5 seconds.";
                return check;
            }

            var stdout = await stdoutTask;
            var stderr = await stderrTask;

            var output = (stdout + stderr).Trim();
            if (!string.IsNullOrEmpty(output))
            {
                check.Result = ValidationStatus.Pass;
                check.Status = "PASS";
                var lines = output.Split('\n');
                check.Detail = lines.Length > 0 ? lines[0].Trim() : output;
            }
            else
            {
                check.Result = ValidationStatus.Warning;
                check.Status = "WARN";
                check.Detail = "Executable ran but did not report version info.";
            }
        }
        catch (Exception ex)
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.Detail = $"Could not run version check: {ex.Message}";
        }

        return check;
    }

    private static ValidationCheck CheckModel(string modelsFolder, string defaultModel)
    {
        var check = new ValidationCheck
        {
            Name = "Model",
            Description = "Default model file exists"
        };

        if (string.IsNullOrWhiteSpace(defaultModel))
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.FixInstruction = "No default model selected. Go to Settings > Default Model or Models page to select one.";
            check.Detail = "No model configured.";
            return check;
        }

        if (string.IsNullOrWhiteSpace(modelsFolder))
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.FixInstruction = "Models folder not configured. Set it in Settings > Models Folder.";
            check.Detail = "Cannot verify model — models folder not set.";
            return check;
        }

        // Validate model path is within modelsFolder to prevent traversal
        string fullPath;
        try
        {
            var combined = Path.Combine(modelsFolder, defaultModel);
            fullPath = Path.GetFullPath(combined);
            if (!PathSafety.IsWithinDirectory(fullPath, modelsFolder))
            {
                check.Result = ValidationStatus.Fail;
                check.Status = "FAIL";
                check.FixInstruction = "Model path escapes models folder.";
                check.Detail = Path.GetFileName(defaultModel);
                return check;
            }
        }
        catch
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.Detail = Path.GetFileName(defaultModel);
            return check;
        }

        if (File.Exists(fullPath))
        {
            var info = new FileInfo(fullPath);
            check.Result = ValidationStatus.Pass;
            check.Status = "PASS";
            check.Detail = $"{Path.GetFileName(defaultModel)} ({info.Length / (1024 * 1024):F1} MB)";
        }
        else
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = $"Model file not found: {Path.GetFileName(defaultModel)}\n\nVerify the model exists in your models folder, or select a different model in Settings > Default Model.";
            check.Detail = Path.GetFileName(defaultModel);
        }

        return check;
    }

    private static ValidationCheck CheckPort(string host, int port)
    {
        var check = new ValidationCheck
        {
            Name = "Port",
            Description = $"Port {port} availability"
        };

        if (port < 1 || port > 65535)
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "Invalid port number. Set a port between 1 and 65535 in Settings > Server Configuration.";
            check.Detail = $"Port: {port}";
            return check;
        }

        try
        {
            var properties = IPGlobalProperties.GetIPGlobalProperties();
            var listeners = properties.GetActiveTcpListeners();
            foreach (var listener in listeners)
            {
                if (listener.Port == port)
                {
                    check.Result = ValidationStatus.Warning;
                    check.Status = "WARN";
                    check.Detail = $"Port {port} is in use by another process. The server may fail to start if this port is occupied.";
                    check.FixInstruction = "The port is occupied. Either stop the process using it, or change the port in Settings > Server Configuration.";
                    return check;
                }
            }

            check.Result = ValidationStatus.Pass;
            check.Status = "PASS";
            check.Detail = $"Port {port} is available.";
        }
        catch
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.Detail = "Could not verify port availability.";
        }

        return check;
    }

    private static ValidationCheck CheckBackendPath(string backendPath)
    {
        var check = new ValidationCheck
        {
            Name = "Backend",
            Description = "Backend directory is valid"
        };

        if (string.IsNullOrWhiteSpace(backendPath))
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = "No backend path configured. Set it in Settings > Backend Configuration.";
            check.Detail = "Empty path.";
            return check;
        }

        var dir = Path.GetDirectoryName(backendPath);
        if (string.IsNullOrEmpty(dir) || !Directory.Exists(dir))
        {
            check.Result = ValidationStatus.Fail;
            check.Status = "FAIL";
            check.FixInstruction = $"Directory does not exist: {dir}\n\nVerify the backend path in Settings.";
            check.Detail = dir ?? "(empty)";
            return check;
        }

        check.Result = ValidationStatus.Pass;
        check.Status = "PASS";
        check.Detail = dir;
        return check;
    }

    private static bool IsLocalHost(string host)
    {
        return host.Equals("127.0.0.1", StringComparison.OrdinalIgnoreCase)
            || host.Equals("localhost", StringComparison.OrdinalIgnoreCase)
            || host.Equals("::1", StringComparison.OrdinalIgnoreCase);
    }

    private static async Task<ValidationCheck> CheckApiAsync(string host, int port)
    {
        var check = new ValidationCheck
        {
            Name = "API",
            Description = "Server API responsiveness"
        };

        if (string.IsNullOrWhiteSpace(host) || port < 1 || port > 65535)
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "Cannot check API — server not configured.";
            return check;
        }

        host = host.Trim();
        if (!System.Text.RegularExpressions.Regex.IsMatch(host, @"^[a-zA-Z0-9\-.]+$"))
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "Invalid host format.";
            return check;
        }

        if (!IsLocalHost(host))
        {
            check.Result = ValidationStatus.Skip;
            check.Status = "SKIP";
            check.Detail = "API check only allowed for localhost (SSRF protection).";
            return check;
        }

        try
        {
            var url = $"http://{host}:{port}/health";
            using var response = await Http.GetAsync(url);
            if (response.IsSuccessStatusCode)
            {
                check.Result = ValidationStatus.Pass;
                check.Status = "PASS";
                check.Detail = $"Server responding at {url}";
            }
            else
            {
                check.Result = ValidationStatus.Warning;
                check.Status = "WARN";
                check.FixInstruction = "Server returned an error. Ensure llama.cpp server is running.";
                check.Detail = $"HTTP {(int)response.StatusCode} from {url}";
            }
        }
        catch (HttpRequestException)
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.FixInstruction = "Server is not reachable. Start the llama.cpp server to enable API access.";
            check.Detail = $"Connection refused at http://{host}:{port}";
        }
        catch (TaskCanceledException)
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.FixInstruction = "Server timed out. Start the llama.cpp server.";
            check.Detail = "Request timed out.";
        }
        catch (Exception ex)
        {
            check.Result = ValidationStatus.Warning;
            check.Status = "WARN";
            check.Detail = $"Could not reach server: {ex.Message}";
        }

        return check;
    }
}
