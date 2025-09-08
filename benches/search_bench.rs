//! Synthetic benchmark suite for rgrep search engine performance
//!
//! This benchmark suite measures the CPU performance of rgrep's core search algorithms
//! using synthetic in-memory data (no I/O). Tests literal, case-insensitive, and regex
//! matching across different data sizes and match frequencies.
//!
//! Patterns tested:
//! - Literal: "target_word" (exact substring match)
//! - Case-insensitive: "TARGET_WORD" matching "target_word" 
//! - Regex: "target_[a-z]+" matching "target_word", "target_pattern", etc.
//!
//! Usage:
//!   cargo bench
//!   CRITERION_MEASUREMENT_TIME=10 cargo bench  # Faster runs
//!   CRITERION_SAMPLES=50 cargo bench           # Fewer samples

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use rgrep::cli::{ColorMode, Config};
use rgrep::search::{create_matcher, search_lines, search_lines_with_context};
use std::env;

/// Deterministic word list for synthetic data generation
const WORDS: &[&str] = &[
    "the", "quick", "brown", "fox", "jumps", "over", "lazy", "dog",
    "hello", "world", "rust", "programming", "language", "fast", "safe",
    "memory", "system", "performance", "benchmark", "search", "pattern",
    "match", "file", "line", "text", "data", "algorithm", "efficient",
    "target", "word", "example", "test", "sample", "content", "string",
];

/// Configuration for synthetic dataset generation
#[derive(Clone, Debug)]
struct DatasetConfig {
    /// Total number of lines to generate
    lines: usize,
    /// Target matches per dataset (controls frequency)
    target_matches: usize,
    /// Average words per line
    words_per_line: usize,
    /// Random seed for reproducibility
    seed: u64,
}

impl DatasetConfig {
    fn new(lines: usize, target_matches: usize) -> Self {
        Self {
            lines,
            target_matches,
            words_per_line: 8,
            seed: 42, // Fixed seed for reproducibility
        }
    }
    
    /// Calculate match frequency as percentage (for reporting/debugging)
    #[allow(dead_code)]
    fn match_frequency(&self) -> f64 {
        (self.target_matches as f64 / self.lines as f64) * 100.0
    }
}

/// Simple deterministic pseudo-random number generator
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    
    fn next(&mut self) -> u64 {
        // Linear congruential generator (simple but deterministic)
        self.state = self.state.wrapping_mul(1103515245).wrapping_add(12345);
        self.state
    }
    
    fn range(&mut self, max: usize) -> usize {
        (self.next() % max as u64) as usize
    }
    
    fn bool(&mut self, probability: f64) -> bool {
        (self.next() as f64 / u64::MAX as f64) < probability
    }
}

/// Generate synthetic text dataset for benchmarking
fn generate_synthetic_dataset(config: DatasetConfig) -> Vec<String> {
    let mut rng = SimpleRng::new(config.seed);
    let mut data = Vec::with_capacity(config.lines);
    
    // Calculate probability of inserting a target pattern per line
    let target_probability = config.target_matches as f64 / config.lines as f64;
    
    for _line_idx in 0..config.lines {
        let mut line = String::new();
        let word_count = config.words_per_line + (rng.range(5) as i32 - 2) as usize; // ±2 variation
        
        for word_idx in 0..word_count {
            if word_idx > 0 {
                line.push(' ');
            }
            
            // Insert target patterns based on probability
            if rng.bool(target_probability) {
                // Insert literal pattern (will match literal and case-insensitive searches)
                line.push_str("target_word");
            } else if rng.bool(target_probability * 0.5) {
                // Insert regex-matchable pattern (only matches regex)
                line.push_str("target_pattern");
            } else {
                // Regular word from vocabulary
                let word_idx = rng.range(WORDS.len());
                line.push_str(WORDS[word_idx]);
            }
        }
        
        data.push(line);
    }
    
    data
}

