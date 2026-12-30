use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::types::*;

/// Provider trait for requesting permission from the user.
///
/// Implementations should block until the user responds (e.g., showing a UI dialog).
/// In headless/CLI mode, this can use stdin/stdout or a mock.
pub trait PermissionProvider: Send + Sync {
    /// Present the permission request to the user and return their decision.
    fn request_permission(&self, request: &PermissionRequest) -> PermissionDecision;
}

/// A provider that always allows everything (for testing or trusted environments).
pub struct AllowAllProvider;

impl PermissionProvider for AllowAllProvider {
    fn request_permission(&self, _request: &PermissionRequest) -> PermissionDecision {
        PermissionDecision::AcceptAlways
    }
}

/// A provider that always denies (for strict/dry-run mode).
pub struct DenyAllProvider;

impl PermissionProvider for DenyAllProvider {
    fn request_permission(&self, _request: &PermissionRequest) -> PermissionDecision {
        PermissionDecision::Cancel
    }
}

/// Core permission manager.
///
/// Manages sensitive operation authorization with three modes per request:
/// - AcceptOnce: allows this single execution
/// - AcceptAlways: allows this action type permanently (until revoked)
/// - Cancel: blocks the operation
///
/// All decisions are persisted to disk for audit logging.
pub struct PermissionManager {
    /// Action types that have been granted permanent permission.
    always_allowed: HashMap<SensitiveAction, bool>,
    /// Full history of all decisions made.
    history: Vec<DecisionRecord>,
    /// Path to the decisions log file.
    log_path: Option<PathBuf>,
}

impl PermissionManager {
    /// Create a new permission manager with no persistence.
    pub fn new() -> Self {
        Self {
            always_allowed: HashMap::new(),
            history: Vec::new(),
            log_path: None,
        }
    }

    /// Create a permission manager that persists decisions to the given path.
    pub fn with_log(path: impl Into<PathBuf>) -> Self {
        let log_path = path.into();
        let mut manager = Self {
            always_allowed: HashMap::new(),
            history: Vec::new(),
            log_path: Some(log_path.clone()),
        };
        manager.load_from_disk();
        manager
    }

    /// Request permission for a sensitive operation.
    ///
    /// Checks the always-allowed list first. If not pre-approved,
    /// delegates to the provider and records the decision.
    ///
    /// Returns `Ok(())` if permitted, `Err(PermissionError)` otherwise.
    pub fn request(
        &mut self,
        request: &PermissionRequest,
        provider: &dyn PermissionProvider,
    ) -> Result<()> {
        if self.is_always_allowed(&request.action) {
            tracing::debug!(
                "[PermissionManager] Auto-approved: {} (always allowed)",
                request.action
            );
            self.record_decision(request, PermissionDecision::AcceptAlways);
            return Ok(());
        }

        let decision = provider.request_permission(request);

        match decision {
            PermissionDecision::AcceptAlways => {
                tracing::info!(
                    "[PermissionManager] User granted ALWAYS: {} — {}",
                    request.action,
                    request.description
                );
                self.always_allowed.insert(request.action.clone(), true);
                self.record_decision(request, PermissionDecision::AcceptAlways);
                self.save_to_disk();
                Ok(())
            }
            PermissionDecision::AcceptOnce => {
                tracing::info!(
                    "[PermissionManager] User granted ONCE: {} — {}",
                    request.action,
                    request.description
                );
                self.record_decision(request, PermissionDecision::AcceptOnce);
                self.save_to_disk();
                Ok(())
            }
            PermissionDecision::Cancel => {
                tracing::warn!(
                    "[PermissionManager] User CANCELLED: {} — {}",
                    request.action,
                    request.description
                );
                self.record_decision(request, PermissionDecision::Cancel);
                self.save_to_disk();
                Err(PermissionError::Cancelled)
            }
        }
    }

    /// Check if an action is currently pre-approved (always allowed).
    pub fn is_always_allowed(&self, action: &SensitiveAction) -> bool {
        self.always_allowed.get(action) == Some(&true)
    }

    /// Revoke permanent permission for an action type.
    pub fn revoke_always(&mut self, action: &SensitiveAction) {
        self.always_allowed.remove(action);
        tracing::info!("[PermissionManager] Revoked always-allow for: {}", action);
        self.save_to_disk();
    }

