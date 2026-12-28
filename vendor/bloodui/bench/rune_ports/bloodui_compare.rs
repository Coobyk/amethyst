use std::hint::black_box;
use std::rc::Rc;

use rune::text::TextSystem;
use rune::{Color, ColorSpan, Cx, El, Env, Runtime, TextStyle, col, el, memo, row, text};

fn hex(rgb: u32) -> Color {
    Color {
        r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
        g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
        b: (rgb & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

fn warmed_fonts() -> TextSystem {
    let mut fonts = TextSystem::default();
    fonts.set_respect_user_font_smoothing(false);
    fonts.layout_rich("Warm fonts", &[], TextStyle::new(14.0, 400.0), 1.0, None);
    for _ in 0..3 {
        fonts.end_commit();
    }
    fonts
}

fn make_runtime<S: 'static>(
    state: S,
    view: fn(&S, &mut Cx<S>) -> El,
    size: (f32, f32),
) -> Runtime<S> {
    let mut rt = Runtime::with_text(state, view, size, Env::new(true, 1.0), warmed_fonts());
    rt.frame(0.0);
    for _ in 0..30 {
        if !rt.frame(1.0 / 120.0) {
            break;
        }
    }
    rt
}

fn measure_median_ms(warmup: usize, runs: usize, mut step: impl FnMut(usize)) -> (f64, f64) {
    for i in 0..warmup {
        step(i);
    }
    let mut samples = Vec::with_capacity(runs);
    for i in 0..runs {
        let start = rune::time::now();
        step(warmup + i);
        let ns = start.elapsed().as_secs_f64() * 1e9;
        samples.push(ns);
    }
    samples.sort_unstable_by(f64::total_cmp);
    let mid = samples.len() / 2;
    let med = if samples.len() % 2 == 0 {
        (samples[mid - 1] + samples[mid]) * 0.5
    } else {
        samples[mid]
    };
    let p95_idx = (((samples.len() - 1) as f64) * 0.95).round() as usize;
    (med / 1e6, samples[p95_idx.min(samples.len() - 1)] / 1e6)
}

const DASHBOARD_ROW_HEIGHT: f32 = 44.0;
const DASHBOARD_HEADER_HEIGHT: f32 = 40.0;
const BENCH_W: f32 = 1280.0;
const BENCH_H: f32 = 800.0;

struct DashboardRow {
    id: usize,
    row_key: String,
    number: String,
    customer: &'static str,
    initials: &'static str,
    status: &'static str,
    amount: String,
    progress: f32,
    avatar: Color,
}

struct DashboardState {
    rows: Vec<DashboardRow>,
    hovered: Option<usize>,
    selected: Option<usize>,
    scroll_y: f32,
}

impl DashboardState {
    fn new(row_count: usize) -> Self {
        const CUSTOMERS: &[&str] = &[
            "Ada Lovelace",
            "Grace Hopper",
            "Alan Turing",
            "Edsger Dijkstra",
        ];
        const INITIALS: &[&str] = &["AL", "GH", "AT", "ED"];
        const STATUSES: &[&str] = &["Paid", "Pending", "Refunded", "Shipped"];
        const AVATARS: &[u32] = &[0x6366F1, 0xF59E0B, 0x10B981, 0xEF4444];
        let rows = (0..row_count)
            .map(|i| {
                let cents = i % 100;
                let dollars = 20 + (i * 7) % 900;
                DashboardRow {
                    id: i,
                    row_key: format!("dashboard.row.{i}"),
                    number: format!("#{}", 10000 + i),
                    customer: CUSTOMERS[i % 4],
                    initials: INITIALS[i % 4],
                    status: STATUSES[i % 4],
                    amount: format!("${dollars}.{cents:02}"),
                    progress: ((i * 13) % 100) as f32 / 100.0,
                    avatar: hex(AVATARS[i % 4]),
                }
            })
            .collect();
        Self {
            rows,
            hovered: None,
            selected: None,
            scroll_y: 0.0,
        }
    }

    fn max_scroll(&self) -> f32 {
        (DASHBOARD_HEADER_HEIGHT + self.rows.len() as f32 * DASHBOARD_ROW_HEIGHT - BENCH_H).max(0.0)
    }

    fn scroll_by(&mut self, dy: f32) -> bool {
        let next = (self.scroll_y + dy).clamp(0.0, self.max_scroll());
        if next == self.scroll_y {
            return false;
        }
        self.scroll_y = next;
        true
    }

    fn row_at(&self, y_pos: f32) -> Option<usize> {
        let y = y_pos + self.scroll_y - DASHBOARD_HEADER_HEIGHT;
        if y < 0.0 || y_pos >= BENCH_H {
            return None;
        }
        let idx = (y / DASHBOARD_ROW_HEIGHT) as usize;
        (idx < self.rows.len()).then_some(idx)
    }
}

fn dashboard_view(s: &DashboardState, _: &mut Cx<DashboardState>) -> El {
    let base_style = TextStyle::new(16.0, 400.0);
    let init_style = TextStyle::new(11.0, 400.0);
    let status_style = TextStyle::new(12.0, 400.0);
    let header = row()
        .w_full()
        .h(DASHBOARD_HEADER_HEIGHT)
        .px(16.0)
        .center_y()
        .shrink_by(0.0)
        .clip_x().clip_y()
        .fill(hex(0xF1F5F9))
        .child(
            text("Order  Customer  Status  Progress  Amount")
                .font(base_style)
                .color(hex(0x111827)),
        );
    let rows = s.rows.iter().map(|r| {
        let active = s.hovered == Some(r.id) || s.selected == Some(r.id);
        let fill = if active { hex(0xF5F5FF) } else { hex(0xFFFFFF) };
        let row_id = r.id;
        row()
            .key(r.row_key.as_str())
            .w_full()
            .h(DASHBOARD_ROW_HEIGHT)
            .px(16.0)
            .center_y()
            .shrink_by(0.0)
            .clip_x().clip_y()
            .fill(fill)
            .border(1.0, hex(0xEEEEEE))
            .on_press(move |s: &mut DashboardState| {
                s.selected = Some(row_id);
            })
            .child(
                el().w(120.0)
                    .child(text(r.number.as_str()).font(base_style).color(hex(0x777777))),
            )
            .child(
                row()
                    .w(260.0)
                    .center_y()
                    .gap(10.0)
                    .child(
                        el().size(28.0, 28.0)
                            .shrink_by(0.0)
                            .center()
                            .radius(14.0)
                            .fill(r.avatar)
                            .child(text(r.initials).font(init_style).color(hex(0xFFFFFF))),
                    )
                    .child(text(r.customer).font(base_style).color(hex(0x111827))),
            )
            .child(
                el().w(140.0).child(
                    el().h(22.0)
                        .px(10.0)
                        .radius(11.0)
                        .fill(hex(0xE0F2FE))
                        .child(text(r.status).font(status_style).color(hex(0x0369A1))),
                ),
            )
            .child(
                el().w(200.0).child(
                    el().size(160.0, 6.0)
                        .radius(3.0)
                        .fill(hex(0xE5E7EB))
                        .child(
                            el().h_full()
                                .w(160.0 * r.progress)
                                .radius(3.0)
                                .fill(hex(0x6366F1)),
                        ),
                ),
            )
            .child(
                row()
                    .grow(1.0)
                    .justify_end()
                    .child(text(r.amount.as_str()).font(base_style).color(hex(0x111827))),
            )
    });
    let content = col()
        .absolute(0.0, -s.scroll_y)
        .w_full()
        .child(header)
        .children(rows);
    col()
        .key("dashboard.scroll")
        .w_full()
        .h_full()
        .clip_x().clip_y()
        .fill(hex(0xF8FAFC))
        .on_pointer_move(|s: &mut DashboardState, p| {
            s.hovered = s.row_at(p.y);
        })
        .on_wheel(|s: &mut DashboardState, w, _| {
            if !s.scroll_by(w.dy) {
                s.scroll_y = 0.0;
            }
            true
        })
        .child(content)
}

#[derive(Clone, Copy)]
enum DashScenario {
    Refresh,
    Hover,
    Scroll,
    Click,
}

fn run_dashboard(name: &str, rows: usize, scenario: DashScenario, runs: usize) {
    let mut rt = make_runtime(DashboardState::new(rows), dashboard_view, (BENCH_W, BENCH_H));
    let visible_rows = (((BENCH_H - DASHBOARD_HEADER_HEIGHT) / DASHBOARD_ROW_HEIGHT) as usize).max(1);
    let (med, p95) = measure_median_ms(3, runs, |tick| {
        let step = tick + 1;
        let y_pos = DASHBOARD_HEADER_HEIGHT + (2 + step % 2) as f32 * DASHBOARD_ROW_HEIGHT + 22.0;
        let dy = if (step / 4) % 2 == 0 { 10.0 } else { -10.0 };
        match scenario {
            DashScenario::Refresh => {
                rt.invalidate();
            }
            DashScenario::Hover => {
                rt.pointer_move(400.0, y_pos);
            }
            DashScenario::Scroll => {
                rt.wheel_event(rune::WheelEvent::new(0.0, dy).at(400.0, 400.0));
            }
            DashScenario::Click => {
                let first = (rt.state.scroll_y / DASHBOARD_ROW_HEIGHT) as usize;
                let idx = (first + tick % visible_rows).min(rt.state.rows.len().saturating_sub(1));
                let y_click = DASHBOARD_HEADER_HEIGHT
                    + (idx as f32 * DASHBOARD_ROW_HEIGHT - rt.state.scroll_y)
                    + DASHBOARD_ROW_HEIGHT * 0.5;
                rt.pointer_down(400.0, y_click);
                rt.pointer_up(400.0, y_click);
            }
        }
        rt.frame(1.0 / 120.0);
        black_box(rt.instances().len());
    });
    println!("{name}\t{med:.4}\t{p95:.4}");
}

const WS_LINE_COUNT: usize = 2000;
const WS_ENTRY_COUNT: usize = 600;
const WS_MSG_COUNT: usize = 24;
const WS_TABS: usize = 7;
const WS_W: f32 = 1728.0;
const WS_H: f32 = 1080.0;
const WS_TITLE_H: f32 = 34.0;
const WS_STATUS_H: f32 = 24.0;
const WS_TAB_H: f32 = 32.0;
const WS_ENTRY_H: f32 = 26.0;
const WS_PANEL_W: f32 = 280.0;
const WS_AGENT_W: f32 = 420.0;

struct WsEntry {
    id: String,
    name: String,
    depth: usize,
    is_dir: bool,
}

struct WsMessage {
    author: &'static str,
    body: String,
}

struct HighlightedLine {
    text: String,
    spans: Rc<[ColorSpan]>,
}

struct WsState {
    lines: Vec<String>,
    highlighted: Vec<HighlightedLine>,
    entries: Vec<WsEntry>,
    messages: Vec<WsMessage>,
    viewport: (f32, f32),
    scroll_line: usize,
    cursor_line: usize,
    cursor_col: usize,
    cursor_visible: bool,
    completion: bool,
    typed: u64,
    selected_entry: usize,
    hovered_entry: Option<usize>,
    font_size: f32,
    streamed: u64,
    force_gen: u64,
}

fn ws_source_line(index: usize) -> String {
    match index % 8 {
        0 => format!("pub fn render_item_{index}(cx: &mut Context, value: u64) -> AnyElement {{"),
        1 => format!("    let label = format!(\"item {{}}\", value + {index});"),
        2 => "    if value % 2 == 0 { return div().child(label).into_any(); }".to_string(),
        3 => format!("    // render {index} rows with syntax highlighting"),
        4 => format!("    let offset = self.scroll_top + {index} as f32 * LINE_HEIGHT;"),
        5 => "    cx.notify();".to_string(),
        6 => "    div().flex().gap_2().child(Label::new(label)).into_any()".to_string(),
        _ => "}".to_string(),
    }
}

fn ws_highlight(s: &str) -> HighlightedLine {
    let mut spans = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut in_comment = false;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        while i < bytes.len() && bytes[i] != b' ' {
            i += 1;
        }
        let tok = &s[start..i];
        if tok.starts_with("//") {
            in_comment = true;
        }
        let color = if in_comment {
            hex(0x6A7A94)
        } else if matches!(tok, "pub" | "fn" | "let" | "if" | "return" | "as" | "mut") {
            hex(0xC792EA)
        } else if tok.contains('"') {
            hex(0xA5D6A7)
        } else if bytes[start].is_ascii_digit() {
            hex(0xF2A272)
        } else if tok.contains('(') {
            hex(0x82AAFF)
        } else {
            hex(0xD6DEEB)
        };
        spans.push(ColorSpan::new(start as u32, i as u32, color));
    }
    HighlightedLine {
        text: s.to_string(),
        spans: Rc::from(spans),
    }
}

impl WsState {
    fn new() -> Self {
        let mut lines = Vec::with_capacity(WS_LINE_COUNT);
        let mut highlighted = Vec::with_capacity(WS_LINE_COUNT);
        for i in 0..WS_LINE_COUNT {
            let raw = ws_source_line(i);
            highlighted.push(ws_highlight(&raw));
            lines.push(raw);
        }
        let entries = (0..WS_ENTRY_COUNT)
            .map(|i| {
                let id = format!("workspace.entry.{i}");
                match i % 6 {
                    0 => WsEntry { id, name: format!("crate_{}", i / 6), depth: 0, is_dir: true },
                    1 => WsEntry { id, name: "src".into(), depth: 1, is_dir: true },
                    2 => WsEntry { id, name: "lib.rs".into(), depth: 2, is_dir: false },
                    3 => WsEntry { id, name: format!("element_{i}.rs"), depth: 2, is_dir: false },
                    4 => WsEntry { id, name: format!("window_{i}.rs"), depth: 2, is_dir: false },
                    _ => WsEntry { id, name: "Cargo.toml".into(), depth: 1, is_dir: false },
                }
            })
            .collect();
        let messages = (0..WS_MSG_COUNT)
            .map(|i| {
                if i % 2 == 0 {
                    WsMessage {
                        author: "You",
                        body: format!("Why does the editor re-layout every line when I scroll through file {i}?"),
                    }
                } else {
                    WsMessage {
                        author: "Agent",
                        body: format!("The element tree is rebuilt each frame, so layout runs for every visible line in pane {i}."),
                    }
                }
            })
            .collect();
        Self {
            lines,
            highlighted,
            entries,
            messages,
            viewport: (WS_W, WS_H),
            scroll_line: 120,
            cursor_line: 140,
            cursor_col: 16,
            cursor_visible: true,
            completion: false,
            typed: 0,
            selected_entry: 0,
            hovered_entry: None,
            font_size: 15.0,
            streamed: 0,
            force_gen: 0,
        }
    }

    fn line_height(&self) -> f32 {
        self.font_size * 1.6
    }

    fn char_width(&self) -> f32 {
        self.font_size * 0.6
    }

    fn visible_lines(&self) -> usize {
        let h = (self.viewport.1 - WS_TITLE_H - WS_STATUS_H - WS_TAB_H).max(0.0);
        (h / self.line_height()) as usize + 1
    }

    fn visible_entries(&self) -> usize {
        let h = (self.viewport.1 - WS_TITLE_H - WS_STATUS_H).max(0.0);
        ((h / WS_ENTRY_H) as usize).max(1)
    }

    fn first_entry(&self) -> usize {
        let vis = self.visible_entries();
        if self.selected_entry >= vis {
            self.selected_entry - vis + 1
        } else {
            0
        }
    }

    fn type_char(&mut self, step: usize) {
        if step % 32 == 0 {
            let reset = ws_source_line(self.cursor_line);
            self.highlighted[self.cursor_line] = ws_highlight(&reset);
            self.lines[self.cursor_line] = reset;
            self.cursor_line = 140 + (step / 32) % 8;
            self.cursor_col = 16;
        }
        let line = self.cursor_line;
        let offset = self.cursor_col.min(self.lines[line].len());
        self.cursor_col = offset;
        let ch = (b'a' + (step % 26) as u8) as char;
        self.lines[line].insert(offset, ch);
        let off = offset as u32;
        let mut spans = self.highlighted[line].spans.to_vec();
        for sp in &mut spans {
            if sp.start >= off {
                sp.start += 1;
                sp.end += 1;
            } else if sp.end >= off {
                sp.end += 1;
            }
        }
        self.highlighted[line] = HighlightedLine {
            text: self.lines[line].clone(),
            spans: Rc::from(spans),
        };
        self.cursor_col += 1;
        self.completion = true;
        self.typed += 1;
        self.cursor_visible = true;
    }

    fn stream_token(&mut self) {
        let token = self.streamed;
        self.streamed += 1;
        let last = self.messages.len() - 1;
        if self.messages[last].author != "Agent" || self.messages[last].body.len() > 600 {
            self.messages.push(WsMessage {
                author: "Agent",
                body: format!("Streaming token{token}"),
            });
            if self.messages.len() > 8 {
                self.messages.remove(0);
            }
            return;
        }
        if token % 3 == 0 {
            self.messages[last].body.push_str(&format!("\ntoken{token}"));
        } else {
            self.messages[last].body.push_str(&format!(" token{token}"));
        }
    }
}

fn ws_icon(is_dir: bool) -> El {
    el().size(14.0, 14.0)
        .shrink_by(0.0)
        .radius(3.0)
        .fill(if is_dir { hex(0x8AB4F8) } else { hex(0xC3CEE3) })
}

fn ws_editor_panel(s: &WsState, pane: usize) -> El {
    let gutter = s.char_width() * 5.0 + 8.0;
    let visible = s.visible_lines();
    let start = if pane == 0 {
        s.scroll_line
    } else {
        (s.scroll_line + 500) % s.lines.len()
    };
    let end = (start + visible).min(s.lines.len());
    let lh = s.line_height();
    let font = TextStyle::new(s.font_size, 400.0);
    let mut lines = col()
        .grow(1.0)
        .w_full()
        .clip_x().clip_y()
        .fill(hex(0x1E2A40))
        .children((start..end).map(|idx| {
            let hl = &s.highlighted[idx];
            row()
                .h(lh)
                .w_full()
                .shrink_by(0.0)
                .center_y()
                .child(
                    el().w(gutter).child(
                        text(format!("{}", idx + 1))
                            .font(font)
                            .color(hex(0x4B5A73)),
                    ),
                )
                .child(
                    text(hl.text.as_str())
                        .font(font)
                        .color(hex(0xD6DEEB))
                        .color_spans_shared(Rc::clone(&hl.spans)),
                )
        }));
    if pane == 0 && s.cursor_visible && s.cursor_line >= start && s.cursor_line < end {
        let top = (s.cursor_line - start) as f32 * lh;
        lines = lines.child(
            el().absolute(gutter + s.cursor_col as f32 * s.char_width(), top)
                .size(2.0, lh)
                .fill(hex(0x82AAFF)),
        );
    }
    let tab_style = TextStyle::new(14.0, 400.0);
    let tabs = row().h_full().clip_x().clip_y().children((0..WS_TABS).map(|t| {
        row()
            .h_full()
            .px(12.0)
            .gap(6.0)
            .center_y()
            .fill(if t == 0 { hex(0x1E2A40) } else { hex(0x152036) })
            .child(ws_icon(false))
            .child(
                text(format!("element_{pane}_{t}.rs"))
                    .font(tab_style)
                    .color(hex(0xD6DEEB)),
            )
    }));
    col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(
            row()
                .h(WS_TAB_H)
                .w_full()
                .shrink_by(0.0)
                .fill(hex(0x152036))
                .child(tabs),
        )
        .child(lines)
}

fn ws_project_panel(s: &WsState) -> El {
    let first = s.first_entry();
    let end = (first + s.visible_entries()).min(s.entries.len());
    let style = TextStyle::new(14.0, 400.0);
    col()
        .w(WS_PANEL_W)
        .h_full()
        .shrink_by(0.0)
        .clip_x().clip_y()
        .fill(hex(0x152036))
        .children((first..end).map(|idx| {
            let e = &s.entries[idx];
            let fill = if idx == s.selected_entry {
                hex(0x2B4A7A)
            } else if s.hovered_entry == Some(idx) {
                hex(0x22314D)
            } else {
                hex(0x152036)
            };
            row()
                .key(e.id.as_str())
                .h(WS_ENTRY_H)
                .w_full()
                .shrink_by(0.0)
                .center_y()
                .gap(6.0)
                .pl(8.0 + e.depth as f32 * 12.0)
                .fill(fill)
                .child(ws_icon(e.is_dir))
                .child(text(e.name.as_str()).font(style).color(hex(0xD6DEEB)))
        }))
}

fn ws_agent_panel(s: &WsState) -> El {
    let head_style = TextStyle::new(13.0, 400.0);
    let author_style = TextStyle::new(12.0, 400.0);
    let body_style = TextStyle::new(14.0, 400.0);
    let thread = col()
        .grow(1.0)
        .w_full()
        .justify_end()
        .gap(8.0)
        .clip_x().clip_y()
        .children(s.messages.iter().map(|m| {
            col()
                .w_full()
                .shrink_by(0.0)
                .gap(4.0)
                .padding(8.0)
                .radius(6.0)
                .fill(if m.author == "You" {
                    hex(0x22314D)
                } else {
                    hex(0x1A253B)
                })
                .child(text(m.author).font(author_style).color(hex(0x8A9BB8)))
                .child(text(m.body.as_str()).font(body_style).color(hex(0xD6DEEB)).w_full())
        }));
    col()
        .w(WS_AGENT_W)
        .h_full()
        .shrink_by(0.0)
        .gap(8.0)
        .padding(8.0)
        .clip_x().clip_y()
        .fill(hex(0x131C2E))
        .child(
            row()
                .h(28.0)
                .w_full()
                .center_y()
                .justify_between()
                .child(text("Agent").font(head_style).color(hex(0xD6DEEB)))
                .child(row().gap(6.0).child(ws_icon(false)).child(ws_icon(true))),
        )
        .child(thread)
}

fn ws_view(s: &WsState, _: &mut Cx<WsState>) -> El {
    let vw = (s.viewport.0 * 4.0) as u64;
    let vh = (s.viewport.1 * 4.0) as u64;
    let fs = (s.font_size * 16.0) as u64;
    let ui_style = TextStyle::new(14.0, 400.0);
    let title = row()
        .h(WS_TITLE_H)
        .w_full()
        .shrink_by(0.0)
        .center_y()
        .justify_between()
        .px(10.0)
        .fill(hex(0x0F1728))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(el().size(12.0, 12.0).radius(6.0).fill(hex(0xFF5F57)))
                .child(el().size(12.0, 12.0).radius(6.0).fill(hex(0xFEBC2E)))
                .child(el().size(12.0, 12.0).radius(6.0).fill(hex(0x28C840)))
                .child(text("bloodui").font(ui_style).color(hex(0xD6DEEB)))
                .child(text("main").font(ui_style).color(hex(0x8A9BB8))),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(ws_icon(false))
                .child(ws_icon(true))
                .child(text("Share").font(ui_style).color(hex(0xD6DEEB))),
        );
    let status = row()
        .h(WS_STATUS_H)
        .w_full()
        .shrink_by(0.0)
        .center_y()
        .gap(16.0)
        .px(10.0)
        .fill(hex(0x0F1728))
        .child(text("main").font(ui_style).color(hex(0xD6DEEB)))
        .child(text("0 errors").font(ui_style).color(hex(0xD6DEEB)))
        .child(
            text(format!("Ln {}, Col {}", s.cursor_line + 1, s.cursor_col + 1))
                .font(ui_style)
                .color(hex(0xD6DEEB)),
        )
        .child(text("Rust").font(ui_style).color(hex(0xD6DEEB)))
        .child(text("UTF-8").font(ui_style).color(hex(0xD6DEEB)))
        .child(
            text(format!("{}px", s.font_size as u64))
                .font(ui_style)
                .color(hex(0xD6DEEB)),
        );

    let project = memo(
        "ws.project",
        (s.force_gen, vh, s.selected_entry, s.hovered_entry),
        || ws_project_panel(s),
    );
    let ed0 = memo(
        "ws.editor.0",
        (
            s.force_gen,
            vw,
            vh,
            s.scroll_line,
            fs,
            s.typed,
            s.cursor_line,
            s.cursor_col,
            s.cursor_visible,
        ),
        || ws_editor_panel(s, 0),
    );
    let ed1 = memo(
        "ws.editor.1",
        (s.force_gen, vw, vh, s.scroll_line, fs),
        || ws_editor_panel(s, 1),
    );
    let agent = memo("ws.agent", (s.force_gen, vh, s.streamed), || {
        ws_agent_panel(s)
    });

    let body = row()
        .grow(1.0)
        .w_full()
        .clip_x().clip_y()
        .child(project)
        .child(ed0)
        .child(ed1)
        .child(agent);
    let mut root = col()
        .w_full()
        .h_full()
        .fill(hex(0x111A2C))
        .on_pointer_move(|s: &mut WsState, p| {
            let ry = p.y - WS_TITLE_H;
            s.hovered_entry = if ry < 0.0 || p.x >= WS_PANEL_W {
                None
            } else {
                let idx = s.first_entry() + (ry / WS_ENTRY_H) as usize;
                (idx < s.entries.len()).then_some(idx)
            };
        })
        .child(title)
        .child(body)
        .child(status);
    if s.completion {
        let x = WS_PANEL_W + s.char_width() * 5.0 + 8.0 + s.cursor_col as f32 * s.char_width();
        let y = WS_TITLE_H
            + WS_TAB_H
            + (s.cursor_line - s.scroll_line.min(s.cursor_line) + 1) as f32 * s.line_height();
        let menu = col()
            .absolute(x, y)
            .w(260.0)
            .padding(4.0)
            .radius(6.0)
            .fill(hex(0x22314D))
            .children((0..8u64).map(|k| {
                row()
                    .h(22.0)
                    .w_full()
                    .px(6.0)
                    .gap(6.0)
                    .center_y()
                    .fill(if k == s.typed % 8 {
                        hex(0x2B4A7A)
                    } else {
                        hex(0x22314D)
                    })
                    .child(ws_icon(false))
                    .child(
                        text(format!("complete_item_{k}"))
                            .font(ui_style)
                            .color(hex(0xD6DEEB)),
                    )
                    .child(text("fn(u64) -> u64").font(ui_style).color(hex(0x6A7A94)))
            }));
        root = root.child(menu);
    }
    root
}