/// Create test configuration for different search modes
fn create_search_config(
    pattern: &str,
    ignore_case: bool,
    regex: bool,
    invert_match: bool,
) -> Config {
    Config::new(
        pattern.to_string(),
        vec![],          // files (unused for synthetic benchmarks)
        ignore_case,
        false,           // line_number
        invert_match,
        false,           // count
        regex,
        false,           // recursive
        vec![],          // exclude
        vec![],          // exclude_dir
        ColorMode::Never,
        false,           // files_with_matches
        false,           // files_without_matches
        None,            // after_context
        None,            // before_context
        None,            // context
    )
}

/// Get benchmark parameters from environment or use defaults
fn get_benchmark_params() -> (Vec<usize>, Vec<usize>) {
    let default_sizes = vec![1_000, 10_000, 50_000];
    let default_frequencies = vec![1, 10, 100]; // matches per dataset
    
    // Allow customization via environment (keeping it simple)
    let sizes = if let Ok(env_sizes) = env::var("BENCH_SIZES") {
        env_sizes.split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect()
    } else {
        default_sizes
    };
    
    let frequencies = if let Ok(env_freq) = env::var("BENCH_FREQUENCIES") {
        env_freq.split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect()
    } else {
        default_frequencies
    };
    
    (sizes, frequencies)
}

/// Main synthetic search benchmarks
fn bench_synthetic_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("synthetic_search");
    let (sizes, frequencies) = get_benchmark_params();
    
    println!("Running synthetic benchmarks with sizes: {:?}, frequencies: {:?}", sizes, frequencies);
    
    for &lines in &sizes {
        for &target_matches in &frequencies {
            let config = DatasetConfig::new(lines, target_matches);
            let dataset = generate_synthetic_dataset(config.clone());
            let data_size = dataset.iter().map(|s| s.len()).sum::<usize>();
            
            group.throughput(Throughput::Bytes(data_size as u64));
            
            let bench_id = format!("{}lines_{}matches", lines, target_matches);
            
            // 1. Literal search benchmark
            // Pattern: "target_word" (exact substring)
            let literal_config = create_search_config("target_word", false, false, false);
            let literal_matcher = create_matcher(&literal_config)
                .expect("Failed to create literal matcher");
            
            group.bench_with_input(
                BenchmarkId::new("literal", &bench_id),
                &dataset,
                |b, data| {
                    b.iter(|| {
                        let lines = data.iter().map(|s| Ok(s.clone()));
                        let results: Vec<_> = black_box(search_lines(lines, literal_matcher.as_ref()).collect());
                        results.iter().filter(|r| r.matched).count()
                    })
                },
            );
            
            // 2. Case-insensitive search benchmark  
            // Pattern: "TARGET_WORD" (should match "target_word" case-insensitively)
            let ci_config = create_search_config("TARGET_WORD", true, false, false);
            let ci_matcher = create_matcher(&ci_config)
                .expect("Failed to create case-insensitive matcher");
            
            group.bench_with_input(
                BenchmarkId::new("case_insensitive", &bench_id),
                &dataset,
                |b, data| {
                    b.iter(|| {
                        let lines = data.iter().map(|s| Ok(s.clone()));
                        let results: Vec<_> = black_box(search_lines(lines, ci_matcher.as_ref()).collect());
                        results.iter().filter(|r| r.matched).count()
                    })
                },
            );
            
            // 3. Regex search benchmark
            // Pattern: "target_[a-z]+" (matches "target_word", "target_pattern", etc.)
            let regex_config = create_search_config("target_[a-z]+", false, true, false);
            let regex_matcher = create_matcher(&regex_config)
                .expect("Failed to create regex matcher");
            
            group.bench_with_input(
                BenchmarkId::new("regex", &bench_id),
                &dataset,
                |b, data| {
                    b.iter(|| {
                        let lines = data.iter().map(|s| Ok(s.clone()));
                        let results: Vec<_> = black_box(search_lines(lines, regex_matcher.as_ref()).collect());
                        results.iter().filter(|r| r.matched).count()
                    })
                },
            );
            
            // 4. Inverted search benchmark
            // Pattern: "target_word" inverted (matches everything except lines with "target_word")
            let invert_config = create_search_config("target_word", false, false, true);
            let invert_matcher = create_matcher(&invert_config)
                .expect("Failed to create inverted matcher");
            
            group.bench_with_input(
                BenchmarkId::new("inverted", &bench_id),
                &dataset,
                |b, data| {
                    b.iter(|| {
                        let lines = data.iter().map(|s| Ok(s.clone()));
                        let results: Vec<_> = black_box(search_lines(lines, invert_matcher.as_ref()).collect());
                        results.iter().filter(|r| r.matched).count()
                    })
                },
            );
        }
    }
    
    group.finish();
}

