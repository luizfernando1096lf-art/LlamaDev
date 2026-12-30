namespace LlamaDev.UI.Core.Services;

public interface INavigationService
{
    string? CurrentPage { get; }
    void NavigateTo(string pageName);
    void Register(string pageName, Func<object> factory);
    bool CanNavigate(string pageName);
    event EventHandler<string>? Navigated;
}
