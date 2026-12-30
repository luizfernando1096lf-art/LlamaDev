using System;
using System.Collections.Generic;

namespace LlamaDev.UI.Core.Models;

public class SessionMessage
{
    public string Role { get; set; } = "";
    public string Content { get; set; } = "";
    public string Thinking { get; set; } = "";
    public string Timestamp { get; set; } = "";
}

public class ChatSessionData
{
    public string SessionId { get; set; } = Guid.NewGuid().ToString();
    public string SessionType { get; set; } = "chat";
    public string Title { get; set; } = "";
    public DateTime CreatedAt { get; set; } = DateTime.Now;
    public DateTime UpdatedAt { get; set; } = DateTime.Now;
    public string ModelName { get; set; } = "";
    public string WorkspacePath { get; set; } = "";
    public string ServerHost { get; set; } = "";
    public int ServerPort { get; set; }

    public List<SessionMessage> History { get; set; } = new();
    public int TotalPromptTokens { get; set; }
    public int TotalCompletionTokens { get; set; }
    public int TotalTokens { get; set; }
    public int RequestCount { get; set; }
    public InferenceInspectorModel? LastInspector { get; set; }
    public int MessageCount { get; set; }
}

public class AgentSessionData
{
    public string SessionId { get; set; } = Guid.NewGuid().ToString();
    public string SessionType { get; set; } = "agent";
    public string Title { get; set; } = "";
    public DateTime CreatedAt { get; set; } = DateTime.Now;
    public DateTime UpdatedAt { get; set; } = DateTime.Now;
    public string ModelName { get; set; } = "";
    public string WorkspacePath { get; set; } = "";

    public List<SessionMessage> History { get; set; } = new();
    public int MessageCount { get; set; }

    public string PlanText { get; set; } = "";
    public string CurrentStep { get; set; } = "";
    public int StepNumber { get; set; }
    public List<string> CompletedSteps { get; set; } = new();
    public string LastTask { get; set; } = "";
    public string LastError { get; set; } = "";
}

public class WorkspaceSessionData
{
    public string SessionId { get; set; } = Guid.NewGuid().ToString();
    public string SessionType { get; set; } = "workspace";
    public string Title { get; set; } = "";
    public DateTime CreatedAt { get; set; } = DateTime.Now;
    public DateTime UpdatedAt { get; set; } = DateTime.Now;

    public string ProjectPath { get; set; } = "";
    public List<string> ExpandedFolders { get; set; } = new();
    public string SelectedFilePath { get; set; } = "";
    public string SearchText { get; set; } = "";
    public double ScrollOffset { get; set; }
}

public class SessionIndexEntry
{
    public string SessionId { get; set; } = "";
    public string SessionType { get; set; } = "";
    public string Title { get; set; } = "";
    public DateTime CreatedAt { get; set; }
    public DateTime UpdatedAt { get; set; }
    public string ModelName { get; set; } = "";
    public int MessageCount { get; set; }
}
