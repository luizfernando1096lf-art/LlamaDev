using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Tests;

public class CommandBuilderTests
{
    private static ModelProfile Profile(
        string llamaCppPath = @"C:\llama\llama-server.exe",
        string modelsDir = @"C:\models",
        string defaultModel = "model.gguf",
        string url = "http://127.0.0.1:8080",
        int port = 8080) =>
        new()
        {
            Name = "Test",
            Backend = new BackendConfig
            {
                LlamaCppPath = llamaCppPath,
                ModelsDir = modelsDir,
                DefaultModel = defaultModel
            },
            Server = new ServerConfig { Url = url, Port = port },
            Inference = new InferenceConfig { CtxSize = 4096, NGpuLayers = 10, NThreads = 4 }
        };

    [Fact]
    public void BuildFromProfileAndSettings_BuildsExpectedBaseArguments()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(url: "http://192.168.0.5:8080/v1"),
            new Dictionary<string, string>());

        Assert.Equal("llama-server.exe", cmd[0]);
        Assert.Equal(new[]
        {
            "--model", Path.Combine(@"C:\models", "model.gguf"),
            "--host", "192.168.0.5",
            "--port", "8080",
            "--ctx-size", "4096",
            "--n-gpu-layers", "10",
            "--threads", "4"
        }, cmd.Skip(1));
    }

    [Fact]
    public void BuildFromProfileAndSettings_FallsBackToDefaultExecutable()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(llamaCppPath: ""),
            new Dictionary<string, string>());

        Assert.Equal("llama-server", cmd[0]);
    }

    [Fact]
    public void BuildFromProfileAndSettings_OmitsModelWhenEmpty()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(defaultModel: ""),
            new Dictionary<string, string>());

        Assert.DoesNotContain("--model", cmd);
    }

    [Fact]
    public void BuildFromProfileAndSettings_KeepsTraversalModelNameInsideModelsDir()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(defaultModel: @"..\..\Windows\evil.gguf"),
            new Dictionary<string, string>());

        var modelIndex = cmd.IndexOf("--model");
        Assert.True(modelIndex >= 0);
        var modelPath = cmd[modelIndex + 1];
        Assert.Equal(Path.Combine(@"C:\models", "evil.gguf"), modelPath);
        Assert.DoesNotContain("..", modelPath);
    }

    [Fact]
    public void BuildFromProfileAndSettings_PullsAbsoluteOutsideModelInsideModelsDir()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(defaultModel: @"D:\other\model.gguf"),
            new Dictionary<string, string>());

        var modelPath = cmd[cmd.IndexOf("--model") + 1];
        Assert.Equal(Path.Combine(@"C:\models", "model.gguf"), modelPath);
    }

    [Fact]
    public void BuildFromProfileAndSettings_FiltersAndSortsExtraSettings()
    {
        var settings = new Dictionary<string, string>
        {
            ["--threads"] = "99",
            ["--temp"] = "0.7",
            ["--flash-attn"] = "",
            ["--bad key"] = "1",
            ["--flag-looking-value"] = "-rf",
            ["no-dashes"] = "x",
            ["--ctx-size"] = "1",
            ["--seed"] = "42"
        };

        var cmd = CommandBuilder.BuildFromProfileAndSettings(Profile(), settings);

        Assert.Equal(1, cmd.Count(v => v == "--threads"));
        Assert.Equal("4", cmd[cmd.IndexOf("--threads") + 1]);
        Assert.Equal("0.7", cmd[cmd.IndexOf("--temp") + 1]);
        Assert.Equal("42", cmd[cmd.IndexOf("--seed") + 1]);
        Assert.DoesNotContain("--bad key", cmd);
        Assert.DoesNotContain("no-dashes", cmd);
        Assert.DoesNotContain("--flash-attn", cmd);
        Assert.DoesNotContain("--flag-looking-value", cmd);
        Assert.True(cmd.IndexOf("--seed") < cmd.IndexOf("--temp"));
    }

    [Fact]
    public void BuildFromProfileAndSettings_DefaultsHostToLoopback_WhenUrlMissing()
    {
        var cmd = CommandBuilder.BuildFromProfileAndSettings(
            Profile(url: ""),
            new Dictionary<string, string>());

        Assert.Equal("127.0.0.1", cmd[cmd.IndexOf("--host") + 1]);
    }

    [Fact]
    public void BuildString_QuotesExecutableAndArgumentsWithSpaces()
    {
        var cmd = CommandBuilder.BuildString(
            Profile(
                llamaCppPath: @"C:\Program Files\llama\llama-server.exe",
                modelsDir: @"C:\My Models",
                defaultModel: "model.gguf"),
            new Dictionary<string, string>());

        Assert.Contains("\"C:\\Program Files\\llama\\llama-server.exe\"", cmd);
        Assert.Contains("\"C:\\My Models\\model.gguf\"", cmd);
    }
}
