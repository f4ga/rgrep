//! Command-line interface definition and parsing

use clap::{error::ErrorKind as ClapErrorKind, ArgAction, CommandFactory, Parser, ValueEnum};

use crate::errors::{ExitCode, RgrepError};

/// Color output configuration
#[derive(Debug, Clone, ValueEnum)]
pub enum ColorMode {
    /// Never colorize output
    Never,
    /// Always colorize output
    Always,
    /// Colorize output only when writing to a terminal
    Auto,
}

/// Configuration for the search operation
#[derive(Debug, Clone)]
pub struct Config {
    /// The search pattern (literal substring or regex)
    pub pattern: String,
    /// Files to search (empty means stdin)
    pub files: Vec<String>,
    /// Case-insensitive matching
    pub ignore_case: bool,
    /// Show line numbers in output
    pub line_number: bool,
    /// Invert match (show non-matching lines)
    pub invert_match: bool,
    /// Count matches instead of showing lines
    pub count: bool,
    /// Use regex instead of literal matching
    pub regex: bool,
    /// Recursive search in directories
    pub recursive: bool,
    /// Exclude file patterns
    pub exclude: Vec<String>,
    /// Exclude directory patterns
    pub exclude_dir: Vec<String>,
    /// Color output mode
    pub color: ColorMode,
    /// Show only filenames with matches
    pub files_with_matches: bool,
    /// Show only filenames without matches
    pub files_without_matches: bool,
    /// Lines of context after matches
    pub after_context: Option<usize>,
    /// Lines of context before matches
    pub before_context: Option<usize>,
    /// Lines of context around matches (shorthand for both after and before)
    pub context: Option<usize>,
}

/// Actions that the CLI can perform
#[derive(Debug)]
pub enum CliAction {
    /// Show help and exit
    ShowHelp,
    /// Show version and exit
    ShowVersion,
    /// Run the search with given configuration
    Run(Config),
}

/// CLI argument definition using Clap derive
#[derive(Debug, Parser)]
#[command(
    name = "rgrep",
    version = "0.1.0",
    about = "A powerful grep-like tool written in Rust",
    long_about = "rgrep searches for patterns in files or standard input.\n\
                  It supports literal and regex matching, recursive search, and many other features."
)]
struct Cli {
    /// Case-insensitive matching
    #[arg(short = 'i', long = "ignore-case", help = "Ignore case when matching")]
    ignore_case: bool,

    /// Show line numbers
    #[arg(short = 'n', long = "line-number", help = "Show line numbers")]
    line_number: bool,

    /// Invert match (show non-matching lines)
    #[arg(short = 'v', long = "invert-match", help = "Show non-matching lines")]
    invert_match: bool,

    /// Count matches instead of showing lines
    #[arg(short = 'c', long = "count", help = "Count matching lines")]
    count: bool,

    /// Use extended regex instead of literal matching
    #[arg(
        short = 'E',
        long = "extended-regexp",
        help = "Use extended regular expressions"
    )]
    regex: bool,

    /// Recursive search in directories
    #[arg(
        short = 'r',
        long = "recursive",
        help = "Recursively search directories"
    )]
    recursive: bool,

    /// Exclude files matching pattern
    #[arg(long = "exclude", action = ArgAction::Append, help = "Exclude files matching glob pattern")]
    exclude: Vec<String>,

    /// Exclude directories matching pattern
    #[arg(long = "exclude-dir", action = ArgAction::Append, help = "Exclude directories matching pattern")]
    exclude_dir: Vec<String>,

    /// Color output mode
    #[arg(
        long = "color",
        value_enum,
        default_value = "auto",
        help = "When to use colors"
    )]
    color: ColorMode,

    /// Show only filenames with matches
    #[arg(
        short = 'l',
        long = "files-with-matches",
        help = "Print only names of files with matches"
    )]
    files_with_matches: bool,

    /// Show only filenames without matches
    #[arg(
        short = 'L',
        long = "files-without-match",
        help = "Print only names of files without matches"
    )]
    files_without_matches: bool,

    /// Lines of context after matches
    #[arg(
        short = 'A',
        long = "after-context",
        value_name = "NUM",
        help = "Print NUM lines after each match"
    )]
    after_context: Option<usize>,

    /// Lines of context before matches
    #[arg(
        short = 'B',
        long = "before-context",
        value_name = "NUM",
        help = "Print NUM lines before each match"
    )]
    before_context: Option<usize>,

    /// Lines of context around matches
    #[arg(
        short = 'C',
        long = "context",
        value_name = "NUM",
        help = "Print NUM lines before and after each match"
    )]
    context: Option<usize>,

    /// The search pattern (literal substring or regex)
    #[arg(help = "Pattern to search for", required = true)]
    pattern: String,

    /// Files to search (use '-' for stdin)
    #[arg(help = "Files to search (default: stdin)")]
    files: Vec<String>,
}

