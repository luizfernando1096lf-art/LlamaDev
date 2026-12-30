using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Reflection;
using System.Runtime.Versioning;
using System.Text;
using System.Text.RegularExpressions;
using LlamaDev.UI.Core.Helpers;

namespace LlamaDev.UI.Core.Services;

public class HardwareProfile
{
    public string CpuName { get; set; } = "Unknown";
    public int CpuCores { get; set; }
    public int CpuThreads { get; set; }
    public string CpuArchitecture { get; set; } = "Unknown";

    public string RamTotal { get; set; } = "Unknown";
    public string RamAvailable { get; set; } = "Unknown";

    public string OsName { get; set; } = "Unknown";
    public string OsArchitecture { get; set; } = "Unknown";
    public string OsVersion { get; set; } = "Unknown";

    public string GpuName { get; set; } = "Unknown";
    public string GpuManufacturer { get; set; } = "Unknown";
    public string GpuDriver { get; set; } = "Unknown";
    public string GpuVram { get; set; } = "Unknown";

    public string CudaAvailable { get; set; } = "Not detected";
    public string DirectXVersion { get; set; } = "Unknown";
    public string OpenClAvailable { get; set; } = "Not detected";

    public string DotNetVersion { get; set; } = "Unknown";
    public string LlamaDevVersion { get; set; } = "Unknown";

    public string DiskFree { get; set; } = "Unknown";
    public string DiskTotal { get; set; } = "Unknown";

    public string CollectedAt { get; set; } = "";

    public string ToJson()
    {
        return System.Text.Json.JsonSerializer.Serialize(new
        {
            collectedAt = CollectedAt,
            cpu = new { name = CpuName, cores = CpuCores, threads = CpuThreads, architecture = CpuArchitecture },
            ram = new { total = RamTotal, available = RamAvailable },
            os = new { name = OsName, architecture = OsArchitecture, version = OsVersion },
            gpu = new { name = GpuName, manufacturer = GpuManufacturer, driver = GpuDriver, vram = GpuVram },
            cuda = CudaAvailable,
            directx = DirectXVersion,
            opencl = OpenClAvailable,
            dotnet = DotNetVersion,
            llamadev = LlamaDevVersion,
            disk = new { free = DiskFree, total = DiskTotal }
        }, new System.Text.Json.JsonSerializerOptions { WriteIndented = true });
    }
}

public static class HardwareProfiler
{
    private static HardwareProfile? _cached;
    private static readonly object _cacheLock = new();

    public static string AppVersion => ResolveAppVersion();

    [SupportedOSPlatform("windows")]
    public static HardwareProfile Collect()
    {
        lock (_cacheLock)
        {
            if (_cached != null) return _cached;
        }

        var profile = new HardwareProfile
        {
            CollectedAt = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss"),
            CpuCores = Environment.ProcessorCount,
            CpuThreads = Environment.ProcessorCount,
            CpuArchitecture = RuntimeInformation.ProcessArchitecture.ToString(),
            DotNetVersion = RuntimeInformation.FrameworkDescription,
            LlamaDevVersion = ResolveAppVersion()
        };

        CollectOs(profile);
        CollectCpu(profile);
        CollectRam(profile);
        CollectGpu(profile);
        CollectCuda(profile);
        CollectDirectX(profile);
        CollectOpenCl(profile);
        CollectDisk(profile);

        lock (_cacheLock) _cached = profile;
        return profile;
    }

    private static string ResolveAppVersion()
    {
        var asm = typeof(HardwareProfiler).Assembly;
        var info = asm.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion;
        if (!string.IsNullOrWhiteSpace(info))
        {
            var plus = info.IndexOf('+');
            return plus > 0 ? info[..plus] : info;
        }
        return asm.GetName().Version?.ToString(3) ?? "Unknown";
    }

