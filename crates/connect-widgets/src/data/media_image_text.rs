use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ImageBackdrop {
    #[default]
    Checkerboard,
    Dark,
    Light,
}

impl ImageBackdrop {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Checkerboard => "checker",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Checkerboard => "Grid",
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[component]
pub fn ImageViewer(
    src: String,
    #[props(default)] title: Option<String>,
    #[props(default)] meta: Option<String>,
    #[props(default = 320.0)] height_px: f64,
) -> Element {
    let mut prev_src = use_signal(|| src.clone());
    let mut zoom_pct = use_signal(|| 100.0_f64);
    let mut rot_deg = use_signal(|| 0_i32);
    let mut pan = use_signal(|| (0.0_f64, 0.0_f64));
    let mut drag_origin: Signal<Option<(f64, f64, f64, f64)>> = use_signal(|| None);
    let mut backdrop = use_signal(ImageBackdrop::default);

    if *prev_src.peek() != src {
        prev_src.set(src.clone());
        zoom_pct.set(100.0);
        rot_deg.set(0);
        pan.set((0.0, 0.0));
    }

    let z = zoom_pct();
    let scale_val = z / 100.0;
    let r = rot_deg();
    let (px, py) = pan();
    let is_panning = drag_origin().is_some();
    let safe_h = height_px.max(180.0);
    let cursor_css = if is_panning {
        "var(--cw-cursor-grabbing)"
    } else {
        "var(--cw-cursor-grab)"
    };
    let img_trans = if is_panning {
        "none"
    } else {
        "transform 0.16s cubic-bezier(0.22,1,0.36,1)"
    };

    rsx! {
        div {
            class: "cw-card cw-media-shell",
            div {
                class: "cw-media-header",
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:8px;min-width:0;",
                    Icon { name: IconName::Palette, size: 15, class: "cw-text-accent cw-shrink-0".to_string() }
                    if let Some(t) = title.clone() {
                        span { class: "cw-text-sm cw-text-fg cw-truncate", style: "font-weight:700;", "{t}" }
                    }
                    if let Some(m) = meta {
                        span { class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0", "{m}" }
                    }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:4px;",
                    button {
                        r#type: "button",
                        aria_label: "Zoom out",
                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                        onclick: move |_| zoom_pct.set((zoom_pct() - 25.0).clamp(25.0, 400.0)),
                        Icon { name: IconName::Minus, size: 13 }
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-tabular cw-text-fg",
                        style: "min-width:44px;text-align:center;font-weight:700;",
                        "{z:.0}%"
                    }
                    button {
                        r#type: "button",
                        aria_label: "Zoom in",
                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                        onclick: move |_| zoom_pct.set((zoom_pct() + 25.0).clamp(25.0, 400.0)),
                        Icon { name: IconName::Plus, size: 13 }
                    }
                    button {
                        r#type: "button",
                        title: "Rotate 90°",
                        aria_label: "Rotate image",
                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                        onclick: move |_| rot_deg.set((rot_deg() - 90).rem_euclid(360)),
                        Icon { name: IconName::RotateCcw, size: 13 }
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn-subtle cw-text-xs",
                        style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                        onclick: move |_| {
                            zoom_pct.set(100.0);
                            rot_deg.set(0);
                            pan.set((0.0, 0.0));
                        },
                        "Fit"
                    }
                    span { style: "width:1px;height:16px;background:var(--cw-border);margin:0 2px;" }
                    for bg in [ImageBackdrop::Checkerboard, ImageBackdrop::Dark, ImageBackdrop::Light] {
                        button {
                            key: "{bg.as_str()}",
                            r#type: "button",
                            class: if backdrop() == bg { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs" },
                            style: "height:24px;padding:0 7px;border-radius:6px;font-size:11px;font-weight:600;cursor:pointer;",
                            onclick: move |_| backdrop.set(bg),
                            "{bg.label()}"
                        }
                    }
                }
            }

            div {
                "data-backdrop": "{backdrop().as_str()}",
                class: "cw-image-stage",
                style: "height:{safe_h:.0}px;cursor:{cursor_css};touch-action:none;",
                onwheel: move |evt| {
                    evt.prevent_default();
                    let dy = evt.data().delta().strip_units().y;
                    let step = if dy < 0.0 { 15.0 } else { -15.0 };
                    zoom_pct.set((zoom_pct() + step).clamp(25.0, 400.0));
                },
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let c = evt.data().client_coordinates();
                    let (ox, oy) = pan();
                    drag_origin.set(Some((c.x, c.y, ox, oy)));
                },
                onmousemove: move |evt| {
                    if let Some((sx, sy, ox, oy)) = drag_origin() {
                        if evt.data().held_buttons().is_empty() {
                            drag_origin.set(None);
                        } else {
                            let c = evt.data().client_coordinates();
                            pan.set((ox + c.x - sx, oy + c.y - sy));
                        }
                    }
                },
                onmouseup: move |_| drag_origin.set(None),
                onmouseleave: move |_| drag_origin.set(None),
                ontouchstart: move |evt| {
                    let touches = evt.data().touches();
                    if touches.len() >= 2 {
                        evt.prevent_default();
                        let a = touches[0].client_coordinates();
                        let b = touches[1].client_coordinates();
                        let dist = (b.x - a.x).hypot(b.y - a.y).max(8.0);
                        drag_origin.set(Some((-dist, zoom_pct(), 0.0, 0.0)));
                    } else if let Some(t) = touches.first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let (ox, oy) = pan();
                        drag_origin.set(Some((c.x, c.y, ox, oy)));
                    }
                },
                ontouchmove: move |evt| {
                    let touches = evt.data().touches();
                    if touches.len() >= 2 {
                        evt.prevent_default();
                        let a = touches[0].client_coordinates();
                        let b = touches[1].client_coordinates();
                        let dist = (b.x - a.x).hypot(b.y - a.y).max(8.0);
                        if let Some((neg_d, orig_z, _, _)) = drag_origin() {
                            if neg_d < 0.0 {
                                zoom_pct.set((orig_z * (dist / -neg_d)).clamp(25.0, 400.0).round());
                            } else {
                                drag_origin.set(Some((-dist, zoom_pct(), 0.0, 0.0)));
                            }
                        } else {
                            drag_origin.set(Some((-dist, zoom_pct(), 0.0, 0.0)));
                        }
                    } else if let (Some((sx, sy, ox, oy)), Some(t)) = (drag_origin(), touches.first()) {
                        if sx >= 0.0 {
                            evt.prevent_default();
                            let c = t.client_coordinates();
                            pan.set((ox + c.x - sx, oy + c.y - sy));
                        }
                    }
                },
                ontouchend: move |_| drag_origin.set(None),
                ontouchcancel: move |_| drag_origin.set(None),
                ondoubleclick: move |_| {
                    zoom_pct.set(100.0);
                    rot_deg.set(0);
                    pan.set((0.0, 0.0));
                },
                img {
                    src: "{src}",
                    alt: title.unwrap_or_else(|| "Preview image".to_string()),
                    draggable: "false",
                    class: "cw-image-el",
                    style: "transform:translate3d({px:.1}px, {py:.1}px, 0) scale({scale_val:.3}) rotate({r}deg);transition:{img_trans};",
                }
            }
        }
    }
}

