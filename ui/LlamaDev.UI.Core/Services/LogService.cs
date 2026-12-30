using System.Collections.ObjectModel;
using System.Text;

namespace LlamaDev.UI.Core.Services;

public enum LogCategory
{
    Error,
    UI,
    Workspace,
    ModelProvider,
    PromptEngine,
    ContextEngine,
    PatchEngine,
    Build
}

public class LogEntry
{
    public DateTime Timestamp { get; set; }
    public LogCategory Category { get; set; }
    public string Message { get; set; } = string.Empty;

    public string TimestampStr => Timestamp.ToString("HH:mm:ss.fff");
    public string CategoryStr => Category.ToString();
}

public class LogService
{
    public static LogService Default { get; } = new();

    public ObservableCollection<LogEntry> Entries { get; } = new();
    private readonly object _lock = new();
    private const int MaxEntries = 1000;

    public event EventHandler? EntriesChanged;

    // Captured on first use (ideally UI thread); used to marshal collection changes
    private System.Threading.SynchronizationContext? _uiCtx;

    public void Log(LogCategory category, string message)
    {
        var entry = new LogEntry
        {
            Timestamp = DateTime.Now,
            Category = category,
            Message = message
        };
        var ctx = System.Threading.SynchronizationContext.Current;
        if (ctx != null && ctx.GetType().Name.Contains("Dispatcher"))
            _uiCtx = ctx;

        if (_uiCtx != null && System.Threading.SynchronizationContext.Current != _uiCtx)
        {
            _uiCtx.Post(_ =>
            {
                EventHandler? h;
                lock (_lock)
                {
                    if (Entries.Count >= MaxEntries)
                        Entries.RemoveAt(Entries.Count - 1);
                    Entries.Insert(0, entry);
                    h = EntriesChanged;
                }
                h?.Invoke(this, EventArgs.Empty);
            }, null);
            return;
        }

        EventHandler? handler;
        lock (_lock)
        {
            if (Entries.Count >= MaxEntries)
                Entries.RemoveAt(Entries.Count - 1);
            Entries.Insert(0, entry);
            handler = EntriesChanged;
        }
        handler?.Invoke(this, EventArgs.Empty);
    }

    public void Clear()
    {
        if (_uiCtx != null && System.Threading.SynchronizationContext.Current != _uiCtx)
        {
            _uiCtx.Post(_ =>
            {
                EventHandler? h;
                lock (_lock)
                {
                    Entries.Clear();
                    h = EntriesChanged;
                }
                h?.Invoke(this, EventArgs.Empty);
            }, null);
            return;
        }

        EventHandler? handler;
        lock (_lock)
        {
            Entries.Clear();
            handler = EntriesChanged;
        }
        handler?.Invoke(this, EventArgs.Empty);
    }

    public string ExportCsv()
    {
        var sb = new StringBuilder();
        sb.AppendLine("Timestamp,Category,Message");
        foreach (var e in Entries)
            sb.AppendLine($"{e.Timestamp:yyyy-MM-dd HH:mm:ss},{e.CategoryStr},{EscapeCsv(e.Message)}");
        return sb.ToString();
    }

    public string ExportTxt()
    {
        var sb = new StringBuilder();
        foreach (var e in Entries)
            sb.AppendLine($"[{e.Timestamp:yyyy-MM-dd HH:mm:ss}] [{e.CategoryStr}] {e.Message}");
        return sb.ToString();
    }

    private static string EscapeCsv(string s)
    {
        // Sanitize newline and Excel formula injection
        s = s.Replace("\r", " ").Replace("\n", " ");
        if (s.Length > 0 && "@=+-".Contains(s[0]))
            s = "'" + s;
        return s.Contains(',') || s.Contains('"') ? $"\"{s.Replace("\"", "\"\"")}\"" : s;
    }
}
