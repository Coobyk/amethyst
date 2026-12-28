# BloodUI

BloodUI is a native app UI library and component kit for Bloodlang (not a web UI kit), aiming for feature and behavior parity with [GPUI](https://www.gpui.rs/).
It provides both a native window host (backed by Blood's `ui.WindowHost`) and a deterministic headless runtime for tests and benchmarks:

| Modules | What they provide |
| --- | --- |
| `geometry.blood` | Pixel units, geometry, and colors |
| `entity.blood`, `app.blood` | Generational entities, globals, and reactive updates |
| `window.blood`, `test_app.blood` | Windows, the headless platform host, and test input simulation |
| `native_host.blood`, `assets.blood` | `NativeWindow` (native window open, frame compilation and presentation, input polling, native clipboard, text measurement) plus image decoding and SVG rasterization |
| `layout.blood`, `style.blood`, `element.blood`, `div.blood` | Flexbox and basic grid layout (`LayoutStyle`, out-of-line `RareLayout`/`GridStyle`), styles, and the element + per-frame `Ui` arena builder pipeline |
| `scene.blood`, `text_system.blood` | Clipped draw-order batches and text shaping, measurement, and wrapping |
| `input.blood`, `focus.blood`, `keymap.blood`, `animation.blood` | Input events, action dispatch, context-aware key bindings, and animation timing |
| `scroll.blood`, `elements_extra.blood` | Scroll state, virtual lists, custom scene drawing, sprites, anchored children, and overlays |
| `os_integration.blood` | Clipboard, drag-and-drop, menu, IME, and accessibility data and state |
| `registry/`, `cli/`, `site/` | Copy-in `.blood` UI kit components (`bloodui.kit`), native `blood-ui` CLI, and static Astro docs/registry site |

`NativeWindow` opens native OS windows, compiles `PaintFrame` into `NativeFrame` and presents via `ui.WindowHost`, polls native input events, accesses the native clipboard, and uploads decoded images and rasterized SVGs (`register_image_bytes`, `register_svg_bytes`). The headless `TestAppContext` host keeps clipboard text in memory. Native drag-and-drop, OS menus, IME, and accessibility bridges are not implemented yet.

```blood
let cx = TestAppContext.new()
defer cx.close()
let counter = cx.app.new_entity(0u64)?
cx.app.update_entity(counter) { count, entity_cx =>
    count += 1
    entity_cx.notify()?
}?
assert cx.app.read(counter) { count => count }? == 1
```

Entities live until `App.release` or app shutdown; copying a handle does not extend an entity's lifetime.
Use `Subscription.unsubscribe` to stop listening or `Subscription.detach` to listen until the entity is released.
Stored callbacks must be noncapturing on Blood 0.0.23.

`LayoutStyle` keeps hot flex/box/padding fields inline and stores rare layout fields (`min_size`, `max_size`, `margin`, `border`, `inset`) in `rare: Vec<RareLayout>` and grid fields in `grid: Vec<GridStyle>`. For high-throughput views, build directly into the window's per-frame `Ui` arena with `Div.push(child, mut ui)`, `Div.push_text(shared, mut ui)` (`SharedString` pre-hashed strings for zero-clone borrowed text shaping), `Window.begin_ui()`, `Window.finish_ui(root)`, or `Window.render_ui(root)`. `LayoutTree` incrementally reuses unchanged and purely translated subtrees across frames and invalidates on style, child, measured-content, font/rem, or viewport changes.

From the package root, run these commands with Blood installed:

```sh
blood check
blood test
blood lint
blood bench
```

`blood bench` runs CPU-side frame benchmarks modeled on GPUI's `dashboard_table` and `realistic_ui` suites ([zed#67868](https://github.com/zed-industries/zed/pull/67868)):

- `bench_dashboard_table_{30,300,3000}_{refresh,hover,scroll}` and `bench_dashboard_table_3000_click` mirror GPUI's non-virtualized 1280x800 table row for row (order number, initials avatar, customer, status pill, progress bar, amount) and its hover and scroll inputs.
- `bench_realistic_ui_*` covers full refresh, cursor blink, typing with a completion menu, editor scroll, project panel navigation, agent streaming, hover, window resize, and font zoom on a 1728x1080 workspace sized like GPUI's (2,000-line file, 600 project entries, 24 chat messages, 7 tabs per pane) with the same input sequences for typing bursts, hover sweeps, resize, and 11 to 20 px zoom.
- `bench_dashboard_table_3000_compile_frame` isolates `compile_frame`, and `bench_uniform_list_1m_scroll` scrolls a 1,000,000-row `UniformList`.

Each frame times layout, prepaint, and paint (`render_ns`) separately from `compile_frame` (`compile_ns`). `FrameStats` reports p50/p90/p95/p99/max and overruns against a `FrameBudget` such as `FrameBudget.at_hz(144)`. `BenchFrame.present` adds native present time when a `NativeWindow` is available. GPU timestamps and shader statistics are not measured because `pkg/ui` does not expose them.

## GPUI comparison

BloodUI's `dashboard_table` and `realistic_ui` benchmarks were compared against GPUI's `gpui_platform` benches ([zed#67868](https://github.com/zed-industries/zed/pull/67868)) built from source on the same GPU-less Linux x86_64 VM (2 vCPUs). Only CPU frame time is compared, because GPUI's GPU work runs on lavapipe there. Caching matches GPUI: the dashboard is one uncached view, and the workspace caches only its 4 top-level views (project panel, 2 editor panes, agent panel). Editor lines are one styled text run per line, as in GPUI. GPUI numbers are midpoints of its measured ranges; BloodUI numbers are medians of 3 runs of `blood bench --samples 10`.

| Scenario | GPUI ms | BloodUI ms | Speedup |
| --- | --- | --- | --- |
| `dashboard_table_30_refresh` | 0.95 | 0.073 | 12.95x |
| `dashboard_table_300_refresh` | 7.80 | 0.494 | 15.78x |
| `dashboard_table_3000_refresh` | 78.00 | 4.943 | 15.78x |
| `dashboard_table_3000_hover` | 78.00 | 4.902 | 15.91x |
| `dashboard_table_3000_scroll` | 78.00 | 5.787 | 13.48x |
| `realistic_ui_full_refresh` | 3.15 | 0.242 | 13.02x |
| `realistic_ui_cursor_blink` | 1.45 | 0.133 | 10.91x |
| `realistic_ui_typing` | 1.45 | 0.142 | 10.18x |
| `realistic_ui_editor_scroll` | 2.40 | 0.223 | 10.75x |
| `realistic_ui_hover` | 1.45 | 0.074 | 19.55x |
| `realistic_ui_project_panel_navigation` | 1.45 | 0.096 | 15.16x |
| `realistic_ui_window_resize` | 4.20 | 0.263 | 15.99x |

- Geometric mean (12 comparable scenarios): 13.88x faster for BloodUI.
- Not comparable: `realistic_ui_font_zoom` is excluded because BloodUI's `TextSystem` is a basic TrueType/ASCII subset without OpenType, bidi, or font fallback, so it does less text work than GPUI.

## Rune comparison

`rune_bench.blood` and `bench_rune_*` in `benches.blood` port [Rune](https://github.com/anomalyco/rune)'s `examples/perf-bench` workloads (same element counts, sizes, state changes, and input sequences) to BloodUI. To compare in both directions, BloodUI's `dashboard_table` and `realistic_ui` fixtures were also ported to Rune under `bench/rune_ports/` using matching non-virtualized rows, syntax color spans (`ColorSpan`), and per-panel `memo` keys (`ws.project`, `ws.editor.0`, `ws.editor.1`, `ws.agent`).

Both frameworks were measured on the same GPU-less Linux x86_64 VM (2 vCPUs, CPU frame time only; Rune headless runs built with `--profile perf` at commit `fe9b5cfd5409` omit GPU upload and presentation; BloodUI `blood bench` built at `-O3`). Numbers below are medians (and min-max ranges) across 3 alternating paired runs (11 measured iterations per run for Rune, 7 samples per run for BloodUI). Ratio is `Rune ms / BloodUI ms` (`>1x` means BloodUI is faster; `<1x` means Rune is faster).

| Scenario | Direction | Rune median ms (range) | BloodUI median ms (range) | Ratio (Rune/BloodUI) | Comparable |
| --- | --- | --- | --- | --- | --- |
| `static_repaint` | Rune -> BloodUI | 0.2669 (0.2410-0.3447) | 0.1764 (0.1523-0.2280) | 1.51x | No |
| `rebuild_50k_virt` | Rune -> BloodUI | 1.3929 (1.1522-1.4557) | 0.0741 (0.0634-0.0901) | 18.79x | Yes |
| `rebuild_50k_eager` | Rune -> BloodUI | 105.6836 (104.6047-120.0935) | 174.2596 (162.5411-180.8375) | 0.61x | Yes |
| `dynamic_list_churn_virt` | Rune -> BloodUI | 1.1466 (1.0087-1.2280) | 0.6839 (0.6551-1.1429) | 1.68x | Yes |
| `grid_13k_virt` | Rune -> BloodUI | 1.0771 (1.0528-1.1566) | 0.6830 (0.6644-0.6936) | 1.58x | Yes |
| `grid_13k_eager` | Rune -> BloodUI | 4.6750 (4.5666-4.9292) | 4.3307 (4.1582-4.4157) | 1.08x | Yes |
| `resize_10k_virt` | Rune -> BloodUI | 0.4310 (0.3995-0.4943) | 0.0549 (0.0491-0.0575) | 7.84x | Yes |
| `resize_10k_eager` | Rune -> BloodUI | 3.0648 (3.0233-3.1423) | 19.1514 (12.0925-23.2793) | 0.16x | Yes |
| `micro_point_hit` | Rune -> BloodUI | 0.000094 (0.000094-0.000103) | 0.000016 (0.000015-0.000016) | 6.06x | Yes |
| `micro_point_hit_all` | Rune -> BloodUI | 0.000103 (0.000101-0.000108) | 0.000053 (0.000050-0.000053) | 1.95x | Yes |
| `editor_typing` | Rune -> BloodUI | 0.2181 (0.2175-0.3320) | 0.2670 (0.2576-0.2736) | 0.82x | No |
| `micro_warm_shape` | Rune -> BloodUI | 0.000043 (0.000043-0.000047) | 0.001536 (0.001533-0.001552) | 0.03x | No |
| `micro_cold_wrap` | Rune -> BloodUI | 0.0224 (0.0208-0.0234) | 0.0060 (0.0058-0.0061) | 3.71x | No |
| `dashboard_table_30_refresh` | BloodUI -> Rune | 0.1493 (0.1477-0.1551) | 0.0779 (0.0775-0.0797) | 1.92x | Yes |
| `dashboard_table_30_hover` | BloodUI -> Rune | 0.2066 (0.1952-0.2106) | 0.0783 (0.0749-0.0833) | 2.64x | Yes |
| `dashboard_table_30_scroll` | BloodUI -> Rune | 1.3987 (1.2708-1.5192) | 0.0828 (0.0810-0.0875) | 16.89x | Yes |
| `dashboard_table_300_refresh` | BloodUI -> Rune | 1.5111 (1.4955-1.7837) | 0.5268 (0.5159-0.5360) | 2.87x | Yes |
| `dashboard_table_300_hover` | BloodUI -> Rune | 1.6532 (1.5892-1.7936) | 0.5875 (0.5148-0.8673) | 2.81x | Yes |
| `dashboard_table_300_scroll` | BloodUI -> Rune | 7.8371 (6.0735-9.9670) | 0.5992 (0.5553-0.6315) | 13.08x | Yes |
| `dashboard_table_3000_refresh` | BloodUI -> Rune | 20.2967 (18.8620-22.3514) | 4.9812 (4.7994-5.1517) | 4.07x | Yes |
| `dashboard_table_3000_hover` | BloodUI -> Rune | 21.4746 (21.2641-45.7618) | 5.1161 (4.9176-5.4438) | 4.20x | Yes |
| `dashboard_table_3000_scroll` | BloodUI -> Rune | 84.0561 (69.7500-106.5746) | 6.1477 (5.9025-6.2782) | 13.67x | Yes |
| `dashboard_table_3000_click` | BloodUI -> Rune | 22.7951 (20.3282-24.7129) | 4.9336 (4.9095-5.3968) | 4.62x | Yes |
| `realistic_ui_full_refresh` | BloodUI -> Rune | 0.4413 (0.4128-0.4413) | 0.2816 (0.2519-0.2900) | 1.57x | Yes |
| `realistic_ui_cursor_blink` | BloodUI -> Rune | 0.4980 (0.4580-0.5023) | 0.1562 (0.1482-0.1597) | 3.19x | Yes |
| `realistic_ui_typing` | BloodUI -> Rune | 0.7407 (0.7108-0.7540) | 0.1929 (0.1512-0.2121) | 3.84x | Yes |
| `realistic_ui_editor_scroll` | BloodUI -> Rune | 2.4115 (2.2618-2.4642) | 0.2283 (0.2231-0.2650) | 10.56x | Yes |
| `realistic_ui_project_panel_navigation` | BloodUI -> Rune | 0.2571 (0.2313-0.2587) | 0.0997 (0.0938-0.0997) | 2.58x | Yes |
| `realistic_ui_agent_streaming` | BloodUI -> Rune | 0.9493 (0.8997-0.9994) | 0.1740 (0.1665-0.2429) | 5.46x | Yes |
| `realistic_ui_hover` | BloodUI -> Rune | 0.2552 (0.2526-0.2670) | 0.0797 (0.0767-0.0843) | 3.20x | Yes |
| `realistic_ui_window_resize` | BloodUI -> Rune | 2.3609 (2.3025-2.5164) | 0.2841 (0.2774-0.5894) | 8.31x | Yes |
| `realistic_ui_font_zoom` | BloodUI -> Rune | 4.4516 (4.2771-4.9942) | 0.2548 (0.2508-0.2890) | 17.47x | No |

- **Geometric mean (27 comparable scenarios):** 3.46x faster for BloodUI overall (1.99x on the 9 Rune-originated scenarios, 4.56x on the 18 BloodUI-originated scenarios).
- **Architectural takeaways:** Rune is 1.6x-6.2x faster on large eager list rebuilds/resizes (`rebuild_50k_eager`, `resize_10k_eager`) where its retained node tree (`PaintKeep` + incremental layout diffing) avoids rebuilding unchanged subtrees. BloodUI is faster on `dashboard_table`, `realistic_ui`, `grid_13k` (both virtual and eager), virtualized lists, and point hit-testing, where its per-frame `Ui` arena and viewport culling incur less per-frame reconciliation overhead. Rune's virtualized list and grid fixtures (`rebuild_50k_virt`, `resize_10k_virt`, `dynamic_list_churn_virt`, `grid_13k_virt`) all use uniform fixed row/cell sizes (`ROW_H = 34.0` px for lists, `64x28` px for grid cells).
- **Not comparable (excluded from geometric mean):**
  - `static_repaint`: Rune repaints an already-laid-out tree via `paint_rect_at_scale_into` without rebuilding or running layout, whereas BloodUI has no separate repaint-only pass and rebuilds, lays out, and paints all 48 cards each iteration.
  - `realistic_ui_font_zoom`, `editor_typing`, `micro_warm_shape`, `micro_cold_wrap`: Rune shapes text with full OpenType, bidi, script/font fallback, and a shaping cache, whereas BloodUI's `TextSystem` is a basic TrueType/ASCII subset with no OpenType, bidi, or font fallback (note that this simpler shaping also contributes to BloodUI's advantage in text-heavy counted scenarios like `realistic_ui_editor_scroll`).
  - `micro_rewrap`: Rune's own `micro_rewrap` benchmark panics on this VM (`expected >= 416 uncached rebreaks, observed 44`), and BloodUI's line wrapping is ASCII-only greedy wrapping.
  - `micro_caret_move`: BloodUI has no grapheme/bidi/soft-wrap caret navigation engine equivalent to Rune's `TextEdit` caret movement (Rune median: 0.000030 ms).
  - `side_spring_split`: Rune-specific spring-physics split-pane animation benchmark; BloodUI has no built-in spring physics engine (Rune median: 1.217 ms).
