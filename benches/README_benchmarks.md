# rgrep Synthetic Benchmarks

This directory contains CPU-focused performance benchmarks for the rgrep search engine using synthetic in-memory datasets.

## Overview

The benchmark suite measures rgrep's core algorithmic performance using entirely synthetic data generated in memory. This approach eliminates I/O variability and focuses purely on the search algorithm efficiency across different patterns, data sizes, and match frequencies.

## Benchmark Categories

### 1. Synthetic Search (`bench_synthetic_search`)
**Core algorithm performance measurement**

- **Data sizes**: 1K, 10K, 50K lines (configurable via `BENCH_SIZES`)
- **Match frequencies**: 1, 10, 100 matches per dataset (configurable via `BENCH_FREQUENCIES`)  
- **Search patterns**:
  - **Literal**: `"target_word"` (exact substring match)
  - **Case-insensitive**: `"TARGET_WORD"` matching `"target_word"`
  - **Regex**: `"target_[a-z]+"` matching `"target_word"`, `"target_pattern"`, etc.
  - **Inverted**: `"target_word"` inverted (matches all non-matching lines)
- **Purpose**: Measure pure CPU algorithm efficiency, eliminate I/O noise

### 2. Context Search (`bench_context_search`)  
**Context line extraction performance (-A, -B, -C flags)**

- **Context sizes**: 1, 3, 5, 10 lines around matches
- **Data**: 10K lines, 0.5% match rate (50 matches)
- **Pattern**: `"target_word"` literal match
- **Purpose**: Evaluate overhead of context buffer management and memory allocation

### 3. Flag Combinations (`bench_flag_combinations`)
**Multi-flag interaction costs**

- **Scenarios**: All combinations of ignore_case, regex, invert_match flags
- **Data**: 5K lines, 0.5% match rate (25 matches)
- **Patterns**: Literal `"target_word"` or regex `"target_[a-z]+"`
- **Purpose**: Measure additive vs multiplicative costs of feature combinations

### 4. Dataset Generation (`bench_dataset_generation`)
**Synthetic data creation overhead (reference)**

- **Sizes**: 1K, 10K, 50K lines
- **Purpose**: Baseline measurement to subtract generation cost from search benchmarks

## Usage

### Basic Benchmarks (Default Configuration)
```bash
cargo bench
```
Runs with default sizes (1K, 10K, 50K lines) and frequencies (1, 10, 100 matches per dataset).

### Customized Benchmarks
```bash
# Smaller datasets for faster runs
BENCH_SIZES=1000,5000 BENCH_FREQUENCIES=10,50 cargo bench

# Faster benchmark execution
CRITERION_SAMPLES=50 cargo bench

# Quick development testing
CRITERION_MEASUREMENT_TIME=5 CRITERION_SAMPLES=10 cargo bench
```

### Configuration Options

| Environment Variable | Purpose | Default | Example |
|----------------------|---------|---------|---------|
| `BENCH_SIZES` | Line counts to test | `1000,10000,50000` | `1000,5000,25000` |
| `BENCH_FREQUENCIES` | Matches per dataset | `1,10,100` | `5,25,50` |
| `CRITERION_SAMPLES` | Measurement samples | `100` | `50` (faster) |
| `CRITERION_MEASUREMENT_TIME` | Seconds per benchmark | `5` | `10` (more precise) |

### View HTML Reports
After running benchmarks, detailed reports are generated:
```bash
open target/criterion/report/index.html
```

## Example Results

Sample benchmark output from synthetic data (1000-5000 lines, 10-50 matches):

```
synthetic_search/literal/1000lines_10matches
                        time:   [130.75 µs 131.89 µs 133.42 µs]
                        thrpt:  [373.73 MiB/s 378.05 MiB/s 381.37 MiB/s]

synthetic_search/case_insensitive/1000lines_10matches
                        time:   [158.77 µs 161.82 µs 167.15 µs]
                        thrpt:  [298.31 MiB/s 308.15 MiB/s 314.06 MiB/s]

synthetic_search/regex/1000lines_10matches
                        time:   [61.329 µs 61.943 µs 62.678 µs]
                        thrpt:  [795.54 MiB/s 804.98 MiB/s 813.04 MiB/s]

synthetic_search/inverted/1000lines_10matches
                        time:   [129.40 µs 129.99 µs 130.64 µs]
                        thrpt:  [381.69 MiB/s 383.60 MiB/s 385.35 MiB/s]
```

