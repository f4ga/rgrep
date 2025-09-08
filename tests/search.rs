use rgrep::app;
use rgrep::cli::{ColorMode, Config};
use rgrep::search::{
    create_matcher, format_match, format_match_with_color, search_lines, search_lines_with_context,
    ColorConfig, ContextType, MatchResult,
};

// Helper function to create a simple config for testing
fn create_test_config(pattern: &str, ignore_case: bool, line_number: bool) -> Config {
    Config::new(
        pattern.into(),
        vec![],
        ignore_case,
        line_number,
        false,  // invert_match
        false,  // count
        false,  // regex
        false,  // recursive
        vec![], // exclude
        vec![], // exclude_dir
        ColorMode::Never,
        false, // files_with_matches
        false, // files_without_matches
        None,  // after_context
        None,  // before_context
        None,  // context
    )
}

#[test]
fn search_literal_match() {
    let config = create_test_config("test", false, false);
    let matcher = create_matcher(&config).unwrap();

    let input = "line 1\nthis is a test\nline 3";
    let lines = input.lines().map(|s| Ok(s.to_string()));

    let results: Vec<_> = search_lines(lines, matcher.as_ref()).collect();

    let matched: Vec<_> = results.into_iter().filter(|r| r.matched).collect();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].line, "this is a test");
    assert_eq!(matched[0].line_number, 2);
}

#[test]
fn search_case_insensitive_match() {
    let config = create_test_config("TEST", true, false);
    let matcher = create_matcher(&config).unwrap();

    let input = "line 1\nthis is a test\nline 3";
    let lines = input.lines().map(|s| Ok(s.to_string()));

    let results: Vec<_> = search_lines(lines, matcher.as_ref()).collect();

    let matched: Vec<_> = results.into_iter().filter(|r| r.matched).collect();
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].line, "this is a test");
}

#[test]
fn format_match_basic() {
    let match_result = MatchResult {
        line: "hello world".to_string(),
        line_number: 5,
        matched: true,
    };

    assert_eq!(
        format_match(&match_result, None, false, false),
        "hello world"
    );
}

#[test]
fn format_match_with_line_numbers() {
    let match_result = MatchResult {
        line: "hello world".to_string(),
        line_number: 5,
        matched: true,
    };

    assert_eq!(
        format_match(&match_result, None, false, true),
        "5:hello world"
    );
}

#[test]
fn format_match_with_filename() {
    let match_result = MatchResult {
        line: "hello world".to_string(),
        line_number: 5,
        matched: true,
    };

    assert_eq!(
        format_match(&match_result, Some("test.txt"), true, false),
        "test.txt:hello world"
    );
}

#[test]
fn format_match_with_filename_and_line_numbers() {
    let match_result = MatchResult {
        line: "hello world".to_string(),
        line_number: 5,
        matched: true,
    };

    assert_eq!(
        format_match(&match_result, Some("test.txt"), true, true),
        "test.txt:5:hello world"
    );
}

// Integration tests using the app module
mod integration {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn app_run_with_temp_file() {
        // Create a temporary file with test content
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line 1").unwrap();
        writeln!(temp_file, "this contains foo").unwrap();
        writeln!(temp_file, "line 3").unwrap();
        temp_file.flush().unwrap();

        let config = Config::new(
            "foo".to_string(),
            vec![temp_file.path().to_string_lossy().to_string()],
            false,  // ignore_case
            false,  // line_number
            false,  // invert_match
            false,  // count
            false,  // regex
            false,  // recursive
            vec![], // exclude
            vec![], // exclude_dir
            ColorMode::Never,
            false, // files_with_matches
            false, // files_without_matches
            None,  // after_context
            None,  // before_context
            None,  // context
        );

        // This is a simplified test - in practice we'd need to capture stdout
        // For now we just verify the function doesn't panic
        let result = super::app::execute_search(&config);
        assert!(result.is_ok());
    }
}

// Tests for new features
#[test]
fn test_regex_matcher() {
    let config = Config::new(
        "t.*st".into(),
        vec![],
        false,
        false,
        false,  // invert_match
        false,  // count
        true,   // regex
        false,  // recursive
        vec![], // exclude
        vec![], // exclude_dir
        ColorMode::Never,
        false, // files_with_matches
        false, // files_without_matches
        None,  // after_context
        None,  // before_context
        None,  // context
    );
    let matcher = create_matcher(&config).unwrap();

    let input = "line 1\nthis is a test\nno match";
    let lines = input.lines().map(|s| Ok(s.to_string()));

    let results: Vec<_> = search_lines(lines, matcher.as_ref()).collect();
    let matched: Vec<_> = results.into_iter().filter(|r| r.matched).collect();

    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].line, "this is a test");
}

