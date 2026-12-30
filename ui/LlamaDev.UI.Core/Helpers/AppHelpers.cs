using System;
using System.IO;

namespace LlamaDev.UI.Core.Helpers;

public static class AppHelpers
{
    public static string FormatFileSize(long bytes)
    {
        if (bytes >= 1L << 30) return $"{bytes / (1L << 30):F1} GB";
        if (bytes >= 1L << 20) return $"{bytes / (1L << 20):F1} MB";
        if (bytes >= 1L << 10) return $"{bytes / (1L << 10):F1} KB";
        return $"{bytes} B";
    }
}

public static class PathSafety
{
    /// <summary>
    /// Returns true when <paramref name="path"/> resolves to <paramref name="root"/> or to a
    /// descendant of it. Prevents prefix tricks such as "C:\ModelsEvil" passing for "C:\Models".
    /// </summary>
    public static bool IsWithinDirectory(string path, string root)
    {
        if (string.IsNullOrWhiteSpace(path) || string.IsNullOrWhiteSpace(root))
            return false;

        try
        {
            var fullPath = Path.GetFullPath(path);
            var fullRoot = Path.GetFullPath(root);
            var relative = Path.GetRelativePath(fullRoot, fullPath);
            if (relative == ".") return true;

            return !relative.Equals("..", StringComparison.Ordinal)
                && !relative.StartsWith(".." + Path.DirectorySeparatorChar, StringComparison.Ordinal)
                && !relative.StartsWith(".." + Path.AltDirectorySeparatorChar, StringComparison.Ordinal)
                && !Path.IsPathRooted(relative);
        }
        catch
        {
            return false;
        }
    }
}
