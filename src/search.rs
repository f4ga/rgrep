//! Search functionality for pattern matching

use std::borrow::Cow;
use regex::Regex;

use crate::cli::{Config, ColorMode};

/// Result of a line match
#[derive(Debug, Clone)]
pub struct MatchResult {
    /// The original line content
    pub line: String,
    /// Line number (1-based)
    pub line_number: usize,
    /// Whether this line matched the pattern
    pub matched: bool,
}

/// Context line information
#[derive(Debug, Clone)]
pub struct ContextLine {
    /// The line content
    pub line: String,
    /// Line number (1-based)
    pub line_number: usize,
    /// Type of context line
    pub context_type: ContextType,
}

/// Type of context line
#[derive(Debug, Clone, PartialEq)]
pub enum ContextType {
    /// Line before a match
    Before,
    /// Actual matching line
    Match,
    /// Line after a match
    After,
}

/// Search statistics
#[derive(Debug, Default)]
pub struct SearchStats {
    /// Number of matching lines
    pub matching_lines: usize,
    /// Total number of lines processed
    pub total_lines: usize,
    /// Whether any matches were found
    pub has_matches: bool,
}

/// Color configuration
#[derive(Debug)]
pub struct ColorConfig {
    /// Whether to use colors
    pub enabled: bool,
}

impl ColorConfig {
    pub fn new(color_mode: &ColorMode) -> Self {
        let enabled = match color_mode {
            ColorMode::Always => true,
            ColorMode::Never => false,
            ColorMode::Auto => is_terminal(),
        };
        Self { enabled }
    }

