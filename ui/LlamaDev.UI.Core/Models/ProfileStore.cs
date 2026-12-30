using LlamaDev.UI.Core.Services;

namespace LlamaDev.UI.Core.Models;

public class ProfileStore
{
    public Dictionary<string, ModelProfile> Profiles { get; set; } = new();
    public string? Active { get; set; }

    public List<ModelProfile> List()
    {
        return Profiles.Values.OrderBy(p => p.Name).ToList();
    }

    public bool Create(ModelProfile profile)
    {
        if (!ProfileService.IsValidProfileName(profile.Name))
            return false;
        if (Profiles.ContainsKey(profile.Name))
            return false;
        Profiles[profile.Name] = profile;
        return true;
    }

    public bool Edit(string originalName, ModelProfile profile)
    {
        if (!Profiles.ContainsKey(originalName))
            return false;
        if (!ProfileService.IsValidProfileName(profile.Name))
            return false;
        if (originalName != profile.Name && Profiles.ContainsKey(profile.Name))
            return false;

        bool wasActive = Active == originalName;
        Profiles.Remove(originalName);
        Profiles[profile.Name] = profile;

        if (wasActive)
            Active = profile.Name;
        return true;
    }

    public ModelProfile? Remove(string name)
    {
        if (!Profiles.TryGetValue(name, out var profile))
            return null;
        Profiles.Remove(name);
        if (Active == name)
            Active = Profiles.Keys.FirstOrDefault();
        return profile;
    }

    public bool Duplicate(string sourceName, string newName)
    {
        if (!ProfileService.IsValidProfileName(newName))
            return false;
        if (Profiles.ContainsKey(newName))
            return false;
        if (!Profiles.TryGetValue(sourceName, out var source))
            return false;

        var dup = source.Clone();
        dup.Name = newName;
        Profiles[newName] = dup;
        return true;
    }

    public bool SetActive(string name)
    {
        if (!Profiles.ContainsKey(name))
            return false;
        Active = name;
        return true;
    }
}
