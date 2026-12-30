using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using LlamaDev.UI.Core.Helpers;
using LlamaDev.UI.Core.Models;

namespace LlamaDev.UI.Core.Services;

public class SessionService
{
    private static readonly string SessionsDir = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),
        "llamadev", "sessions");
    private static readonly string IndexFile = Path.Combine(SessionsDir, "index.json");

    private static readonly object _indexLock = new();

    private static readonly JsonSerializerOptions JsonOpts = new()
    {
        WriteIndented = true,
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase
    };

    public List<SessionIndexEntry> ListSessions()
    {
        lock (_indexLock)
        {
            return LoadIndexNoLock();
        }
    }

    // Must be called with _indexLock held
    private static List<SessionIndexEntry> LoadIndexNoLock()
    {
        try
        {
            if (File.Exists(IndexFile))
            {
                var info = new FileInfo(IndexFile);
                if (info.Length > 5 * 1024 * 1024)
                {
                    LogService.Default.Log(LogCategory.Error, "Session index too large, ignoring");
                    return new();
                }
                var json = File.ReadAllText(IndexFile);
                return JsonSerializer.Deserialize<List<SessionIndexEntry>>(json, JsonOpts) ?? new();
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load session index: {ex.Message}");
        }
        return new();
    }

    public SessionIndexEntry? GetLatestSession(string? sessionType = null)
    {
        var sessions = ListSessions();
        if (sessionType != null)
            sessions = sessions.Where(s => s.SessionType == sessionType).ToList();
        return sessions.OrderByDescending(s => s.UpdatedAt).FirstOrDefault();
    }

    public ChatSessionData? LoadChatSession(string sessionId)
    {
        if (!IsValidSessionId(sessionId)) return null;
        try
        {
            var path = GetSessionPath(sessionId);
            if (File.Exists(path))
            {
                var info = new FileInfo(path);
                if (info.Length > 5 * 1024 * 1024) return null;
                var json = File.ReadAllText(path);
                return JsonSerializer.Deserialize<ChatSessionData>(json, JsonOpts);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load chat session: {ex.Message}");
        }
        return null;
    }

    public AgentSessionData? LoadAgentSession(string sessionId)
    {
        if (!IsValidSessionId(sessionId)) return null;
        try
        {
            var path = GetSessionPath(sessionId);
            if (File.Exists(path))
            {
                var info = new FileInfo(path);
                if (info.Length > 5 * 1024 * 1024) return null;
                var json = File.ReadAllText(path);
                return JsonSerializer.Deserialize<AgentSessionData>(json, JsonOpts);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load agent session: {ex.Message}");
        }
        return null;
    }

    public void SaveChatSession(ChatSessionData session)
    {
        try
        {
            Directory.CreateDirectory(SessionsDir);
            session.UpdatedAt = DateTime.UtcNow;

            WriteSessionFile(session.SessionId, session);

            lock (_indexLock)
            {
                UpdateIndex(session.SessionId, session.SessionType, session.Title,
                    session.CreatedAt, session.UpdatedAt, session.ModelName, session.History?.Count ?? 0);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save chat session: {ex.Message}");
        }
    }

    public WorkspaceSessionData? LoadWorkspaceSession(string sessionId)
    {
        if (!IsValidSessionId(sessionId)) return null;
        try
        {
            var path = GetSessionPath(sessionId);
            if (File.Exists(path))
            {
                var info = new FileInfo(path);
                if (info.Length > 5 * 1024 * 1024) return null;
                var json = File.ReadAllText(path);
                return JsonSerializer.Deserialize<WorkspaceSessionData>(json, JsonOpts);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to load workspace session: {ex.Message}");
        }
        return null;
    }

    public void SaveWorkspaceSession(WorkspaceSessionData session)
    {
        try
        {
            Directory.CreateDirectory(SessionsDir);
            session.UpdatedAt = DateTime.UtcNow;

            WriteSessionFile(session.SessionId, session);

            lock (_indexLock)
            {
                UpdateIndex(session.SessionId, session.SessionType, session.Title,
                    session.CreatedAt, session.UpdatedAt, "", 0);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save workspace session: {ex.Message}");
        }
    }

    public void SaveAgentSession(AgentSessionData session)
    {
        try
        {
            Directory.CreateDirectory(SessionsDir);
            session.UpdatedAt = DateTime.UtcNow;

            WriteSessionFile(session.SessionId, session);

            lock (_indexLock)
            {
                UpdateIndex(session.SessionId, session.SessionType, session.Title,
                    session.CreatedAt, session.UpdatedAt, session.ModelName, session.History?.Count ?? 0);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save agent session: {ex.Message}");
        }
    }

    public void DeleteSession(string sessionId)
    {
        try
        {
            if (!IsValidSessionId(sessionId)) return;

            var path = GetSessionPath(sessionId);
            if (File.Exists(path))
                File.Delete(path);

            lock (_indexLock)
            {
                var sessions = LoadIndexNoLock();
                sessions.RemoveAll(s => s.SessionId == sessionId);
                SaveIndex(sessions);
            }
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to delete session: {ex.Message}");
        }
    }

    public string CreateNewSession(string sessionType)
    {
        var id = Guid.NewGuid().ToString();
        var entry = new SessionIndexEntry
        {
            SessionId = id,
            SessionType = sessionType,
            Title = "New session",
            CreatedAt = DateTime.UtcNow,
            UpdatedAt = DateTime.UtcNow
        };
        lock (_indexLock)
        {
            var sessions = LoadIndexNoLock();
            sessions.Add(entry);
            SaveIndex(sessions);
        }
        return id;
    }

    private void UpdateIndex(string sessionId, string sessionType, string title,
        DateTime createdAt, DateTime updatedAt, string modelName, int messageCount)
    {
        // Caller holds _indexLock; use NoLock variant to avoid reentrancy
        var sessions = LoadIndexNoLock();
        var existing = sessions.FirstOrDefault(s => s.SessionId == sessionId);
        if (existing != null)
        {
            existing.Title = title;
            existing.UpdatedAt = updatedAt;
            existing.ModelName = modelName;
            existing.MessageCount = messageCount;
        }
        else
        {
            sessions.Add(new SessionIndexEntry
            {
                SessionId = sessionId,
                SessionType = sessionType,
                Title = title,
                CreatedAt = createdAt,
                UpdatedAt = updatedAt,
                ModelName = modelName,
                MessageCount = messageCount
            });
        }
        SaveIndex(sessions);
    }

    private void SaveIndex(List<SessionIndexEntry> sessions)
    {
        try
        {
            Directory.CreateDirectory(SessionsDir);
            WriteAtomic(IndexFile, JsonSerializer.Serialize(sessions, JsonOpts));
        }
        catch (Exception ex)
        {
            LogService.Default.Log(LogCategory.Error, $"Failed to save session index: {ex.Message}");
        }
    }

    private static void WriteSessionFile(string sessionId, object session)
    {
        if (!IsValidSessionId(sessionId)) return;
        WriteAtomic(GetSessionPath(sessionId), JsonSerializer.Serialize(session, JsonOpts));
    }

    private static void WriteAtomic(string path, string content)
    {
        var canonical = Path.GetFullPath(path);
        if (!PathSafety.IsWithinDirectory(canonical, SessionsDir))
            throw new InvalidOperationException($"Path traversal rejected: {path}");

        var tmp = canonical + ".tmp." + Guid.NewGuid().ToString("N");
        File.WriteAllText(tmp, content);
        try
        {
            File.Move(tmp, canonical, overwrite: true);
        }
        finally
        {
            try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
        }
    }

    private static bool IsValidSessionId(string sessionId)
    {
        if (string.IsNullOrEmpty(sessionId)) return false;
        foreach (var c in sessionId)
        {
            if (!(char.IsAsciiLetterOrDigit(c) || c == '-' || c == '_'))
                return false;
        }
        return true;
    }

    private static string GetSessionPath(string sessionId)
    {
        if (!IsValidSessionId(sessionId))
            throw new ArgumentException($"Invalid sessionId: {sessionId}", nameof(sessionId));
        var combined = Path.Combine(SessionsDir, $"{sessionId}.json");
        var full = Path.GetFullPath(combined);
        if (!PathSafety.IsWithinDirectory(full, SessionsDir))
            throw new InvalidOperationException($"Path traversal rejected: {sessionId}");
        return full;
    }
}