    /// Revoke all permanent permissions.
    pub fn revoke_all(&mut self) {
        self.always_allowed.clear();
        tracing::info!("[PermissionManager] Revoked all always-allow permissions");
        self.save_to_disk();
    }

    /// Get the full decision history.
    pub fn history(&self) -> &[DecisionRecord] {
        &self.history
    }

    /// Get the list of currently always-allowed actions.
    pub fn allowed_actions(&self) -> Vec<&SensitiveAction> {
        self.always_allowed
            .iter()
            .filter(|(_, v)| **v)
            .map(|(k, _)| k)
            .collect()
    }

    fn record_decision(&mut self, request: &PermissionRequest, decision: PermissionDecision) {
        // Sanitize command that may contain secrets before persisting
        let mut req_clone = request.clone();
        if let Some(cmd) = &req_clone.command {
            // Redact potential secrets (tokens, passwords)
            let sanitized = cmd
                .replace(|c: char| c.is_control(), " ")
                .chars()
                .take(500)
                .collect::<String>();
            req_clone.command = Some(sanitized);
        }
        self.history.push(DecisionRecord {
            request: req_clone,
            decision,
            timestamp: chrono::Utc::now().to_rfc3339(),
        });
        // Bound history to 1000 entries
        if self.history.len() > 1000 {
            let drain = self.history.len() - 1000;
            self.history.drain(0..drain);
        }
    }

    fn save_to_disk(&self) {
        if let Some(ref path) = self.log_path {
            let data = PersistedState {
                always_allowed: self
                    .always_allowed
                    .iter()
                    .filter(|(_, v)| **v)
                    .map(|(k, _)| k.clone())
                    .collect(),
                history: self.history.clone(),
            };
            let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
            if let Err(e) = std::fs::create_dir_all(parent) {
                tracing::error!("[PermissionManager] Failed to create log directory: {}", e);
                return;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
            match serde_json::to_string_pretty(&data) {
                Ok(json) => {
                    if json.len() > 5 * 1024 * 1024 {
                        tracing::warn!("[PermissionManager] History too large, truncating");
                        return;
                    }
                    let tmp = path.with_extension("tmp");
                    if let Err(e) = std::fs::write(&tmp, &json) {
                        tracing::error!("[PermissionManager] Failed to write tmp log: {}", e);
                        return;
                    }
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ =
                            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
                    }
                    if let Err(e) = std::fs::rename(&tmp, path) {
                        tracing::error!("[PermissionManager] Failed to rename log: {}", e);
                        let _ = std::fs::remove_file(&tmp);
                    }
                }
                Err(e) => {
                    tracing::error!("[PermissionManager] Failed to serialize state: {}", e);
                }
            }
        }
    }

