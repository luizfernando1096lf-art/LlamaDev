#[derive(Debug, Clone)]
pub struct ContextBudget {
    pub max_files: usize,
    pub max_total_bytes: u64,
}

impl Default for ContextBudget {
    fn default() -> Self {
        Self {
            max_files: 20,
            max_total_bytes: 100 * 1024, // 100 KB
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileWithSize {
    pub path: String,
    pub size_bytes: u64,
    pub pinned: bool,
}

impl FileWithSize {
    pub fn new(path: impl Into<String>, size_bytes: u64) -> Self {
        Self {
            path: path.into(),
            size_bytes,
            pinned: false,
        }
    }

    pub fn pinned(mut self) -> Self {
        self.pinned = true;
        self
    }
}

pub fn apply_budget(files: Vec<FileWithSize>, budget: &ContextBudget) -> Vec<FileWithSize> {
    let mut pinned = Vec::new();
    let mut unpinned = Vec::new();

    for file in files {
        if file.pinned {
            pinned.push(file);
        } else {
            unpinned.push(file);
        }
    }

    let pinned_bytes: u64 = pinned.iter().map(|f| f.size_bytes).sum();
    // Cap pinned: if pinned alone exceeds budget, truncate pinned to fit
    let mut result = Vec::new();
    let mut pinned_remaining = budget.max_total_bytes;
    for f in pinned {
        if result.len() >= budget.max_files {
            break;
        }
        if f.size_bytes > pinned_remaining {
            continue;
        }
        pinned_remaining -= f.size_bytes;
        result.push(f);
    }
    let pinned_bytes_actual: u64 = result.iter().map(|f| f.size_bytes).sum();

    let mut remaining_bytes = budget.max_total_bytes.saturating_sub(pinned_bytes_actual);
    // Also cap pinned_bytes reported correctly
    let _ = pinned_bytes; // original sum kept for compatibility but not used for remaining

    for file in unpinned {
        if result.len() >= budget.max_files {
            break;
        }

        if file.size_bytes > remaining_bytes {
            continue;
        }

        remaining_bytes -= file.size_bytes;
        result.push(file);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_file(path: &str, size: u64) -> FileWithSize {
        FileWithSize::new(path, size)
    }

    #[test]
    fn test_no_limits_needed() {
        let files = vec![make_file("a.rs", 100), make_file("b.rs", 200)];
        let budget = ContextBudget {
            max_files: 10,
            max_total_bytes: 1000,
        };

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_max_files_limit() {
        let files = vec![
            make_file("a.rs", 10),
            make_file("b.rs", 10),
            make_file("c.rs", 10),
            make_file("d.rs", 10),
            make_file("e.rs", 10),
        ];
        let budget = ContextBudget {
            max_files: 3,
            max_total_bytes: 1000,
        };

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].path, "a.rs");
        assert_eq!(result[2].path, "c.rs");
    }

    #[test]
    fn test_max_bytes_limit() {
        let files = vec![
            make_file("a.rs", 50),
            make_file("b.rs", 50),
            make_file("c.rs", 50),
        ];
        let budget = ContextBudget {
            max_files: 10,
            max_total_bytes: 120,
        };

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].path, "a.rs");
        assert_eq!(result[1].path, "b.rs");
    }

    #[test]
    fn test_empty_input() {
        let files = vec![];
        let budget = ContextBudget::default();

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_pinned_files_always_included() {
        let files = vec![
            make_file("a.rs", 10).pinned(),
            make_file("b.rs", 10).pinned(),
        ];
        let budget = ContextBudget {
            max_files: 1,
            max_total_bytes: 1000,
        };

        let result = apply_budget(files, &budget);
        // Pinned now respects max_files cap (DoS fix) — only 1 fits
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_pinned_takes_budget_first() {
        let files = vec![
            make_file("a.rs", 10).pinned(),
            make_file("b.rs", 10),
            make_file("c.rs", 10),
        ];
        let budget = ContextBudget {
            max_files: 2,
            max_total_bytes: 1000,
        };

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 2);
        assert!(result[0].pinned);
        assert!(!result[1].pinned);
    }

    #[test]
    fn test_unpinned_removed_when_limit_reached() {
        let files = vec![
            make_file("a.rs", 10),
            make_file("b.rs", 10),
            make_file("c.rs", 10).pinned(),
        ];
        let budget = ContextBudget {
            max_files: 2,
            max_total_bytes: 1000,
        };

        let result = apply_budget(files, &budget);
        assert_eq!(result.len(), 2);
        assert!(result.iter().any(|f| f.path == "c.rs" && f.pinned));
        assert!(result.iter().filter(|f| !f.pinned).count() == 1);
    }
}
