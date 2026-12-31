using LlamaDev.UI.Core.Helpers;

namespace LlamaDev.UI.Core.Tests;

public class PathSafetyTests : IDisposable
{
    private readonly string _root;

    public PathSafetyTests()
    {
        _root = Path.Combine(Path.GetTempPath(), "llamadev-path-tests-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(_root);
    }

    public void Dispose()
    {
        try { Directory.Delete(_root, true); } catch { }
    }

    [Fact]
    public void ReturnsTrue_ForFileInsideRoot()
    {
        var file = Path.Combine(_root, "models", "model.gguf");

        Assert.True(PathSafety.IsWithinDirectory(file, _root));
    }

    [Fact]
    public void ReturnsTrue_ForRootItself()
    {
        Assert.True(PathSafety.IsWithinDirectory(_root, _root));
    }

    [Fact]
    public void ReturnsTrue_ForRootWithTrailingSeparator()
    {
        var file = Path.Combine(_root, "model.gguf");

        Assert.True(PathSafety.IsWithinDirectory(file, _root + Path.DirectorySeparatorChar));
    }

    [Fact]
    public void ReturnsTrue_WhenRelativeSegmentsStayInsideRoot()
    {
        var file = Path.Combine(_root, "models", "..", "model.gguf");

        Assert.True(PathSafety.IsWithinDirectory(file, _root));
    }

    [Fact]
    public void ReturnsFalse_ForParentOfRoot()
    {
        var parent = Directory.GetParent(_root)!.FullName;

        Assert.False(PathSafety.IsWithinDirectory(parent, _root));
    }

    [Fact]
    public void ReturnsFalse_ForSiblingDirectoryWithSharedPrefix()
    {
        var models = Path.Combine(_root, "models");
        var evil = Path.Combine(_root, "models-evil");

        Assert.False(PathSafety.IsWithinDirectory(Path.Combine(evil, "model.gguf"), models));
    }

    [Fact]
    public void ReturnsFalse_ForEscapingRelativePath()
    {
        var escaped = Path.Combine(_root, "..", "outside.gguf");

        Assert.False(PathSafety.IsWithinDirectory(escaped, _root));
    }

    [Fact]
    public void ReturnsFalse_ForEmptyOrNullArguments()
    {
        Assert.False(PathSafety.IsWithinDirectory("", _root));
        Assert.False(PathSafety.IsWithinDirectory("   ", _root));
        Assert.False(PathSafety.IsWithinDirectory(Path.Combine(_root, "file.gguf"), ""));
        Assert.False(PathSafety.IsWithinDirectory(Path.Combine(_root, "file.gguf"), "   "));
    }
}