#[test]
fn test_invert_matcher() {
    let config = Config::new(
        "test".into(),
        vec![],
        false,
        false,
        true,   // invert_match
        false,  // count
        false,  // regex
        false,  // recursive
        vec![], // exclude
        vec![], // exclude_dir
        ColorMode::Never,
        false, // files_with_matches
        false, // files_without_matches
        None,  // after_context
        None,  // before_context
        None,  // context
    );
    let matcher = create_matcher(&config).unwrap();

    let input = "line 1\nthis is a test\nline 3";
    let lines = input.lines().map(|s| Ok(s.to_string()));

    let results: Vec<_> = search_lines(lines, matcher.as_ref()).collect();
    let matched: Vec<_> = results.into_iter().filter(|r| r.matched).collect();

    assert_eq!(matched.len(), 2);
    assert_eq!(matched[0].line, "line 1");
    assert_eq!(matched[1].line, "line 3");
}

#[test]
fn test_context_search() {
    let config = create_test_config("match", false, false);
    let matcher = create_matcher(&config).unwrap();

    let input = "line 1\nline 2\nmatch line\nline 4\nline 5";
    let lines = input.lines().map(|s| Ok(s.to_string()));

    let context_lines = search_lines_with_context(lines, matcher.as_ref(), 1, 1);

    assert_eq!(context_lines.len(), 3);
    assert_eq!(context_lines[0].context_type, ContextType::Before);
    assert_eq!(context_lines[0].line, "line 2");
    assert_eq!(context_lines[1].context_type, ContextType::Match);
    assert_eq!(context_lines[1].line, "match line");
    assert_eq!(context_lines[2].context_type, ContextType::After);
    assert_eq!(context_lines[2].line, "line 4");
}

#[test]
fn test_color_config() {
    let color_config = ColorConfig::new(&ColorMode::Never);
    assert!(!color_config.enabled);

    let color_config = ColorConfig::new(&ColorMode::Always);
    assert!(color_config.enabled);

    // Auto mode depends on whether stdout is a terminal, so we don't test it specifically
}

#[test]
fn test_colorized_formatting() {
    let color_config = ColorConfig { enabled: true };
    let match_result = MatchResult {
        line: "hello world".to_string(),
        line_number: 5,
        matched: true,
    };

    let output = format_match_with_color(
        &match_result,
        Some("test.txt"),
        true,
        true,
        &color_config,
        Some("world"),
    );

    // The output should contain ANSI color codes
    assert!(output.contains("\x1b["));
    assert!(output.contains("test.txt"));
    assert!(output.contains("5"));
    // The content should contain "hello" and "world", but "world" might be colorized
    assert!(output.contains("hello"));
    assert!(output.contains("world"));
}

#[test]
fn test_config_validation() {
    // Valid config should pass
    let config = create_test_config("test", false, false);
    assert!(config.validate().is_ok());

    // Empty pattern should fail
    let empty_config = create_test_config("", false, false);
    assert!(empty_config.validate().is_err());

    // Conflicting flags should fail
    let mut conflicting = create_test_config("test", false, false);
    conflicting.files_with_matches = true;
    conflicting.files_without_matches = true;
    assert!(conflicting.validate().is_err());
}

#[test]
fn test_context_methods() {
    let mut config = create_test_config("test", false, false);
    config.context = Some(2);

    assert_eq!(config.effective_before_context(), Some(2));
    assert_eq!(config.effective_after_context(), Some(2));
    assert!(config.has_context());

    config.context = None;
    config.before_context = Some(1);
    config.after_context = Some(3);

    assert_eq!(config.effective_before_context(), Some(1));
    assert_eq!(config.effective_after_context(), Some(3));
    assert!(config.has_context());
}

// Integration test for the new CLI features
mod extended_integration {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_invert_match_integration() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line 1").unwrap();
        writeln!(temp_file, "this contains foo").unwrap();
        writeln!(temp_file, "line 3").unwrap();
        temp_file.flush().unwrap();

        let config = Config::new(
            "foo".to_string(),
            vec![temp_file.path().to_string_lossy().to_string()],
            false,  // ignore_case
            false,  // line_number
            true,   // invert_match (this is the key difference)
            false,  // count
            false,  // regex
            false,  // recursive
            vec![], // exclude
            vec![], // exclude_dir
            ColorMode::Never,
            false, // files_with_matches
            false, // files_without_matches
            None,  // after_context
            None,  // before_context
            None,  // context
        );

        let result = app::execute_search(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_count_mode_integration() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "foo line").unwrap();
        writeln!(temp_file, "another foo").unwrap();
        writeln!(temp_file, "no match").unwrap();
        temp_file.flush().unwrap();

        let config = Config::new(
            "foo".to_string(),
            vec![temp_file.path().to_string_lossy().to_string()],
            false,  // ignore_case
            false,  // line_number
            false,  // invert_match
            true,   // count
            false,  // regex
            false,  // recursive
            vec![], // exclude
            vec![], // exclude_dir
            ColorMode::Never,
            false, // files_with_matches
            false, // files_without_matches
            None,  // after_context
            None,  // before_context
            None,  // context
        );

        let result = app::execute_search(&config);
        assert!(result.is_ok());
    }
}