#[derive(Clone, Copy)]
enum WsScenario {
    FullRefresh,
    CursorBlink,
    Typing,
    EditorScroll,
    ProjectPanelNav,
    AgentStreaming,
    Hover,
    WindowResize,
    FontZoom,
}

fn ws_triangle(step: usize, period: usize) -> f32 {
    let phase = step % period;
    (if phase < period / 2 {
        phase
    } else {
        period - phase
    }) as f32
}

fn run_ws(name: &str, scenario: WsScenario, runs: usize) {
    let mut rt = make_runtime(WsState::new(), ws_view, (WS_W, WS_H));
    let (med, p95) = measure_median_ms(3, runs, |tick| {
        let step = tick + 1;
        match scenario {
            WsScenario::FullRefresh => {
                rt.state.force_gen += 1;
            }
            WsScenario::CursorBlink => {
                rt.state.cursor_visible = !rt.state.cursor_visible;
            }
            WsScenario::Typing => {
                rt.state.type_char(step);
            }
            WsScenario::EditorScroll => {
                let vis = rt.state.visible_lines();
                let last = rt.state.lines.len().saturating_sub(vis);
                rt.state.scroll_line = if rt.state.scroll_line + 3 > last {
                    0
                } else {
                    rt.state.scroll_line + 3
                };
            }
            WsScenario::ProjectPanelNav => {
                rt.state.selected_entry = (rt.state.selected_entry + 1) % rt.state.entries.len();
            }
            WsScenario::AgentStreaming => {
                rt.state.stream_token();
            }
            WsScenario::Hover => {
                let r = (step % 24) as f32;
                let (x, y) = if step % 48 < 24 {
                    (120.0, WS_TITLE_H + WS_ENTRY_H * (r + 0.5))
                } else {
                    (WS_PANEL_W + 60.0 + r * 40.0, 50.0)
                };
                rt.pointer_move(x, y);
            }
            WsScenario::WindowResize => {
                let d = ws_triangle(step, 32);
                let sz = (WS_W - d * 24.0, WS_H - d * 12.0);
                rt.state.viewport = sz;
                rt.set_viewport(sz, 1.0);
                rt.invalidate();
            }
            WsScenario::FontZoom => {
                rt.state.font_size = 11.0 + ws_triangle(step, 18);
                rt.invalidate();
            }
        }
        if !matches!(scenario, WsScenario::Hover | WsScenario::WindowResize | WsScenario::FontZoom) {
            rt.invalidate();
        }
        rt.frame(1.0 / 120.0);
        black_box(rt.instances().len());
    });
    println!("{name}\t{med:.4}\t{p95:.4}");
}

