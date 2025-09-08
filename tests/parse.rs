use rgrep::cli::{parse_args, CliAction, ColorMode};

#[test]
fn parse_minimal_pattern() {
    let r = parse_args(["foo"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => assert_eq!(cfg.pattern, "foo"),
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_with_flags() {
    let r = parse_args(
        ["-i", "-n", "pattern", "file.txt"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.ignore_case);
            assert!(cfg.line_number);
            assert_eq!(cfg.files, vec!["file.txt"]);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_help() {
    let r = parse_args(["--help"].into_iter().map(String::from)).unwrap();
    matches!(r, CliAction::ShowHelp);
}

#[test]
fn parse_version() {
    let r = parse_args(["--version"].into_iter().map(String::from)).unwrap();
    matches!(r, CliAction::ShowVersion);
}

#[test]
fn parse_stdin_explicit() {
    let r = parse_args(["pattern", "-"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.use_stdin());
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_multiple_files() {
    let r = parse_args(
        ["pattern", "file1.txt", "file2.txt"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(!cfg.use_stdin());
            assert_eq!(cfg.actual_files(), vec!["file1.txt", "file2.txt"]);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_invalid_mixing_stdin_and_files() {
    let r = parse_args(["pattern", "-", "file.txt"].into_iter().map(String::from));
    assert!(r.is_err());
}

#[test]
fn parse_invert_match() {
    let r = parse_args(["-v", "pattern"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.invert_match);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_count() {
    let r = parse_args(["-c", "pattern"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.count);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_regex() {
    let r = parse_args(["-E", "pattern.*"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern.*");
            assert!(cfg.regex);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_recursive() {
    let r = parse_args(["-r", "pattern", "directory"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.recursive);
            assert_eq!(cfg.files, vec!["directory"]);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_exclude_files() {
    let r = parse_args(
        ["--exclude", "*.log", "pattern"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert_eq!(cfg.exclude, vec!["*.log"]);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_exclude_dirs() {
    let r = parse_args(
        ["--exclude-dir", "build", "pattern"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert_eq!(cfg.exclude_dir, vec!["build"]);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_color_modes() {
    let r = parse_args(
        ["--color", "always", "pattern"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(matches!(cfg.color, ColorMode::Always));
        }
        _ => panic!("expected Run"),
    }

    let r = parse_args(
        ["--color", "never", "pattern"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert!(matches!(cfg.color, ColorMode::Never));
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_files_with_matches() {
    let r = parse_args(["-l", "pattern"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert!(cfg.files_with_matches);
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_context_lines() {
    let r = parse_args(["-C", "3", "pattern"].into_iter().map(String::from)).unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.pattern, "pattern");
            assert_eq!(cfg.context, Some(3));
        }
        _ => panic!("expected Run"),
    }

    let r = parse_args(
        ["-A", "2", "-B", "1", "pattern"]
            .into_iter()
            .map(String::from),
    )
    .unwrap();
    match r {
        CliAction::Run(cfg) => {
            assert_eq!(cfg.after_context, Some(2));
            assert_eq!(cfg.before_context, Some(1));
        }
        _ => panic!("expected Run"),
    }
}

#[test]
fn parse_conflicting_flags() {
    // Test -l and -L together should fail
    let r = parse_args(["-l", "-L", "pattern"].into_iter().map(String::from));
    assert!(r.is_err());

    // Test -c with -l should fail
    let r = parse_args(["-c", "-l", "pattern"].into_iter().map(String::from));
    assert!(r.is_err());
}

#[test]
fn parse_invalid_regex() {
    let r = parse_args(["-E", "["].into_iter().map(String::from));
    assert!(r.is_err());
}