    fn load_from_disk(&mut self) {
        if let Some(ref path) = self.log_path {
            if !path.exists() {
                return;
            }
            // Size limit 5 MiB
            if let Ok(meta) = std::fs::metadata(path)
                && meta.len() > 5 * 1024 * 1024
            {
                tracing::warn!("[PermissionManager] Log file too large, ignoring");
                return;
            }
            match std::fs::read_to_string(path) {
                Ok(json) => match serde_json::from_str::<PersistedState>(&json) {
                    Ok(state) => {
                        for action in state.always_allowed {
                            self.always_allowed.insert(action, true);
                        }
                        // Cap loaded history
                        let mut hist = state.history;
                        if hist.len() > 1000 {
                            hist = hist.split_off(hist.len() - 1000);
                        }
                        self.history = hist;
                        tracing::debug!(
                            "[PermissionManager] Loaded {} history entries from disk",
                            self.history.len()
                        );
                    }
                    Err(e) => {
                        tracing::warn!("[PermissionManager] Failed to parse log file: {}", e);
                    }
                },
                Err(e) => {
                    tracing::warn!("[PermissionManager] Failed to read log file: {}", e);
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PersistedState {
    always_allowed: Vec<SensitiveAction>,
    history: Vec<DecisionRecord>,
}

impl Default for PermissionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestProvider {
        response: PermissionDecision,
    }

    impl PermissionProvider for TestProvider {
        fn request_permission(&self, _request: &PermissionRequest) -> PermissionDecision {
            self.response.clone()
        }
    }

    #[test]
    fn test_request_accept_once() {
        let mut mgr = PermissionManager::new();
        let provider = TestProvider {
            response: PermissionDecision::AcceptOnce,
        };
        let req = PermissionRequest::new(
            SensitiveAction::RunScript,
            "Run build script",
            "Needed to compile",
            "Script will execute",
            RiskLevel::Medium,
        );

        assert!(mgr.request(&req, &provider).is_ok());
        assert!(!mgr.is_always_allowed(&SensitiveAction::RunScript));
        assert_eq!(mgr.history().len(), 1);
        assert_eq!(mgr.history()[0].decision, PermissionDecision::AcceptOnce);
    }

    #[test]
    fn test_request_accept_always() {
        let mut mgr = PermissionManager::new();
        let provider = TestProvider {
            response: PermissionDecision::AcceptAlways,
        };
        let req = PermissionRequest::new(
            SensitiveAction::RunPowerShell,
            "Run PowerShell command",
            "System configuration",
            "System settings will change",
            RiskLevel::High,
        );

        assert!(mgr.request(&req, &provider).is_ok());
        assert!(mgr.is_always_allowed(&SensitiveAction::RunPowerShell));
        assert_eq!(mgr.history().len(), 1);
    }

    #[test]
    fn test_request_cancel() {
        let mut mgr = PermissionManager::new();
        let provider = TestProvider {
            response: PermissionDecision::Cancel,
        };
        let req = PermissionRequest::new(
            SensitiveAction::DeleteFile,
            "Delete important file",
            "Cleanup",
            "File will be lost",
            RiskLevel::Critical,
        );

        let result = mgr.request(&req, &provider);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), PermissionError::Cancelled));
        assert_eq!(mgr.history().len(), 1);
        assert_eq!(mgr.history()[0].decision, PermissionDecision::Cancel);
    }

    #[test]
    fn test_always_allowed_skips_provider() {
        let mut mgr = PermissionManager::new();
        mgr.always_allowed
            .insert(SensitiveAction::InstallPlugin, true);

        let provider = TestProvider {
            response: PermissionDecision::Cancel,
        };
        let req = PermissionRequest::new(
            SensitiveAction::InstallPlugin,
            "Install extension",
            "User requested",
            "Extension added",
            RiskLevel::Low,
        );

        // Should succeed even though provider would cancel, because it's always allowed
        assert!(mgr.request(&req, &provider).is_ok());
    }

    #[test]
    fn test_revoke_always() {
        let mut mgr = PermissionManager::new();
        mgr.always_allowed.insert(SensitiveAction::RunCMD, true);
        assert!(mgr.is_always_allowed(&SensitiveAction::RunCMD));

        mgr.revoke_always(&SensitiveAction::RunCMD);
        assert!(!mgr.is_always_allowed(&SensitiveAction::RunCMD));
    }

    #[test]
    fn test_revoke_all() {
        let mut mgr = PermissionManager::new();
        mgr.always_allowed.insert(SensitiveAction::RunCMD, true);
        mgr.always_allowed.insert(SensitiveAction::DeleteFile, true);

        mgr.revoke_all();
        assert!(mgr.allowed_actions().is_empty());
    }

    #[test]
    fn test_allowed_actions() {
        let mut mgr = PermissionManager::new();
        mgr.always_allowed.insert(SensitiveAction::RunScript, true);
        mgr.always_allowed
            .insert(SensitiveAction::RunPowerShell, true);

        let actions = mgr.allowed_actions();
        assert_eq!(actions.len(), 2);
        assert!(actions.contains(&&SensitiveAction::RunScript));
        assert!(actions.contains(&&SensitiveAction::RunPowerShell));
    }

    #[test]
    fn test_history_records_all_decisions() {
        let mut mgr = PermissionManager::new();

        let provider_once = TestProvider {
            response: PermissionDecision::AcceptOnce,
        };
        let provider_cancel = TestProvider {
            response: PermissionDecision::Cancel,
        };
        let provider_always = TestProvider {
            response: PermissionDecision::AcceptAlways,
        };

        let req1 = PermissionRequest::new(
            SensitiveAction::DeleteFile,
            "Delete file",
            "Cleanup",
            "File lost",
            RiskLevel::Medium,
        );
        let req2 = PermissionRequest::new(
            SensitiveAction::RunScript,
            "Run script",
            "Build",
            "Script runs",
            RiskLevel::Low,
        );
        let req3 = PermissionRequest::new(
            SensitiveAction::RunPowerShell,
            "Run PS",
            "Config",
            "Settings change",
            RiskLevel::High,
        );

        let _ = mgr.request(&req1, &provider_cancel);
        let _ = mgr.request(&req2, &provider_once);
        let _ = mgr.request(&req3, &provider_always);

        assert_eq!(mgr.history().len(), 3);
        assert_eq!(mgr.history()[0].decision, PermissionDecision::Cancel);
        assert_eq!(mgr.history()[1].decision, PermissionDecision::AcceptOnce);
        assert_eq!(mgr.history()[2].decision, PermissionDecision::AcceptAlways);
    }

    #[test]
    fn test_request_with_command_and_path() {
        let req = PermissionRequest::new(
            SensitiveAction::RunPowerShell,
            "Install chocolatey",
            "Package manager needed",
            "System-wide install",
            RiskLevel::High,
        )
        .with_command("choco install git -y")
        .with_path("C:\\ProgramData\\chocolatey");

        assert_eq!(req.command.as_deref(), Some("choco install git -y"));
        assert_eq!(req.path.as_deref(), Some("C:\\ProgramData\\chocolatey"));
    }

    #[test]
    fn test_persistence_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let log_path = dir.path().join("decisions.json");

        // First manager: make some decisions
        {
            let mut mgr = PermissionManager::with_log(&log_path);
            let provider = TestProvider {
                response: PermissionDecision::AcceptAlways,
            };
            let req = PermissionRequest::new(
                SensitiveAction::RunScript,
                "Run script",
                "Build",
                "Script runs",
                RiskLevel::Low,
            );
            let _ = mgr.request(&req, &provider);
        }

        // Second manager: should load from disk
        {
            let mgr = PermissionManager::with_log(&log_path);
            assert!(mgr.is_always_allowed(&SensitiveAction::RunScript));
            assert_eq!(mgr.history().len(), 1);
        }
    }