    /// Apply color to matching text
    pub fn colorize_match(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[31m{}\x1b[0m", text) // Red color for matches
        } else {
            text.to_string()
        }
    }

    /// Apply color to filename
    pub fn colorize_filename(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[35m{}\x1b[0m", text) // Magenta color for filenames
        } else {
            text.to_string()
        }
    }

    /// Apply color to line numbers
    pub fn colorize_line_number(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[32m{}\x1b[0m", text) // Green color for line numbers
        } else {
            text.to_string()
        }
    }

    /// Apply color to context separator
    pub fn colorize_separator(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[36m{}\x1b[0m", text) // Cyan color for separators
        } else {
            text.to_string()
        }
    }
}

/// Check if stdout is a terminal (TTY)
fn is_terminal() -> bool {
    use is_terminal::IsTerminal;
    std::io::stdout().is_terminal()
}

/// A matcher that can check if a line matches the pattern
pub trait Matcher {
    /// Check if the given line matches
    fn matches(&self, line: &str) -> bool;
}

/// Case-sensitive literal matcher
pub struct LiteralMatcher {
    pattern: String,
}

impl LiteralMatcher {
    pub fn new(pattern: String) -> Self {
        Self { pattern }
    }
}

impl Matcher for LiteralMatcher {
    fn matches(&self, line: &str) -> bool {
        line.contains(&self.pattern)
    }
}

/// Case-insensitive literal matcher
pub struct CaseInsensitiveMatcher {
    pattern_lower: String,
}

impl CaseInsensitiveMatcher {
    pub fn new(pattern: String) -> Self {
        Self {
            pattern_lower: pattern.to_lowercase(),
        }
    }
}

impl Matcher for CaseInsensitiveMatcher {
    fn matches(&self, line: &str) -> bool {
        // Use Cow to avoid unnecessary allocations for ASCII-only content
        let line_lower: Cow<str> = if line.is_ascii() {
            Cow::Owned(line.to_ascii_lowercase())
        } else {
            Cow::Owned(line.to_lowercase())
        };

        line_lower.contains(&self.pattern_lower)
    }
}

/// Regular expression matcher
pub struct RegexMatcher {
    regex: Regex,
}

impl RegexMatcher {
    pub fn new(pattern: &str, ignore_case: bool) -> Result<Self, regex::Error> {
        let pattern = if ignore_case {
            format!("(?i){}", pattern)
        } else {
            pattern.to_string()
        };
        let regex = Regex::new(&pattern)?;
        Ok(Self { regex })
    }
}

impl Matcher for RegexMatcher {
    fn matches(&self, line: &str) -> bool {
        self.regex.is_match(line)
    }
}

/// Inverted matcher (wraps another matcher and inverts results)
pub struct InvertMatcher<M: Matcher> {
    inner: M,
}

impl<M: Matcher> InvertMatcher<M> {
    pub fn new(inner: M) -> Self {
        Self { inner }
    }
}

impl<M: Matcher> Matcher for InvertMatcher<M> {
    fn matches(&self, line: &str) -> bool {
        !self.inner.matches(line)
    }
}

/// Create the appropriate matcher based on configuration
pub fn create_matcher(config: &Config) -> Result<Box<dyn Matcher>, regex::Error> {
    let base_matcher: Box<dyn Matcher> = if config.regex {
        // Use regex matcher
        Box::new(RegexMatcher::new(&config.pattern, config.ignore_case)?)
    } else if config.ignore_case {
        // Use case-insensitive literal matcher
        Box::new(CaseInsensitiveMatcher::new(config.pattern.clone()))
    } else {
        // Use case-sensitive literal matcher
        Box::new(LiteralMatcher::new(config.pattern.clone()))
    };

    if config.invert_match {
        // Wrap in invert matcher - this requires some gymnastics due to trait objects
        if config.regex {
            let regex_matcher = RegexMatcher::new(&config.pattern, config.ignore_case)?;
            Ok(Box::new(InvertMatcher::new(regex_matcher)))
        } else if config.ignore_case {
            let case_matcher = CaseInsensitiveMatcher::new(config.pattern.clone());
            Ok(Box::new(InvertMatcher::new(case_matcher)))
        } else {
            let literal_matcher = LiteralMatcher::new(config.pattern.clone());
            Ok(Box::new(InvertMatcher::new(literal_matcher)))
        }
    } else {
        Ok(base_matcher)
    }
}

/// Search through lines and yield match results
pub fn search_lines<I>(
    lines: I,
    matcher: &dyn Matcher,
) -> impl Iterator<Item = MatchResult> + use<'_, I>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    lines.enumerate().filter_map(|(idx, line_result)| {
        match line_result {
            Ok(line) => {
                let line_number = idx + 1;
                let matched = matcher.matches(&line);
                Some(MatchResult {
                    line,
                    line_number,
                    matched,
                })
            }
            Err(_) => None, // Skip lines that couldn't be read
        }
    })
}

/// Search through lines with context support
pub fn search_lines_with_context<I>(
    lines: I,
    matcher: &dyn Matcher,
    before_context: usize,
    after_context: usize,
) -> Vec<ContextLine>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    let all_lines: Vec<_> = lines
        .enumerate()
        .filter_map(|(idx, line_result)| {
            match line_result {
                Ok(line) => {
                    let line_number = idx + 1;
                    let matched = matcher.matches(&line);
                    Some((line, line_number, matched))
                }
                Err(_) => None, // Skip lines that couldn't be read
            }
        })
        .collect();

    let mut result = Vec::new();
    let mut i = 0;

    while i < all_lines.len() {
        let (ref line, line_number, matched) = all_lines[i];

        if matched {
            // Add before context
            let start = if before_context > i { 0 } else { i - before_context };
            for j in start..i {
                let (ref ctx_line, ctx_line_number, _) = all_lines[j];
                result.push(ContextLine {
                    line: ctx_line.clone(),
                    line_number: ctx_line_number,
                    context_type: ContextType::Before,
                });
            }

            // Add the matching line
            result.push(ContextLine {
                line: line.clone(),
                line_number,
                context_type: ContextType::Match,
            });

            // Add after context
            let end = std::cmp::min(i + after_context + 1, all_lines.len());
            for j in (i + 1)..end {
                let (ref ctx_line, ctx_line_number, _) = all_lines[j];
                result.push(ContextLine {
                    line: ctx_line.clone(),
                    line_number: ctx_line_number,
                    context_type: ContextType::After,
                });
            }

            // Skip the lines we've already processed for after context
            i = end;
        } else {
            i += 1;
        }
    }

    result
}

