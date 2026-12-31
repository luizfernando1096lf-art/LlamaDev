using LlamaDev.UI.Core.Models;
using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Core.Tests;

public class ProfileServiceTests : IDisposable
{
    private readonly string _root;
    private readonly string _path;

    public ProfileServiceTests()
    {
        _root = Path.Combine(Path.GetTempPath(), "llamadev-profile-tests-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(_root);
        _path = Path.Combine(_root, "profiles.toml");
    }

    public void Dispose()
    {
        try { Directory.Delete(_root, true); } catch { }
    }

    [Theory]
    [InlineData("Default")]
    [InlineData("My Profile")]
    [InlineData("code_llama-7b v2")]
    [InlineData("a")]
    public void IsValidProfileName_AcceptsValidNames(string name)
    {
        Assert.True(ProfileService.IsValidProfileName(name));
    }

    [Theory]
    [InlineData("")]
    [InlineData("   ")]
    [InlineData("profile.name")]
    [InlineData("profile[backend]")]
    [InlineData("bad\"name")]
    [InlineData("bad/name")]
    [InlineData("bad\nname")]
    [InlineData("this-name-is-way-too-long-and-exceeds-the-sixty-four-character-limit")]
    public void IsValidProfileName_RejectsInvalidNames(string name)
    {
        Assert.False(ProfileService.IsValidProfileName(name));
    }

    [Fact]
    public void Load_ReturnsEmptyStore_WhenFileMissing()
    {
        var store = ProfileService.Load(_path);

        Assert.Empty(store.Profiles);
        Assert.Null(store.Active);
    }

    [Fact]
    public void SaveAndLoad_RoundTripsProfileValues()
    {
        var store = new ProfileStore { Active = "Local Profile" };
        store.Profiles["Local Profile"] = new ModelProfile
        {
            Name = "Local Profile",
            Backend = new BackendConfig
            {
                LlamaCppPath = @"C:\tools\llama.cpp\llama-server.exe",
                ModelsDir = @"D:\models\quoted ""dir""",
                DefaultModel = "qwen.gguf"
            },
            Server = new ServerConfig { Url = "http://127.0.0.1:8080", Port = 9090 },
            Inference = new InferenceConfig { CtxSize = 8192, NGpuLayers = 12, NThreads = 6 }
        };

        ProfileService.Save(store, _path);
        var loaded = ProfileService.Load(_path);

        Assert.Equal("Local Profile", loaded.Active);
        var profile = Assert.Single(loaded.Profiles).Value;
        Assert.Equal(@"C:\tools\llama.cpp\llama-server.exe", profile.Backend.LlamaCppPath);
        Assert.Equal(@"D:\models\quoted ""dir""", profile.Backend.ModelsDir);
        Assert.Equal("qwen.gguf", profile.Backend.DefaultModel);
        Assert.Equal("http://127.0.0.1:8080", profile.Server.Url);
        Assert.Equal(9090, profile.Server.Port);
        Assert.Equal(8192, profile.Inference.CtxSize);
        Assert.Equal(12, profile.Inference.NGpuLayers);
        Assert.Equal(6, profile.Inference.NThreads);
        Assert.Empty(Directory.GetFiles(_root, "*.tmp.*"));
    }

    [Fact]
    public void Save_DropsProfilesWithInvalidNames_AndDanglingActive()
    {
        var store = new ProfileStore { Active = "bad[name]" };
        store.Profiles["Valid Profile"] = new ModelProfile { Name = "Valid Profile" };
        store.Profiles["bad[name]"] = new ModelProfile { Name = "bad[name]" };

        ProfileService.Save(store, _path);

        Assert.Null(store.Active);
        Assert.DoesNotContain("bad[name]", store.Profiles.Keys);
        Assert.Contains("Valid Profile", store.Profiles.Keys);

        var loaded = ProfileService.Load(_path);
        Assert.Single(loaded.Profiles);
        Assert.Null(loaded.Active);
    }

    [Fact]
    public void Load_DropsDanglingActiveReference()
    {
        File.WriteAllText(_path, "active = \"Missing\"\n\n[profiles.Existing.backend]\nllama_cpp_path = \"llama-server\"\n");

        var loaded = ProfileService.Load(_path);

        Assert.Null(loaded.Active);
        Assert.Contains("Existing", loaded.Profiles.Keys);
    }

    [Fact]
    public void Load_ReturnsEmptyStore_WhenFileIsTooLarge()
    {
        File.WriteAllText(_path, new string('#', 1024 * 1024 + 16));

        var loaded = ProfileService.Load(_path);

        Assert.Empty(loaded.Profiles);
        Assert.Null(loaded.Active);
    }

    [Fact]
    public void ProfileStore_CreateEditRemoveAndDuplicate_EnforceValidNames()
    {
        var store = new ProfileStore();
        var baseName = new ModelProfile { Name = "Base" };
        baseName.Backend.ModelsDir = "models";

        Assert.True(store.Create(baseName));
        Assert.False(store.Create(new ModelProfile { Name = "Base" }));
        Assert.False(store.Create(new ModelProfile { Name = "bad[name]" }));

        Assert.True(store.Duplicate("Base", "Copy"));
        Assert.False(store.Duplicate("Base", "bad[name]"));
        Assert.False(store.Duplicate("Missing", "Copy2"));
        Assert.Equal("models", store.Profiles["Copy"].Backend.ModelsDir);

        Assert.True(store.SetActive("Copy"));
        Assert.False(store.SetActive("Missing"));

        Assert.True(store.Edit("Copy", new ModelProfile { Name = "Renamed" }));
        Assert.Equal("Renamed", store.Active);
        Assert.DoesNotContain("Copy", store.Profiles.Keys);
        Assert.False(store.Edit("Renamed", new ModelProfile { Name = "bad[name]" }));

        var removed = store.Remove("Renamed");
        Assert.NotNull(removed);
        Assert.False(store.Profiles.ContainsKey("Renamed"));
        Assert.Equal("Base", store.Active);
    }
}