impl Config {
    /// Create a new configuration with all options
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        pattern: String,
        files: Vec<String>,
        ignore_case: bool,
        line_number: bool,
        invert_match: bool,
        count: bool,
        regex: bool,
        recursive: bool,
        exclude: Vec<String>,
        exclude_dir: Vec<String>,
        color: ColorMode,
        files_with_matches: bool,
        files_without_matches: bool,
        after_context: Option<usize>,
        before_context: Option<usize>,
        context: Option<usize>,
    ) -> Self {
        Self {
            pattern,
            files,
            ignore_case,
            line_number,
            invert_match,
            count,
            regex,
            recursive,
            exclude,
            exclude_dir,
            color,
            files_with_matches,
            files_without_matches,
            after_context,
            before_context,
            context,
        }
    }

    /// Validate the configuration and resolve conflicting options
    pub fn validate(&self) -> Result<(), RgrepError> {
        if self.pattern.is_empty() {
            return Err(RgrepError::invalid_args("Pattern cannot be empty", false));
        }

        // Check for conflicting file specifications
        if self.files.len() > 1 && self.files.contains(&"-".to_string()) {
            return Err(RgrepError::invalid_args(
                "Cannot mix stdin (-) with other files",
                false,
            ));
        }

        // Check for conflicting flags
        if self.files_with_matches && self.files_without_matches {
            return Err(RgrepError::invalid_args(
                "Cannot use both -l and -L flags",
                false,
            ));
        }

        // Count mode conflicts with line display options
        if self.count && (self.files_with_matches || self.files_without_matches) {
            return Err(RgrepError::invalid_args(
                "Cannot use -c with -l or -L flags",
                false,
            ));
        }

        // Validate regex pattern if using regex mode
        if self.regex {
            if let Err(e) = regex::Regex::new(&self.pattern) {
                return Err(RgrepError::invalid_args(
                    &format!("Invalid regex pattern: {}", e),
                    false,
                ));
            }
        }

        Ok(())
    }

    /// Get the effective before context (resolves -C shorthand)
    pub fn effective_before_context(&self) -> Option<usize> {
        self.context.or(self.before_context)
    }

    /// Get the effective after context (resolves -C shorthand)
    pub fn effective_after_context(&self) -> Option<usize> {
        self.context.or(self.after_context)
    }

    /// Check if any context is requested
    pub fn has_context(&self) -> bool {
        self.context.is_some() || self.before_context.is_some() || self.after_context.is_some()
    }

    /// Check if we should read from stdin
    pub fn use_stdin(&self) -> bool {
        self.files.is_empty() || (self.files.len() == 1 && self.files[0] == "-")
    }

    /// Get the actual files to process (filters out stdin indicators)
    pub fn actual_files(&self) -> Vec<String> {
        if self.use_stdin() {
            Vec::new()
        } else {
            self.files.clone()
        }
    }
}

