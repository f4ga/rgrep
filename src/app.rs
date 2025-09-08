//! Main application logic

use crate::cli::{self, Config};
use crate::errors::{ExitCode, RgrepError};
use crate::io::create_input_source;
use crate::search::{
    create_matcher, format_context_line, format_match_with_color, search_lines,
    search_lines_with_context, ColorConfig, SearchStats,
};
use crate::walker::FileWalker;

/// Main entry point for the application
pub fn run() -> ExitCode {
    match run_impl() {
        Ok(exit_code) => exit_code,
        Err(error) => {
            eprintln!("{error}");

            if error.should_show_help() {
                eprintln!("\n{}", cli::usage());
            }

            error.exit_code()
        }
    }
}

/// Internal implementation that can return errors
fn run_impl() -> Result<ExitCode, RgrepError> {
    let args = std::env::args().skip(1);
    let action = cli::parse_args(args)?;

    let config = match cli::handle_action(action) {
        Ok(config) => config,
        Err(exit_code) => return Ok(exit_code),
    };

    execute_search(&config)
}

/// Execute the search operation
pub fn execute_search(config: &Config) -> Result<ExitCode, RgrepError> {
    let matcher = create_matcher(config)
        .map_err(|e| RgrepError::invalid_args(&format!("Regex error: {}", e), false))?;
    let color_config = ColorConfig::new(&config.color);
    let mut global_stats = SearchStats::default();

    let files = config.actual_files();
    let multiple_files = files.len() > 1;

    if config.use_stdin() {
        // Search stdin
        let stats = process_input_source(None, &*matcher, config, &color_config, false)?;
        global_stats.merge(&stats);
    } else if config.recursive {
        // Use file walker for recursive search
        let walker = FileWalker::new(&files, config);
        let file_paths: Vec<_> = walker.collect();
        let multiple_files = file_paths.len() > 1;

        for file_path in file_paths {
            let file_path_str = file_path.to_string_lossy();
            match process_input_source(
                Some(&file_path_str),
                &*matcher,
                config,
                &color_config,
                multiple_files,
            ) {
                Ok(stats) => {
                    global_stats.merge(&stats);
                }
                Err(error) => {
                    // Print error but continue with other files
                    eprintln!("{error}");
                }
            }
        }
    } else {
        // Search specified files
        for file_path in &files {
            match process_input_source(
                Some(file_path),
                &*matcher,
                config,
                &color_config,
                multiple_files,
            ) {
                Ok(stats) => {
                    global_stats.merge(&stats);
                }
                Err(error) => {
                    // Print error but continue with other files
                    eprintln!("{error}");
                }
            }
        }
    }

    if global_stats.has_matches {
        Ok(ExitCode::Success)
    } else {
        Ok(ExitCode::NoMatches)
    }
}

/// Process a single input source (file or stdin)
fn process_input_source(
    file_path: Option<&str>,
    matcher: &dyn crate::search::Matcher,
    config: &Config,
    color_config: &ColorConfig,
    show_filename: bool,
) -> Result<SearchStats, RgrepError> {
    let input_source = create_input_source(file_path)?;
    let source_name = input_source.name.as_deref();

    // Handle different output modes
    if config.files_with_matches || config.files_without_matches {
        return process_filename_only_mode(
            input_source.lines,
            matcher,
            source_name,
            config.files_with_matches,
        );
    }

    if config.count {
        return process_count_mode(input_source.lines, matcher, source_name, show_filename);
    }

    if config.has_context() {
        process_with_context_mode(
            input_source.lines,
            matcher,
            source_name,
            show_filename,
            config,
            color_config,
        )
    } else {
        process_normal_mode(
            input_source.lines,
            matcher,
            source_name,
            show_filename,
            config,
            color_config,
        )
    }
}

/// Process files in filename-only mode (-l/-L flags)
fn process_filename_only_mode<I>(
    lines: I,
    matcher: &dyn crate::search::Matcher,
    source_name: Option<&str>,
    show_matches: bool,
) -> Result<SearchStats, RgrepError>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    let mut matches = search_lines(lines, matcher);
    let has_any_match = matches.any(|m| m.matched);

    let mut stats = SearchStats::default();

    if (show_matches && has_any_match) || (!show_matches && !has_any_match) {
        if let Some(name) = source_name {
            println!("{}", name);
        }
        stats.has_matches = true;
    }

    Ok(stats)
}

/// Process files in count mode (-c flag)
fn process_count_mode<I>(
    lines: I,
    matcher: &dyn crate::search::Matcher,
    source_name: Option<&str>,
    show_filename: bool,
) -> Result<SearchStats, RgrepError>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    let matches = search_lines(lines, matcher);
    let count = matches.filter(|m| m.matched).count();

    let mut output = String::new();
    if show_filename {
        if let Some(name) = source_name {
            output.push_str(name);
            output.push(':');
        }
    }
    output.push_str(&count.to_string());

    println!("{}", output);

    let mut stats = SearchStats::default();
    stats.matching_lines = count;
    stats.has_matches = count > 0;

    Ok(stats)
}

/// Process files with context lines (-A, -B, -C flags)
fn process_with_context_mode<I>(
    lines: I,
    matcher: &dyn crate::search::Matcher,
    source_name: Option<&str>,
    show_filename: bool,
    config: &Config,
    color_config: &ColorConfig,
) -> Result<SearchStats, RgrepError>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    let before_context = config.effective_before_context().unwrap_or(0);
    let after_context = config.effective_after_context().unwrap_or(0);

    let context_lines = search_lines_with_context(lines, matcher, before_context, after_context);

    let mut stats = SearchStats::default();
    let mut last_was_separator = false;

    for context_line in context_lines {
        // Add separator between context groups (when there's a gap)
        if !last_was_separator && context_line.context_type == crate::search::ContextType::Before {
            if stats.matching_lines > 0 {
                println!("{}", color_config.colorize_separator("--"));
            }
            last_was_separator = true;
        } else {
            last_was_separator = false;
        }

        let pattern = if config.regex {
            None
        } else {
            Some(config.pattern.as_str())
        };
        let output = format_context_line(
            &context_line,
            source_name,
            show_filename,
            config.line_number,
            color_config,
            pattern,
        );

        println!("{}", output);

        if context_line.context_type == crate::search::ContextType::Match {
            stats.matching_lines += 1;
            stats.has_matches = true;
        }
    }

    Ok(stats)
}

/// Process files in normal mode (default behavior)
fn process_normal_mode<I>(
    lines: I,
    matcher: &dyn crate::search::Matcher,
    source_name: Option<&str>,
    show_filename: bool,
    config: &Config,
    color_config: &ColorConfig,
) -> Result<SearchStats, RgrepError>
where
    I: Iterator<Item = Result<String, std::io::Error>>,
{
    let matches = search_lines(lines, matcher);
    let mut stats = SearchStats::default();

    for match_result in matches {
        if match_result.matched {
            stats.matching_lines += 1;
            stats.has_matches = true;

            let pattern = if config.regex {
                None
            } else {
                Some(config.pattern.as_str())
            };
            let output = format_match_with_color(
                &match_result,
                source_name,
                show_filename,
                config.line_number,
                color_config,
                pattern,
            );

            println!("{}", output);
        }
    }

    Ok(stats)
}

impl SearchStats {
    /// Merge another SearchStats into this one
    fn merge(&mut self, other: &SearchStats) {
        self.matching_lines += other.matching_lines;
        self.total_lines += other.total_lines;
        self.has_matches = self.has_matches || other.has_matches;
    }
}
