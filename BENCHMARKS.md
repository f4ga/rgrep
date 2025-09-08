# rgrep Synthetic Performance Benchmarks

## Quick Start

```bash
# Run all synthetic benchmarks (CPU-focused, no I/O)
cargo bench

# Run specific benchmark category
cargo bench synthetic_search

# Customized dataset sizes and match frequencies
BENCH_SIZES=1000,5000 BENCH_FREQUENCIES=10,50 cargo bench

# Faster execution for testing
CRITERION_SAMPLES=20 cargo bench

# View HTML reports
open target/criterion/report/index.html
```

## Benchmark Categories

| Category | Purpose | Data | Scenarios |
|----------|---------|------|-----------|
| `synthetic_search` | Core algorithm performance (CPU-only) | Generated in-memory text | Literal, regex, case-insensitive, inverted |
| `context_search` | Context line extraction (-A, -B, -C) | Generated text | 1, 3, 5, 10 line windows |
| `flag_combinations` | Multi-flag interaction costs | Generated text | All combinations of ignore_case, regex, invert |
| `dataset_generation` | Data creation overhead (reference) | N/A | Baseline cost measurement |

## Performance Baseline

Based on synthetic benchmarks (1K-5K lines, deterministic patterns):

- **Literal search**: ~380 MiB/s (solid baseline)
- **Case-insensitive**: ~310 MiB/s (18% slower due to Unicode)
- **Regex search**: ~800 MiB/s (optimized Rust regex crate)  
- **Inverted search**: ~380 MiB/s (negligible overhead)

All measurements are CPU-bound with synthetic data, eliminating I/O variability.

## Configuration

Customize benchmark parameters via environment variables:

```bash
# Dataset sizes (number of lines)
export BENCH_SIZES=1000,5000,10000

# Match frequencies (matches per dataset)  
export BENCH_FREQUENCIES=5,25,100

# Criterion settings (faster execution)
export CRITERION_SAMPLES=50
export CRITERION_MEASUREMENT_TIME=3

# Run with custom configuration
cargo bench
```

All benchmarks use deterministic synthetic data for reproducible results.

## Interpreting Results

- **Time**: Lower is better (microseconds per operation)
- **Throughput**: Higher is better (MiB/s processed)
- **Outliers**: Indicates system noise or JIT effects
- **Change**: Comparison with previous benchmark run

Focus on throughput metrics for performance comparisons between different search modes.