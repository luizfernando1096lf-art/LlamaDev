use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: String,
    pub size_bytes: u64,
    pub modified: SystemTime,
}

pub fn sort_files(mut files: Vec<FileEntry>) -> Vec<FileEntry> {
    files.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then(a.size_bytes.cmp(&b.size_bytes))
            .then(a.path.cmp(&b.path))
    });
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn make_entry(path: &str, size: u64, seconds_ago: u64) -> FileEntry {
        let modified = SystemTime::now() - Duration::from_secs(seconds_ago);
        FileEntry {
            path: path.to_string(),
            size_bytes: size,
            modified,
        }
    }

    #[test]
    fn test_sort_by_recently_modified() {
        let files = vec![
            make_entry("old.rs", 100, 3600),
            make_entry("new.rs", 100, 60),
        ];

        let result = sort_files(files);
        assert_eq!(result[0].path, "new.rs");
        assert_eq!(result[1].path, "old.rs");
    }

    #[test]
    fn test_sort_by_size_when_same_time() {
        let files = vec![
            make_entry("large.rs", 1000, 60),
            make_entry("small.rs", 100, 60),
        ];

        let result = sort_files(files);
        assert_eq!(result[0].path, "small.rs");
        assert_eq!(result[1].path, "large.rs");
    }

    #[test]
    fn test_sort_alphabetical_tiebreak() {
        let files = vec![make_entry("z.rs", 100, 60), make_entry("a.rs", 100, 60)];

        let result = sort_files(files);
        assert_eq!(result[0].path, "a.rs");
        assert_eq!(result[1].path, "z.rs");
    }

    #[test]
    fn test_sort_combined() {
        let files = vec![
            make_entry("c.rs", 300, 60),
            make_entry("a.rs", 100, 3600),
            make_entry("b.rs", 200, 60),
            make_entry("d.rs", 50, 60),
        ];

        let result = sort_files(files);
        assert_eq!(result[0].path, "d.rs"); // same time, smallest
        assert_eq!(result[1].path, "b.rs"); // same time, medium
        assert_eq!(result[2].path, "c.rs"); // same time, largest
        assert_eq!(result[3].path, "a.rs"); // oldest
    }
}