fn main() {
    let runs: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(11);
    run_dashboard("dashboard_table_30_refresh", 30, DashScenario::Refresh, runs);
    run_dashboard("dashboard_table_30_hover", 30, DashScenario::Hover, runs);
    run_dashboard("dashboard_table_30_scroll", 30, DashScenario::Scroll, runs);
    run_dashboard("dashboard_table_300_refresh", 300, DashScenario::Refresh, runs);
    run_dashboard("dashboard_table_300_hover", 300, DashScenario::Hover, runs);
    run_dashboard("dashboard_table_300_scroll", 300, DashScenario::Scroll, runs);
    run_dashboard("dashboard_table_3000_refresh", 3000, DashScenario::Refresh, runs);
    run_dashboard("dashboard_table_3000_hover", 3000, DashScenario::Hover, runs);
    run_dashboard("dashboard_table_3000_scroll", 3000, DashScenario::Scroll, runs);
    run_dashboard("dashboard_table_3000_click", 3000, DashScenario::Click, runs);
    run_ws("realistic_ui_full_refresh", WsScenario::FullRefresh, runs);
    run_ws("realistic_ui_cursor_blink", WsScenario::CursorBlink, runs);
    run_ws("realistic_ui_typing", WsScenario::Typing, runs);
    run_ws("realistic_ui_editor_scroll", WsScenario::EditorScroll, runs);
    run_ws("realistic_ui_project_panel_navigation", WsScenario::ProjectPanelNav, runs);
    run_ws("realistic_ui_agent_streaming", WsScenario::AgentStreaming, runs);
    run_ws("realistic_ui_hover", WsScenario::Hover, runs);
    run_ws("realistic_ui_window_resize", WsScenario::WindowResize, runs);
    run_ws("realistic_ui_font_zoom", WsScenario::FontZoom, runs);
}
