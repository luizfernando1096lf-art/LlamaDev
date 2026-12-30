namespace LlamaDev.UI.Core.Services;

public class NavigationService : INavigationService
{
    private readonly Dictionary<string, Func<object>> _factories = new();
    private readonly Dictionary<string, object> _cache = new();
    private readonly object _lock = new();

    public string? CurrentPage { get; private set; }

    public event EventHandler<string>? Navigated;

    public void Register(string pageName, Func<object> factory)
    {
        lock (_lock) _factories[pageName] = factory;
    }

    public bool CanNavigate(string pageName)
    {
        lock (_lock) return _factories.ContainsKey(pageName);
    }

    public void NavigateTo(string pageName)
    {
        lock (_lock)
        {
            if (!_factories.ContainsKey(pageName))
                return;
            CurrentPage = pageName;
        }
        Navigated?.Invoke(this, pageName);
    }

    public object GetPage(string pageName)
    {
        lock (_lock)
        {
            if (_cache.TryGetValue(pageName, out var cached))
                return cached;

            if (!_factories.TryGetValue(pageName, out var factory))
                throw new KeyNotFoundException($"Page '{pageName}' not registered.");

            var page = factory();
            _cache[pageName] = page;
            return page;
        }
    }
}
