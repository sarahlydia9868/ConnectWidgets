use std::rc::Rc;

use dioxus::prelude::*;

use crate::feedback::StatusSeverity;
use crate::icons::{Icon, IconName};

/// Computes `(start_idx, end_idx, top_spacer_px, bottom_spacer_px)` for a fixed-height
/// virtualized scroll list so 10,000+ rows render at 60fps.
pub fn compute_virtual_window(
    scroll_top: f64,
    viewport_h: f64,
    row_h: f64,
    total_rows: usize,
    overscan: usize,
) -> (usize, usize, f64, f64) {
    if total_rows == 0 {
        return (0, 0, 0.0, 0.0);
    }
    let rh = row_h.max(16.0);
    let vh = viewport_h.max(rh);
    let raw_start = (scroll_top.max(0.0) / rh).floor() as usize;
    let visible_count = (vh / rh).ceil() as usize;
    let start = raw_start.saturating_sub(overscan).min(total_rows);
    let end = (raw_start + visible_count + overscan).min(total_rows);
    let top_px = start as f64 * rh;
    let bottom_px = total_rows.saturating_sub(end) as f64 * rh;
    (start, end, top_px, bottom_px)
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VirtualLogEntry {
    pub seq: usize,
    pub timestamp: String,
    pub severity: StatusSeverity,
    pub subsystem: String,
    pub message: String,
}

impl VirtualLogEntry {
    pub fn new(
        seq: usize,
        timestamp: impl Into<String>,
        severity: StatusSeverity,
        subsystem: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            seq,
            timestamp: timestamp.into(),
            severity,
            subsystem: subsystem.into(),
            message: message.into(),
        }
    }
}

#[component]
pub fn VirtualScrollList(
    items: Vec<String>,
    #[props(default = 30.0)] row_height_px: f64,
    #[props(default = 220.0)] viewport_height_px: f64,
) -> Element {
    let mut vp_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut scroll_top = use_signal(|| 0.0_f64);
    let total = items.len();
    let (start, end, top_px, bottom_px) =
        compute_virtual_window(scroll_top(), viewport_height_px, row_height_px, total, 4);
    let slice = &items[start..end];

    rsx! {
        div {
            aria_label: "Virtualized scroll list",
            class: "cw-virtual-viewport cw-mono",
            style: "height:{viewport_height_px:.0}px;",
            onmounted: move |evt| vp_el.set(Some(evt.data())),
            onscroll: move |_| {
                spawn(async move {
                    if let Some(el) = vp_el() {
                        if let Ok(off) = el.get_scroll_offset().await {
                            scroll_top.set(off.y);
                        }
                    }
                });
            },
            div { style: "height:{top_px:.1}px;" }
            for (offset, line) in slice.iter().enumerate() {
                {
                    let row_num = start + offset;
                    rsx! {
                        div {
                            key: "vr-{row_num}",
                            class: "cw-virtual-row",
                            style: "height:{row_height_px:.0}px;",
                            span { class: "cw-text-subtle", "#{row_num}" }
                            span { class: "cw-text-fg cw-truncate", "{line}" }
                        }
                    }
                }
            }
            div { style: "height:{bottom_px:.1}px;" }
        }
    }
}

#[component]
pub fn LogConsoleViewer(
    entries: Vec<VirtualLogEntry>,
    #[props(default = 250.0)] viewport_height_px: f64,
) -> Element {
    let mut query = use_signal(String::new);
    let mut sev_filter: Signal<Option<StatusSeverity>> = use_signal(|| None);
    let mut log_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut scroll_top = use_signal(|| 0.0_f64);

    let q_low = query().trim().to_ascii_lowercase();
    let active_sev = sev_filter();

    let filtered: Vec<&VirtualLogEntry> = entries
        .iter()
        .filter(|e| {
            let ok_sev = active_sev.map(|s| s == e.severity).unwrap_or(true);
            let ok_q = q_low.is_empty()
                || e.message.to_ascii_lowercase().contains(&q_low)
                || e.subsystem.to_ascii_lowercase().contains(&q_low);
            ok_sev && ok_q
        })
        .collect();

    let row_h = 28.0;
    let total = filtered.len();
    let (start, end, top_px, bottom_px) =
        compute_virtual_window(scroll_top(), viewport_height_px, row_h, total, 5);
    let visible = &filtered[start..end];

    rsx! {
        div {
            class: "cw-log-console",
            div {
                class: "cw-log-toolbar cw-row-between",
                div {
                    class: "cw-row-wrap",
                    style: "gap:6px;",
                    for (opt, lbl) in [
                        (None, "All"),
                        (Some(StatusSeverity::Informational), "Info"),
                        (Some(StatusSeverity::Warning), "Warn"),
                        (Some(StatusSeverity::Error), "Error"),
                    ] {
                        button {
                            key: "{lbl}",
                            r#type: "button",
                            class: if active_sev == opt {
                                "cw-btn-accent cw-mono cw-text-xs"
                            } else {
                                "cw-btn-standard cw-mono cw-text-xs"
                            },
                            style: "height:26px;padding:0 9px;border-radius:8px;font-size:11px;font-weight:700;cursor:pointer;",
                            onclick: move |_| {
                                sev_filter.set(opt);
                                scroll_top.set(0.0);
                            },
                            "{lbl}"
                        }
                    }
                }

                div {
                    class: "cw-row",
                    style: "gap:8px;",
                    div {
                        class: "cw-input-surface cw-row",
                        style: "height:28px;padding:0 9px;border-radius:8px;gap:6px;width:190px;",
                        Icon { name: IconName::Search, size: 13, class: "cw-text-muted".to_string() }
                        input {
                            r#type: "text",
                            aria_label: "Filter virtual console logs",
                            placeholder: "Filter 10k+ logs...",
                            value: "{query()}",
                            class: "cw-input-bare cw-text-xs",
                            oninput: move |evt| {
                                query.set(evt.value());
                                scroll_top.set(0.0);
                            },
                        }
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-text-muted",
                        "{total} rows"
                    }
                }
            }

            div {
                aria_label: "Virtualized log console output",
                class: "cw-virtual-viewport cw-mono",
                style: "height:{viewport_height_px:.0}px;",
                onmounted: move |evt| log_el.set(Some(evt.data())),
                onscroll: move |_| {
                    spawn(async move {
                        if let Some(el) = log_el() {
                            if let Ok(off) = el.get_scroll_offset().await {
                                scroll_top.set(off.y);
                            }
                        }
                    });
                },
                div { style: "height:{top_px:.1}px;" }
                for entry in visible.iter() {
                    {
                        let (sev_lbl, sev_color) = match entry.severity {
                            StatusSeverity::Informational => ("INFO", "#38bdf8"),
                            StatusSeverity::Success => ("OK  ", "#34d399"),
                            StatusSeverity::Warning => ("WARN", "#fbbf24"),
                            StatusSeverity::Error => ("ERR ", "#fb7185"),
                        };
                        rsx! {
                            div {
                                key: "log-{entry.seq}",
                                class: "cw-virtual-row",
                                style: "height:{row_h:.0}px;",
                                span { class: "cw-text-subtle", style: "min-width:58px;", "{entry.timestamp}" }
                                span { style: "color:{sev_color};font-weight:700;min-width:36px;", "{sev_lbl}" }
                                span { class: "cw-text-accent", style: "min-width:72px;", "[{entry.subsystem}]" }
                                span { class: "cw-text-fg cw-truncate", "{entry.message}" }
                            }
                        }
                    }
                }
                div { style: "height:{bottom_px:.1}px;" }
            }
        }
    }
}
