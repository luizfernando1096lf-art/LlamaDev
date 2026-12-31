using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Core.Tests;

public class ConfigServiceTests : IDisposable
{
    private readonly string _root;
    private readonly string _dir;
    private readonly string _file;
    private readonly ConfigService _config;

    public ConfigServiceTests()
    {
        _root = Path.Combine(Path.GetTempPath(), "llamadev-config-tests-" + Guid.NewGuid().ToString("N"));
        _dir = Path.Combine(_root, "llamadev");
        _file = Path.Combine(_dir, "config.json");
        Directory.CreateDirectory(_root);
        _config = new ConfigService(_dir, _file);
    }

    public void Dispose()
    {
        try { Directory.Delete(_root, true); } catch { }
    }

    [Fact]
    public void Load_ReturnsDefaults_WhenConfigMissing()
    {
        var config = _config.Load();

        Assert.False(_config.Exists());
        Assert.Same(config, _config.Current);
        Assert.False(config.IsConfigured);
        Assert.Equal("127.0.0.1", config.ServerHost);
        Assert.Equal(8080, config.ServerPort);
        Assert.Equal(30, config.Timeout);
        Assert.Equal("Dark", config.Theme);
    }

    [Fact]
    public void SaveAndLoad_RoundTripsConfig_AndCreatesDirectory()
    {
        var saved = new AppConfig
        {
            BackendPath = @"C:\llama\llama-server.exe",
            ModelsFolder = @"C:\models",
            DefaultModel = "model.gguf",
            ServerHost = "192.168.0.10",
            ServerPort = 9090,
            Timeout = 45,
            Theme = "Light",
            WorkspacePath = @"C:\work"
        };

        _config.Save(saved);

        Assert.True(_config.Exists());
        var loaded = new ConfigService(_dir, _file).Load();
        Assert.True(loaded.IsConfigured);
        Assert.Equal(saved.BackendPath, loaded.BackendPath);
        Assert.Equal(saved.ModelsFolder, loaded.ModelsFolder);
        Assert.Equal(saved.DefaultModel, loaded.DefaultModel);
        Assert.Equal(saved.ServerHost, loaded.ServerHost);
        Assert.Equal(9090, loaded.ServerPort);
        Assert.Equal(45, loaded.Timeout);
        Assert.Equal("Light", loaded.Theme);
        Assert.Equal(saved.WorkspacePath, loaded.WorkspacePath);
        Assert.Empty(Directory.GetFiles(_dir, "*.tmp.*"));
    }

    [Fact]
    public void Load_ReturnsDefaults_WhenJsonIsMalformed()
    {
        Directory.CreateDirectory(_dir);
        File.WriteAllText(_file, "{ not valid json");

        var config = _config.Load();

        Assert.False(config.IsConfigured);
        Assert.Equal(8080, config.ServerPort);
        Assert.Same(config, _config.Current);
    }

    [Fact]
    public void Load_ReturnsDefaults_WhenFileIsTooLarge()
    {
        Directory.CreateDirectory(_dir);
        File.WriteAllText(_file, new string(' ', 1024 * 1024 + 16));

        var config = _config.Load();

        Assert.False(config.IsConfigured);
        Assert.Equal("127.0.0.1", config.ServerHost);
    }

    [Fact]
    public void Load_AppliesValidatedLegacyServerHostAndPort()
    {
        Directory.CreateDirectory(_dir);
        File.WriteAllText(_file, "{\"server_host\":\"0.0.0.0\",\"server_port\":9091}");

        var config = _config.Load();

        Assert.Equal("0.0.0.0", config.ServerHost);
        Assert.Equal(9091, config.ServerPort);
    }

    [Fact]
    public void Load_IgnoresInvalidLegacyHostAndPort()
    {
        Directory.CreateDirectory(_dir);
        File.WriteAllText(_file, "{\"server_host\":\"bad host!\",\"server_port\":70000}");

        var config = _config.Load();

        Assert.Equal("127.0.0.1", config.ServerHost);
        Assert.Equal(8080, config.ServerPort);
    }

    [Fact]
    public void GetParamAndSetParam_RoundTripThroughExtensionData()
    {
        var config = new AppConfig();
        config.SetParam("ctx_size", 4096);
        config.SetParam("n_gpu_layers", 20);

        Assert.Equal(4096, config.GetParam<int>("ctx_size"));
        Assert.Equal(20, config.GetParam<int>("n_gpu_layers"));
        Assert.Equal(7, config.GetParam<int>("missing", 7));

        _config.Save(config);
        var loaded = _config.Load();
        Assert.Equal(4096, loaded.GetParam<int>("ctx_size"));
    }
}