    [SupportedOSPlatform("windows")]
    public static void SaveToFile(string directory)
    {
        var profile = Collect();
        try
        {
            var allowedBase = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "llamadev");
            var fullDir = Path.GetFullPath(directory);
            if (!PathSafety.IsWithinDirectory(fullDir, allowedBase))
                return;
            Directory.CreateDirectory(fullDir);
            var path = Path.Combine(fullDir, "hardware_profile.json");
            var tmp = path + ".tmp." + Guid.NewGuid().ToString("N");
            try
            {
                File.WriteAllText(tmp, profile.ToJson());
                File.Move(tmp, path, overwrite: true);
            }
            finally
            {
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
        }
        catch { }
    }

    private static void CollectOs(HardwareProfile profile)
    {
        try
        {
            profile.OsName = RuntimeInformation.OSDescription;
            profile.OsArchitecture = RuntimeInformation.OSArchitecture.ToString();
            profile.OsVersion = Environment.OSVersion.Version.ToString();
        }
        catch
        {
            profile.OsName = "Unknown";
            profile.OsArchitecture = "Unknown";
            profile.OsVersion = "Unknown";
        }
    }

    private static void CollectCpu(HardwareProfile profile)
    {
        var name = RunWmic("cpu get Name");
        profile.CpuName = string.IsNullOrWhiteSpace(name) ? "Unknown" : name;

        var cores = RunWmic("cpu get NumberOfCores");
        if (int.TryParse(cores, out var c) && c > 0)
            profile.CpuCores = c;

        var threads = RunWmic("cpu get NumberOfLogicalProcessors");
        if (int.TryParse(threads, out var t) && t > 0)
            profile.CpuThreads = t;
    }

    private static void CollectRam(HardwareProfile profile)
    {
        var totalKb = RunWmic("OS get TotalVisibleMemorySize");
        if (long.TryParse(totalKb, out var kb) && kb > 0)
            profile.RamTotal = $"{kb / 1024.0 / 1024.0:F1} GB";

        var freeKb = RunWmic("OS get FreePhysicalMemory");
        if (long.TryParse(freeKb, out var fk) && fk > 0)
            profile.RamAvailable = $"{fk / 1024.0 / 1024.0:F1} GB";
    }

    private static void CollectGpu(HardwareProfile profile)
    {
        var name = RunWmic("path win32_videocontroller get Name");
        profile.GpuName = string.IsNullOrWhiteSpace(name) ? "Not detected" : name;

        var manufacturer = RunWmic("path win32_videocontroller get AdapterCompatibility");
        profile.GpuManufacturer = string.IsNullOrWhiteSpace(manufacturer) ? "Unknown" : manufacturer;

        var driver = RunWmic("path win32_videocontroller get DriverVersion");
        profile.GpuDriver = string.IsNullOrWhiteSpace(driver) ? "Unknown" : driver;

        var vram = RunWmic("path win32_videocontroller get AdapterRAM");
        if (long.TryParse(vram, out var bytes) && bytes > 0)
            profile.GpuVram = $"{bytes / 1024.0 / 1024.0 / 1024.0:F1} GB";
        else
            profile.GpuVram = "Unknown";
    }

    private static void CollectCuda(HardwareProfile profile)
    {
        try
        {
            var nvsmi = RunCommand("nvidia-smi", "--query-gpu=name,driver_version,memory.total --format=csv,noheader");
            if (!string.IsNullOrWhiteSpace(nvsmi))
            {
                profile.CudaAvailable = "Available";
                profile.GpuName = nvsmi.Split(',')[0].Trim();
                profile.GpuDriver = nvsmi.Split(',').Length > 1 ? nvsmi.Split(',')[1].Trim() : profile.GpuDriver;
                profile.GpuVram = nvsmi.Split(',').Length > 2 ? nvsmi.Split(',')[2].Trim() : profile.GpuVram;
                profile.GpuManufacturer = "NVIDIA";
                return;
            }
        }
        catch { }

        var cudaPath = Environment.GetEnvironmentVariable("CUDA_PATH");
        if (!string.IsNullOrEmpty(cudaPath) && Directory.Exists(cudaPath))
        {
            profile.CudaAvailable = "Installed (CUDA_PATH set)";
            return;
        }

        profile.CudaAvailable = "Not detected";
    }

