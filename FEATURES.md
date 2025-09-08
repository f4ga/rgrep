# rgrep Extended Features

This document showcases the extended functionality implemented in rgrep (hitos 3-6).

## New Features Implemented

### 1. Invert Match (-v, --invert-match)
Show lines that DO NOT match the pattern:

```bash
echo -e "apple\nbanana\ncherry" | rgrep -v banana
# Output:
# apple
# cherry
```

### 2. Count Mode (-c, --count)
Count matching lines instead of displaying them:

```bash
echo -e "foo\nbar\nfoo\nbaz" | rgrep -c foo
# Output: 2
```

### 3. Regular Expression Support (-E, --extended-regexp)
Use regex patterns instead of literal strings:

```bash
echo -e "test1\ntest2\nother" | rgrep -E 'test[0-9]'
# Output:
# test1
# test2
```

Regex patterns support standard regex syntax and can be combined with case-insensitive matching:

```bash
echo -e "Test1\ntest2\nOTHER" | rgrep -Ei 'test[0-9]'
# Output:
# Test1
# test2
```

### 4. Recursive Search (-r, --recursive)
Search through directories recursively:

```bash
rgrep -r "TODO" src/
```

### 5. File/Directory Exclusion
Exclude files and directories from recursive search:

```bash
rgrep -r --exclude "*.log" --exclude-dir "target" "pattern" .
```

The .git directory is excluded by default.

### 6. Color Output (--color)
Control colored output:

- `--color=auto` (default): Use colors only when output is to a terminal
- `--color=always`: Always use colors
- `--color=never`: Never use colors

```bash
rgrep --color=always "pattern" file.txt
```

### 7. Filename-Only Output (-l, -L)
Show only filenames:

- `-l, --files-with-matches`: Show only names of files containing matches
- `-L, --files-without-match`: Show only names of files without matches

```bash
rgrep -l "error" *.log
```

### 8. Context Lines (-A, -B, -C)
Show surrounding context:

- `-A NUM`: Show NUM lines after each match
- `-B NUM`: Show NUM lines before each match  
- `-C NUM`: Show NUM lines before and after each match

```bash
echo -e "line1\nmatch\nline3\nline4" | rgrep -C 1 match
# Output:
# line1
# match
# line3
```

## Usage Examples

### Complex Search with Multiple Options
```bash
# Search for regex pattern, case-insensitive, with context, recursive
rgrep -Ei -C 2 -r --exclude "*.tmp" "error.*failed" /var/log/
```

### Counting Errors in Log Files
```bash
rgrep -c -i "error" /var/log/*.log
```

### Finding Files Without a Pattern
```bash
rgrep -L "copyright" *.rs
```

### Colored Output with Line Numbers
```bash
rgrep -n --color=always "fn main" src/main.rs
```

## Technical Implementation

The implementation includes:

1. **Extended CLI parsing** with clap derive macros
2. **Modular matcher system** supporting literal, case-insensitive, and regex patterns
3. **Invert wrapper** that can wrap any matcher to invert results
4. **File system walker** with glob-based exclusion patterns  
5. **Color configuration** with TTY detection
6. **Context buffer management** for showing surrounding lines
7. **Multiple output modes** (normal, count, filename-only, context)

All features are thoroughly tested with unit and integration tests covering edge cases and feature combinations.