**Key insights from synthetic benchmarks:**
- **Literal search**: ~380 MiB/s (solid baseline performance)
- **Case-insensitive**: ~310 MiB/s (~18% slower than literal due to Unicode lowercasing)  
- **Regex**: ~800 MiB/s (surprisingly fast for simple patterns, benefits from Rust regex crate optimization)
- **Inverted search**: ~380 MiB/s (negligible overhead, just boolean flip)

**Performance scaling:**
- Consistent throughput across different match frequencies (10 vs 50 matches)
- Linear scaling with dataset size (1K vs 5K lines maintain similar MiB/s)
- Memory-bound performance (synthetic data eliminates I/O bottlenecks)

## Interpreting Results

### Throughput Metrics
- Measured in **bytes/second** of text processed
- Higher values = better performance
- Compare relative performance between different search modes

### Key Performance Indicators

1. **Literal vs Regex**: How much overhead does regex parsing add?
2. **Case-sensitive vs Case-insensitive**: Cost of Unicode-aware lowercasing
3. **Match Frequency Impact**: How does hit rate affect performance?
4. **Context Overhead**: Cost of maintaining line buffers for -A/-B/-C
5. **Flag Combinations**: Multiplicative vs additive costs

### Expected Patterns

- **Literal search**: Fastest baseline
- **Case-insensitive**: ~10-30% slower than literal  
- **Regex**: ~2-5x slower than literal (pattern dependent)
- **Inverted search**: Similar to base search (just flips boolean)
- **Context search**: Scales with context window size
- **High match frequency**: May slow down due to more result processing

## Benchmark Design Principles

### Reproducibility
- Fixed random seeds for synthetic data generation
- Consistent data sizes and patterns
- Controlled environment variables

### Representativity  
- Mix of small/medium/large datasets
- Various match frequencies (sparse to dense)
- Real-world text patterns and file sizes
- Common flag combinations

### Isolation
- CPU-only tests separate I/O overhead
- Individual matcher benchmarks isolate algorithm costs
- Throughput normalization enables size-independent comparisons

## Troubleshooting

### Missing Files
```
Skipping fiodor.txt: file not found in BENCH_DATA_DIR
```
**Solution**: Set `BENCH_DATA_DIR` to directory containing test files, or use synthetic-only benchmarks.

### Regex Errors
```
Skipping pattern '[invalid': invalid regex
```
**Solution**: Check that regex patterns in benchmark are valid. This is usually a coding error.

### High Variance
If results show high variance (>10%):
- Close other applications during benchmarking
- Run benchmarks multiple times
- Check for CPU throttling or background processes

## Extending Benchmarks

### Adding New Scenarios
1. Add benchmark function following naming pattern `bench_*`
2. Register in `criterion_group!` macro
3. Use consistent throughput metrics and naming

### Adding New Datasets
1. Place files in benchmark data directory
2. Add filename to `test_files` vector in `bench_real_files`
3. Follow size conventions: small (<100KB), medium (<2MB), large (<10MB)

### Performance Regression Testing
```bash
# Baseline measurement
git checkout baseline_commit
cargo bench --bench search_bench > baseline.txt

# Compare after changes  
git checkout feature_branch
cargo bench --bench search_bench > feature.txt

# Criterion automatically detects regressions when re-running
```

## Historical Context

These benchmarks establish baseline performance characteristics for:
- Core matching algorithms (literal, case-insensitive, regex)
- Feature flag combinations and their interaction costs
- Scalability across different data sizes and match densities
- Real-world performance validation

Results help guide optimization efforts and validate that new features don't introduce performance regressions.