/// Benchmark context search with synthetic data
fn bench_context_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("context_search");
    
    // Use medium-sized dataset for context benchmarks
    let config = DatasetConfig::new(10_000, 50); // 0.5% match rate
    let dataset = generate_synthetic_dataset(config);
    let data_size = dataset.iter().map(|s| s.len()).sum::<usize>();
    
    group.throughput(Throughput::Bytes(data_size as u64));
    
    let search_config = create_search_config("target_word", false, false, false);
    let matcher = create_matcher(&search_config).expect("Failed to create matcher");
    
    // Test different context window sizes
    for context_size in &[1, 3, 5, 10] {
        group.bench_with_input(
            BenchmarkId::new("context", format!("{}lines", context_size)),
            &dataset,
            |b, data| {
                b.iter(|| {
                    let lines = data.iter().map(|s| Ok(s.clone()));
                    let results = black_box(search_lines_with_context(
                        lines, 
                        matcher.as_ref(), 
                        *context_size, 
                        *context_size
                    ));
                    results.len()
                })
            },
        );
    }
    
    group.finish();
}

/// Benchmark flag combinations with synthetic data
fn bench_flag_combinations(c: &mut Criterion) {
    let mut group = c.benchmark_group("flag_combinations");
    
    // Use medium dataset for flag combination tests
    let config = DatasetConfig::new(5_000, 25); // 0.5% match rate
    let dataset = generate_synthetic_dataset(config);
    let data_size = dataset.iter().map(|s| s.len()).sum::<usize>();
    
    group.throughput(Throughput::Bytes(data_size as u64));
    
    // Test combinations: [ignore_case, regex, invert_match]
    let combinations = vec![
        ("baseline", false, false, false),
        ("case_insensitive", true, false, false),
        ("regex", false, true, false),
        ("inverted", false, false, true),
        ("case_insensitive_regex", true, true, false),
        ("case_insensitive_inverted", true, false, true),
        ("regex_inverted", false, true, true),
        ("all_flags", true, true, true),
    ];
    
    for (name, ignore_case, regex, invert_match) in combinations {
        let pattern = if regex { "target_[a-z]+" } else { "target_word" };
        let config = create_search_config(pattern, ignore_case, regex, invert_match);
        
        if let Ok(matcher) = create_matcher(&config) {
            group.bench_with_input(
                BenchmarkId::new("flags", name),
                &dataset,
                |b, data| {
                    b.iter(|| {
                        let lines = data.iter().map(|s| Ok(s.clone()));
                        let results: Vec<_> = black_box(search_lines(lines, matcher.as_ref()).collect());
                        results.iter().filter(|r| r.matched).count()
                    })
                },
            );
        } else {
            println!("Skipping invalid configuration: {}", name);
        }
    }
    
    group.finish();
}

/// Benchmark dataset generation overhead (for reference)
fn bench_dataset_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("dataset_generation");
    
    let sizes = vec![1_000, 10_000, 50_000];
    
    for &size in &sizes {
        group.bench_with_input(
            BenchmarkId::new("generate", format!("{}lines", size)),
            &size,
            |b, &size| {
                b.iter(|| {
                    let config = DatasetConfig::new(size, size / 100); // 1% match rate
                    black_box(generate_synthetic_dataset(config))
                })
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_synthetic_search,
    bench_context_search,
    bench_flag_combinations,
    bench_dataset_generation,
);

criterion_main!(benches);