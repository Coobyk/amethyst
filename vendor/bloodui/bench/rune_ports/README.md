# Rune ports of BloodUI benchmarks

`bloodui_compare.rs` ports BloodUI's `dashboard_table` (30, 300, and 3,000 non-virtualized rows across refresh, hover, scroll, and click) and `realistic_ui` (1728x1080 IDE workspace with 2,000 syntax-highlighted lines via `ColorSpan`, 600 project entries, 24 agent messages, 7 tabs per pane, and per-panel `memo` keys) to [Rune](https://github.com/anomalyco/rune).

## Reproducing

```sh
git clone https://github.com/anomalyco/rune.git
cd rune
git checkout fe9b5cfd5409
mkdir -p examples/perf-bench/src/bin
cp /path/to/BloodUI/bench/rune_ports/bloodui_compare.rs examples/perf-bench/src/bin/bloodui_compare.rs
cargo build --profile perf -p perf-bench --bin bloodui_compare
./target/perf/bloodui_compare 11
```

Each line prints `<scenario>\t<median_ms>\t<p95_ms>`. To match the comparison in the root `README.md`, run 3 alternating paired runs against `blood bench --samples 7` on the same machine and take the median (and min-max range) across the 3 runs.
