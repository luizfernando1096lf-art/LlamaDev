pub struct BuildDetector;

impl BuildDetector {
    pub fn detect_build_command(&self, project_path: &str) -> Option<String> {
        let _ = project_path;
        None
    }
}