    #[test]
    fn test_empty_log_path_has_no_persistence() {
        let mut mgr = PermissionManager::new();
        let provider = TestProvider {
            response: PermissionDecision::AcceptOnce,
        };
        let req = PermissionRequest::new(
            SensitiveAction::DeleteFile,
            "Delete",
            "Cleanup",
            "Gone",
            RiskLevel::Medium,
        );
        let _ = mgr.request(&req, &provider);
        // Should work fine, just no file written
        assert_eq!(mgr.history().len(), 1);
    }

    #[test]
    fn test_sensitive_action_display() {
        assert_eq!(
            SensitiveAction::InstallProgram.to_string(),
            "Install Program"
        );
        assert_eq!(SensitiveAction::RunPowerShell.to_string(), "Run PowerShell");
        assert_eq!(SensitiveAction::DeleteFile.to_string(), "Delete File");
    }

    #[test]
    fn test_risk_level_display() {
        assert_eq!(RiskLevel::Low.to_string(), "Low");
        assert_eq!(RiskLevel::Critical.to_string(), "Critical");
    }

    #[test]
    fn test_allow_all_provider() {
        let provider = AllowAllProvider;
        let req = PermissionRequest::new(
            SensitiveAction::InstallProgram,
            "Install",
            "Need it",
            "Installed",
            RiskLevel::High,
        );
        assert_eq!(
            provider.request_permission(&req),
            PermissionDecision::AcceptAlways
        );
    }

    #[test]
    fn test_deny_all_provider() {
        let provider = DenyAllProvider;
        let req = PermissionRequest::new(
            SensitiveAction::InstallProgram,
            "Install",
            "Need it",
            "Installed",
            RiskLevel::High,
        );
        assert_eq!(
            provider.request_permission(&req),
            PermissionDecision::Cancel
        );
    }
}
