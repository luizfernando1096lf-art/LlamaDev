using System;
using System.Collections.Generic;

namespace LlamaDev.UI.Core.Models;

public class AppState
{
    public string CurrentPage { get; set; } = "Dashboard";
    public double WindowLeft { get; set; } = 100;
    public double WindowTop { get; set; } = 100;
    public double WindowWidth { get; set; } = 1280;
    public double WindowHeight { get; set; } = 800;
    public bool WindowMaximized { get; set; }

    public string LastChatSessionId { get; set; } = "";
    public string LastAgentSessionId { get; set; } = "";
    public string LastWorkspaceSessionId { get; set; } = "";

    public string WorkspacePath { get; set; } = "";
    public List<string> RecentFiles { get; set; } = new();

    public DateTime SavedAt { get; set; } = DateTime.Now;
}


