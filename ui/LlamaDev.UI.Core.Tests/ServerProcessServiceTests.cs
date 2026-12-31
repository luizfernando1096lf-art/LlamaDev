using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Core.Tests;

public class ServerProcessServiceTests : IDisposable
{
    private readonly string _root;
    private readonly string _models;
    private readonly string _nested;
    private readonly string _insideFile;

    public ServerProcessServiceTests()
    {
        _root = Path.Combine(Path.GetTempPath(), "llamadev-server-tests-" + Guid.NewGuid().ToString("N"));
        _models = Path.Combine(_root, "models");
        _nested = Path.Combine(_models, "sub");
        Directory.CreateDirectory(_nested);
        _insideFile = Path.Combine(_models, "model.gguf");
        File.WriteAllText(_insideFile, "");
        File.WriteAllText(Path.Combine(_nested, "nested.gguf"), "");
        File.WriteAllText(Path.Combine(_root, "outside.gguf"), "");
    }

    public void Dispose()
    {
        try { Directory.Delete(_root, true); } catch { }
    }

    private AppConfig Config(string model, string? modelsFolder = null) => new()
    {
        ModelsFolder = modelsFolder ?? _models,
        DefaultModel = model
    };

    [Fact]
    public void ResolveModelPath_ReturnsEmpty_WhenModelMissing()
    {
        Assert.Equal("", ServerProcessService.ResolveModelPath(Config("")));
        Assert.Equal("", ServerProcessService.ResolveModelPath(Config("   ")));
    }

    [Fact]
    public void ResolveModelPath_ResolvesBareModelNameInsideModelsFolder()
    {
        var resolved = ServerProcessService.ResolveModelPath(Config("model.gguf"));

        Assert.Equal(Path.GetFullPath(_insideFile), resolved);
    }

    [Fact]
    public void ResolveModelPath_ReturnsEmpty_ForBareNameWithoutModelsFolder()
    {
        var resolved = ServerProcessService.ResolveModelPath(Config("model.gguf", modelsFolder: ""));

        Assert.Equal("", resolved);
    }

    [Fact]
    public void ResolveModelPath_ResolvesRelativeSubdirectoryModel()
    {
        var resolved = ServerProcessService.ResolveModelPath(Config(Path.Combine("sub", "nested.gguf")));

        Assert.Equal(Path.GetFullPath(Path.Combine(_nested, "nested.gguf")), resolved);
    }

    [Fact]
    public void ResolveModelPath_RejectsRelativeTraversalOutsideModelsFolder()
    {
        var resolved = ServerProcessService.ResolveModelPath(Config(Path.Combine("..", "outside.gguf")));

        Assert.Equal("", resolved);
    }

    [Fact]
    public void ResolveModelPath_AcceptsAbsolutePathInsideModelsFolder()
    {
        var resolved = ServerProcessService.ResolveModelPath(Config(_insideFile));

        Assert.Equal(Path.GetFullPath(_insideFile), resolved);
    }

    [Fact]
    public void ResolveModelPath_RejectsAbsolutePathOutsideModelsFolder()
    {
        var outside = Path.Combine(_root, "outside.gguf");

        var resolved = ServerProcessService.ResolveModelPath(Config(outside));

        Assert.Equal("", resolved);
    }

    [Fact]
    public void ResolveModelPath_ReturnsEmpty_WhenAbsolutePathDoesNotExist()
    {
        var missing = Path.Combine(_models, "missing.gguf");

        var resolved = ServerProcessService.ResolveModelPath(Config(missing));

        Assert.Equal("", resolved);
    }
}