/// Format output for a match with color support
pub fn format_match_with_color(
    match_result: &MatchResult,
    source_name: Option<&str>,
    show_filename: bool,
    show_line_numbers: bool,
    color_config: &ColorConfig,
    pattern: Option<&str>,
) -> String {
    let mut output = String::new();

    // Add filename prefix if needed
    if show_filename {
        if let Some(name) = source_name {
            output.push_str(&color_config.colorize_filename(name));
            output.push(':');
        }
    }

    // Add line number if needed
    if show_line_numbers {
        let line_num = format!("{}", match_result.line_number);
        output.push_str(&color_config.colorize_line_number(&line_num));
        output.push(':');
    }

    // Add the actual line content with highlighting
    let line_content = if let Some(pattern) = pattern {
        highlight_pattern(&match_result.line, pattern, color_config)
    } else {
        match_result.line.clone()
    };
    output.push_str(&line_content);

    output
}

/// Format output for a context line
pub fn format_context_line(
    context_line: &ContextLine,
    source_name: Option<&str>,
    show_filename: bool,
    show_line_numbers: bool,
    color_config: &ColorConfig,
    pattern: Option<&str>,
) -> String {
    let mut output = String::new();

    // Add filename prefix if needed
    if show_filename {
        if let Some(name) = source_name {
            output.push_str(&color_config.colorize_filename(name));
            match context_line.context_type {
                ContextType::Match => output.push(':'),
                _ => output.push('-'),
            }
        }
    }

    // Add line number if needed
    if show_line_numbers {
        let line_num = format!("{}", context_line.line_number);
        output.push_str(&color_config.colorize_line_number(&line_num));
        match context_line.context_type {
            ContextType::Match => output.push(':'),
            _ => output.push('-'),
        }
    }

    // Add the actual line content with highlighting for matches
    let line_content = if context_line.context_type == ContextType::Match {
        if let Some(pattern) = pattern {
            highlight_pattern(&context_line.line, pattern, color_config)
        } else {
            context_line.line.clone()
        }
    } else {
        context_line.line.clone()
    };
    output.push_str(&line_content);

    output
}

/// Highlight pattern in a line (simple substring highlighting)
fn highlight_pattern(line: &str, pattern: &str, color_config: &ColorConfig) -> String {
    if !color_config.enabled {
        return line.to_string();
    }

    // Simple case-sensitive replacement for now
    // For regex patterns, this would need more complex logic
    line.replace(pattern, &color_config.colorize_match(pattern))
}

/// Legacy format function for backwards compatibility
pub fn format_match(
    match_result: &MatchResult,
    source_name: Option<&str>,
    show_filename: bool,
    show_line_numbers: bool,
) -> String {
    let color_config = ColorConfig { enabled: false };
    format_match_with_color(
        match_result,
        source_name,
        show_filename,
        show_line_numbers,
        &color_config,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_matcher() {
        let matcher = LiteralMatcher::new("test".to_string());
        assert!(matcher.matches("this is a test"));
        assert!(matcher.matches("testing"));
        assert!(!matcher.matches("this is a TEST"));
        assert!(!matcher.matches("no match here"));
    }

    #[test]
    fn test_case_insensitive_matcher() {
        let matcher = CaseInsensitiveMatcher::new("Test".to_string());
        assert!(matcher.matches("this is a test"));
        assert!(matcher.matches("this is a TEST"));
        assert!(matcher.matches("Testing"));
        assert!(!matcher.matches("no match here"));
    }

    #[test]
    fn test_format_match() {
        let match_result = MatchResult {
            line: "hello world".to_string(),
            line_number: 42,
            matched: true,
        };

        // Basic formatting
        assert_eq!(
            format_match(&match_result, None, false, false),
            "hello world"
        );

        // With line numbers
        assert_eq!(
            format_match(&match_result, None, false, true),
            "42:hello world"
        );

        // With filename
        assert_eq!(
            format_match(&match_result, Some("test.txt"), true, false),
            "test.txt:hello world"
        );

        // With both filename and line numbers
        assert_eq!(
            format_match(&match_result, Some("test.txt"), true, true),
            "test.txt:42:hello world"
        );
    }
}