pub fn parse_delimited_table(text: &str, delimiter: char) -> (Vec<String>, Vec<Vec<String>>) {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let parse_row = |line: &str| -> Vec<String> {
        let mut cells = Vec::new();
        let mut cur = String::new();
        let mut in_quotes = false;
        for ch in line.chars() {
            if ch == '"' {
                in_quotes = !in_quotes;
            } else if ch == delimiter && !in_quotes {
                cells.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(ch);
            }
        }
        cells.push(cur.trim().to_string());
        cells
    };
    let Some(first) = lines.next() else {
        return (Vec::new(), Vec::new());
    };
    let headers = parse_row(first);
    let rows = lines.map(parse_row).collect();
    (headers, rows)
}

fn format_byte_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

#[cfg(feature = "code")]
fn render_markdown_rich(content: &str) -> Element {
    rsx! {
        div {
            style: "padding:6px 14px;",
            crate::code::MarkdownPreview { markdown: content.to_string() }
        }
    }
}

#[cfg(not(feature = "code"))]
fn render_markdown_rich(_content: &str) -> Element {
    rsx! {}
}

#[component]
pub fn TextDataViewer(
    content: String,
    #[props(default)] title: Option<String>,
    #[props(default = "txt".to_string())] format: String,
    #[props(default = 320.0)] max_height_px: f64,
    #[props(default = 0)] base_offset: u64,
    #[props(default)] total_bytes: Option<u64>,
    #[props(default)] on_seek_offset: Option<EventHandler<u64>>,
) -> Element {
    let fmt_low = format.trim().trim_start_matches('.').to_ascii_lowercase();
    let eff_total = total_bytes.unwrap_or(content.len() as u64);
    let is_streamed = eff_total > content.len() as u64 || base_offset > 0;
    let is_tabular = fmt_low == "csv" || fmt_low == "tsv";
    let is_json = fmt_low == "json";
    let is_large_json = is_json && (is_streamed || content.len() > 256 * 1024);
    let is_markdown =
        cfg!(feature = "code") && !is_streamed && (fmt_low == "md" || fmt_low == "markdown");
    let has_rich_mode = is_tabular || is_json || is_markdown;

    let mut rich_view = use_signal(|| has_rich_mode);
    let mut prev_fmt = use_signal(|| fmt_low.clone());
    let mut show_lines = use_signal(|| true);
    let mut wrap_lines = use_signal(|| true);
    let mut filter_q = use_signal(String::new);
    let mut copied = use_signal(|| false);

    if *prev_fmt.peek() != fmt_low {
        prev_fmt.set(fmt_low.clone());
        rich_view.set(has_rich_mode);
    }

    let rich_active = has_rich_mode && rich_view();
    let rich_toggle_label = if !rich_active {
        "Raw"
    } else if is_tabular {
        "Table"
    } else if is_large_json {
        "Outline"
    } else if is_json {
        "Tree"
    } else {
        "Rendered"
    };

    let total_lines = content.lines().count().max(1);
    let size_lbl = format_byte_size(eff_total);
    let q = filter_q();
    let q_low = q.trim().to_ascii_lowercase();
    let safe_h = max_height_px.max(160.0);
    let copy_buf = content.clone();
    let json_title = title.clone().unwrap_or_else(|| "JSON Document".to_string());
    let win_len = (content.len() as u64).max(4096);
    let max_seek = eff_total.saturating_sub(win_len);

    let filtered_lines: Vec<(usize, &str)> = content
        .lines()
        .enumerate()
        .filter(|(_, l)| q_low.is_empty() || l.to_ascii_lowercase().contains(&q_low))
        .take(350)
        .collect();

    rsx! {
        div {
            class: "cw-card cw-media-shell",
            div {
                class: "cw-media-header",
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:8px;min-width:0;",
                    InfoBadge { value: fmt_low.to_ascii_uppercase(), severity: BadgeSeverity::Accent }
                    if let Some(t) = title {
                        span { class: "cw-text-sm cw-text-fg cw-truncate", style: "font-weight:700;", "{t}" }
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0",
                        "{total_lines} lines · {size_lbl}"
                    }
                }
                div {
                    class: "cw-row-wrap",
                    style: "gap:5px;",
                    if !rich_active || is_tabular || is_large_json {
                        div {
                            class: "cw-explorer-search",
                            style: "width:150px;flex:0 1 150px;height:26px;",
                            Icon { name: IconName::Search, size: 12, class: "cw-text-muted cw-shrink-0".to_string() }
                            input {
                                r#type: "text",
                                placeholder: "Find line...",
                                aria_label: "Filter text lines",
                                value: "{q}",
                                oninput: move |evt| filter_q.set(evt.value()),
                            }
                        }
                    }
                    if has_rich_mode {
                        button {
                            r#type: "button",
                            class: if rich_active { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs" },
                            style: "height:26px;padding:0 9px;border-radius:7px;font-weight:600;cursor:pointer;",
                            onclick: move |_| rich_view.set(!rich_view()),
                            "{rich_toggle_label}"
                        }
                    }
                    if !rich_active {
                        button {
                            r#type: "button",
                            class: if show_lines() { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs" },
                            style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                            onclick: move |_| show_lines.set(!show_lines()),
                            "Lines"
                        }
                        button {
                            r#type: "button",
                            class: if wrap_lines() { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs" },
                            style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                            onclick: move |_| wrap_lines.set(!wrap_lines()),
                            "Wrap"
                        }
                    }
                    if is_streamed && on_seek_offset.is_some() {
                        span {
                            class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0",
                            "0x{base_offset:X}"
                        }
                        button {
                            r#type: "button",
                            disabled: base_offset == 0,
                            aria_label: "Previous window",
                            class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                            onclick: move |_| {
                                if let Some(cb) = &on_seek_offset {
                                    cb.call(base_offset.saturating_sub(win_len));
                                }
                            },
                            Icon { name: IconName::ChevronLeft, size: 13 }
                        }
                        button {
                            r#type: "button",
                            disabled: base_offset >= max_seek,
                            aria_label: "Next window",
                            class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                            onclick: move |_| {
                                if let Some(cb) = &on_seek_offset {
                                    cb.call((base_offset + win_len).min(max_seek));
                                }
                            },
                            Icon { name: IconName::ChevronRight, size: 13 }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn-subtle cw-row cw-text-xs",
                        style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;gap:4px;",
                        onclick: move |_| {
                            copied.set(true);
                            let js_str = format!("{copy_buf:?}");
                            let _ = document::eval(&format!(
                                "if (navigator.clipboard && navigator.clipboard.writeText) {{ navigator.clipboard.writeText({js_str}).catch(() => {{}}); }}"
                            ));
                        },
                        Icon { name: if copied() { IconName::Check } else { IconName::Copy }, size: 12 }
                        span { if copied() { "Copied" } else { "Copy" } }
                    }
                }
            }

            if rich_active && is_tabular {
                {
                    let delim = if fmt_low == "tsv" { '\t' } else { ',' };
                    let (headers, rows) = parse_delimited_table(&content, delim);
                    rsx! {
                        div {
                            class: "cw-data-text-scroll",
                            style: "max-height:{safe_h:.0}px;",
                            table {
                                class: "cw-csv-table",
                                thead {
                                    tr {
                                        for (hi, h) in headers.iter().enumerate() {
                                            th { key: "h-{hi}", "{h}" }
                                        }
                                    }
                                }
                                tbody {
                                    for (ri, row) in rows.iter().enumerate() {
                                        if q_low.is_empty() || row.iter().any(|c| c.to_ascii_lowercase().contains(&q_low)) {
                                            tr {
                                                key: "r-{ri}",
                                                for (ci, cell) in row.iter().enumerate() {
                                                    td { key: "c-{ci}", class: "cw-mono cw-text-xs", "{cell}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else if rich_active && is_large_json {
                div {
                    class: "cw-data-text-scroll",
                    style: "max-height:{safe_h:.0}px;",
                    super::large_json::LargeJsonOutlineView {
                        chunk: content,
                        filter_query: q,
                    }
                }
            } else if rich_active && is_json {
                div {
                    class: "cw-data-text-scroll",
                    style: "max-height:{safe_h:.0}px;padding:10px;",
                    super::json_inspector::JsonTreeInspector {
                        title: json_title,
                        json_source: content,
                    }
                }
            } else if rich_active && is_markdown {
                div {
                    class: "cw-data-text-scroll",
                    style: "max-height:{safe_h:.0}px;",
                    {render_markdown_rich(&content)}
                }
            } else {
                div {
                    class: "cw-data-text-scroll cw-mono cw-text-xs",
                    style: "max-height:{safe_h:.0}px;",
                    for (idx, line) in filtered_lines {
                        div {
                            key: "ln-{idx}",
                            class: "cw-data-line",
                            style: if wrap_lines() { "white-space:pre-wrap;word-break:break-word;" } else { "white-space:pre;" },
                            if show_lines() {
                                span { class: "cw-data-lineno cw-tabular", "{idx + 1}" }
                            }
                            span { class: "cw-text-fg", if line.is_empty() { " " } else { "{line}" } }
                        }
                    }
                }
            }
        }
    }
}