    [SupportedOSPlatform("windows")]
    private static void CollectDirectX(HardwareProfile profile)
    {
        try
        {
            using var reg = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\DirectX");
            if (reg != null)
            {
                var version = reg.GetValue("Version")?.ToString();
                if (!string.IsNullOrEmpty(version))
                {
                    profile.DirectXVersion = $"DirectX {version}";
                    return;
                }
            }
        }
        catch { }

        profile.DirectXVersion = "Unknown";
    }

    private static void CollectOpenCl(HardwareProfile profile)
    {
        try
        {
            var system32 = Environment.GetFolderPath(Environment.SpecialFolder.System);
            var openclDll = Path.Combine(system32, "OpenCL.dll");
            if (File.Exists(openclDll))
            {
                profile.OpenClAvailable = "Available";
                return;
            }
        }
        catch { }

        profile.OpenClAvailable = "Not detected";
    }

    private static void CollectDisk(HardwareProfile profile)
    {
        try
        {
            var drive = DriveInfo.GetDrives().FirstOrDefault(d => d.IsReady && d.Name.StartsWith("C", StringComparison.OrdinalIgnoreCase))
                        ?? DriveInfo.GetDrives().FirstOrDefault(d => d.IsReady);
            if (drive != null)
            {
                profile.DiskFree = $"{drive.AvailableFreeSpace / 1024.0 / 1024.0 / 1024.0:F1} GB free";
                profile.DiskTotal = $"{drive.TotalSize / 1024.0 / 1024.0 / 1024.0:F1} GB total";
                return;
            }
        }
        catch { }
        profile.DiskFree = "Unknown";
        profile.DiskTotal = "Unknown";
    }

    private static string RunWmic(string query)
    {
        try
        {
            var wmicPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "wbem", "wmic.exe");
            if (!File.Exists(wmicPath))
                wmicPath = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "wmic.exe");
            if (!File.Exists(wmicPath))
                wmicPath = "wmic";
            var psi = new ProcessStartInfo(wmicPath, query)
            {
                RedirectStandardOutput = true,
                UseShellExecute = false,
                CreateNoWindow = true
            };
            using var proc = Process.Start(psi);
            if (proc == null) return "";

            // Drain stdout while waiting so the child cannot deadlock on a full pipe buffer.
            var outputTask = proc.StandardOutput.ReadToEndAsync();
            if (!proc.WaitForExit(10000))
            {
                try { proc.Kill(entireProcessTree: true); } catch { }
                return "";
            }
            if (!outputTask.Wait(TimeSpan.FromSeconds(1))) return "";
            var output = outputTask.Result;

            var lines = output.Split('\n', StringSplitOptions.RemoveEmptyEntries);
            if (lines.Length >= 2)
            {
                var result = lines[1].Trim();
                result = Regex.Replace(result, @"\s+", " ");
                return result;
            }
        }
        catch { }
        return "";
    }

    private static string RunCommand(string command, string args)
    {
        try
        {
            // Resolve full path for known commands to prevent PATH hijack
            if (command.Equals("nvidia-smi", StringComparison.OrdinalIgnoreCase))
            {
                var nvsmi = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "nvidia-smi.exe");
                if (File.Exists(nvsmi)) command = nvsmi;
            }
            var psi = new ProcessStartInfo(command, args)
            {
                RedirectStandardOutput = true,
                UseShellExecute = false,
                CreateNoWindow = true
            };
            using var proc = Process.Start(psi);
            if (proc == null) return "";

            var outputTask = proc.StandardOutput.ReadToEndAsync();
            if (!proc.WaitForExit(10000))
            {
                try { proc.Kill(entireProcessTree: true); } catch { }
                return "";
            }
            if (!outputTask.Wait(TimeSpan.FromSeconds(1))) return "";
            return outputTask.Result.Trim();
        }
        catch { }
        return "";
    }
}