/// Parse command-line arguments into a CLI action
pub fn parse_args<I>(args: I) -> Result<CliAction, RgrepError>
where
    I: IntoIterator<Item = String>,
{
    // Clap expects argv[0] as the binary name
    let argv: Vec<String> = std::iter::once("rgrep".to_string()).chain(args).collect();

    let cmd = build_command();

    match cmd.try_get_matches_from(argv) {
        Ok(matches) => {
            let ignore_case = matches.get_flag("ignore_case");
            let line_number = matches.get_flag("line_number");
            let invert_match = matches.get_flag("invert_match");
            let count = matches.get_flag("count");
            let regex = matches.get_flag("regex");
            let recursive = matches.get_flag("recursive");
            let files_with_matches = matches.get_flag("files_with_matches");
            let files_without_matches = matches.get_flag("files_without_matches");

            let exclude: Vec<String> = matches
                .get_many::<String>("exclude")
                .map(|vals| vals.map(|s| s.to_string()).collect())
                .unwrap_or_default();

            let exclude_dir: Vec<String> = matches
                .get_many::<String>("exclude_dir")
                .map(|vals| vals.map(|s| s.to_string()).collect())
                .unwrap_or_default();

            let color = matches
                .get_one::<ColorMode>("color")
                .cloned()
                .unwrap_or(ColorMode::Auto);

            let after_context = matches.get_one::<usize>("after_context").copied();
            let before_context = matches.get_one::<usize>("before_context").copied();
            let context = matches.get_one::<usize>("context").copied();

            let pattern = matches
                .get_one::<String>("pattern")
                .expect("pattern is required")
                .to_string();

            let files: Vec<String> = matches
                .get_many::<String>("files")
                .map(|vals| vals.map(|s| s.to_string()).collect())
                .unwrap_or_default();

            let config = Config::new(
                pattern,
                files,
                ignore_case,
                line_number,
                invert_match,
                count,
                regex,
                recursive,
                exclude,
                exclude_dir,
                color,
                files_with_matches,
                files_without_matches,
                after_context,
                before_context,
                context,
            );
            config.validate()?;

            Ok(CliAction::Run(config))
        }
        Err(e) => match e.kind() {
            ClapErrorKind::DisplayHelp => Ok(CliAction::ShowHelp),
            ClapErrorKind::DisplayVersion => Ok(CliAction::ShowVersion),
            _ => Err(RgrepError::invalid_args(e.to_string(), true)),
        },
    }
}

/// Build the Clap command with additional configuration
fn build_command() -> clap::Command {
    let mut cmd = Cli::command();
    cmd = cmd.after_help(
        "Examples:\n  \
         rgrep foo file.txt                    Search for 'foo' in file.txt\n  \
         rgrep -i error *.log                  Case-insensitive search in log files\n  \
         rgrep -n pattern file1 file2          Show line numbers for matches\n  \
         rgrep -v pattern file.txt             Show lines NOT matching pattern\n  \
         rgrep -c 'error' *.log                Count matching lines\n  \
         rgrep -E 'fo+' file.txt               Use regex patterns\n  \
         rgrep -r pattern directory/           Recursively search directory\n  \
         rgrep -l pattern *.txt                Show only filenames with matches\n  \
         rgrep -C 3 pattern file.txt           Show 3 lines of context\n  \
         rgrep --color=always pattern file     Force colored output\n  \
         echo 'test' | rgrep test              Search in stdin\n  \
         rgrep pattern -                       Explicitly search stdin",
    );
    cmd
}

/// Generate usage text
pub fn usage() -> String {
    let mut cmd = build_command();
    let mut buf = Vec::new();
    cmd.write_long_help(&mut buf).ok();
    String::from_utf8_lossy(&buf).to_string()
}

/// Generate version text
pub fn version() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// Handle CLI action results
pub fn handle_action(action: CliAction) -> Result<Config, ExitCode> {
    match action {
        CliAction::ShowHelp => {
            println!("{}", usage());
            Err(ExitCode::Success)
        }
        CliAction::ShowVersion => {
            println!("{}", version());
            Err(ExitCode::Success)
        }
        CliAction::Run(config) => Ok(config),
    }
}
