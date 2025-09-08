//! File system walking functionality with exclusion support

use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

use crate::cli::Config;

/// Iterator for walking files with filtering
pub struct FileWalker {
    entries: Box<dyn Iterator<Item = Result<DirEntry, walkdir::Error>>>,
    exclude_patterns: Vec<String>,
    exclude_dir_patterns: Vec<String>,
}

impl FileWalker {
    /// Create a new file walker for the given paths
    pub fn new(paths: &[String], config: &Config) -> Self {
        let exclude_patterns = config.exclude.clone();
        let mut exclude_dir_patterns = config.exclude_dir.clone();

        // Always exclude .git directories by default
        exclude_dir_patterns.push(".git".to_string());

        if config.recursive {
            // Build iterator for recursive search
            let entries: Box<dyn Iterator<Item = Result<DirEntry, walkdir::Error>>> =
                if paths.is_empty() {
                    // Search current directory
                    Box::new(WalkDir::new(".").into_iter())
                } else {
                    // Search specified paths
                    let mut all_entries = Vec::new();
                    for path in paths {
                        let walker = WalkDir::new(path);
                        all_entries.extend(walker.into_iter());
                    }
                    Box::new(all_entries.into_iter())
                };

            Self {
                entries,
                exclude_patterns,
                exclude_dir_patterns,
            }
        } else {
            // Non-recursive - just the specified files/directories
            let file_paths: Vec<Result<DirEntry, walkdir::Error>> = paths
                .iter()
                .filter_map(|path| {
                    let path = Path::new(path);
                    if path.is_file() {
                        // Create a mock DirEntry for the file
                        WalkDir::new(path).max_depth(0).into_iter().next()
                    } else if path.is_dir() {
                        // For directories in non-recursive mode, list immediate children
                        None // We'll handle this case separately
                    } else {
                        None
                    }
                })
                .collect();

            Self {
                entries: Box::new(file_paths.into_iter()),
                exclude_patterns,
                exclude_dir_patterns,
            }
        }
    }

    /// Check if a path should be excluded based on patterns
    fn should_exclude(&self, entry: &DirEntry) -> bool {
        let path = entry.path();
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");

        // Check directory exclusions
        if entry.file_type().is_dir() {
            for pattern in &self.exclude_dir_patterns {
                if matches_pattern(file_name, pattern) {
                    return true;
                }
            }
        }

        // Check file exclusions
        for pattern in &self.exclude_patterns {
            if matches_pattern(file_name, pattern) {
                return true;
            }
        }

        false
    }
}

impl Iterator for FileWalker {
    type Item = PathBuf;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.entries.next() {
                Some(Ok(entry)) => {
                    // Skip excluded paths
                    if self.should_exclude(&entry) {
                        continue;
                    }

                    // Only return files, not directories
                    if entry.file_type().is_file() {
                        return Some(entry.path().to_path_buf());
                    }
                }
                Some(Err(_)) => {
                    // Skip entries that couldn't be read
                    continue;
                }
                None => return None,
            }
        }
    }
}

/// Simple glob-like pattern matching
/// Supports * wildcards only for simplicity
fn matches_pattern(text: &str, pattern: &str) -> bool {
    if pattern == "*" {
        return true;
    }

    if pattern.contains('*') {
        // Simple wildcard matching
        let parts: Vec<&str> = pattern.split('*').collect();
        if parts.len() == 2 {
            let prefix = parts[0];
            let suffix = parts[1];

            return text.starts_with(prefix)
                && text.ends_with(suffix)
                && text.len() >= prefix.len() + suffix.len();
        }
    }

    // Exact match
    text == pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_matching() {
        assert!(matches_pattern("test.txt", "*.txt"));
        assert!(matches_pattern("hello.log", "*.log"));
        assert!(!matches_pattern("test.txt", "*.log"));
        assert!(matches_pattern("exact", "exact"));
        assert!(!matches_pattern("test", "exact"));
        assert!(matches_pattern("anything", "*"));
    }
}

