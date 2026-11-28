use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

pub fn parse_hex_offset_input(input: &str) -> Option<u64> {
    let clean: String = input
        .trim()
        .chars()
        .filter(|c| *c != '_' && *c != ' ')
        .collect();
    if clean.is_empty() {
        return None;
    }
    if let Some(hex) = clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = clean.strip_suffix('h').or_else(|| clean.strip_suffix('H')) {
        u64::from_str_radix(hex, 16).ok()
    } else if clean.chars().any(|c| matches!(c, 'a'..='f' | 'A'..='F')) {
        u64::from_str_radix(&clean, 16).ok()
    } else {
        clean.parse::<u64>().ok()
    }
}

pub fn format_hex_offset(offset: u64, total_size: u64) -> String {
    if total_size > 0xFFFF_FFFF || offset > 0xFFFF_FFFF {
        format!("{offset:010X}")
    } else {
        format!("{offset:08X}")
    }
}

pub const fn decode_ascii_byte(b: u8) -> char {
    if b >= 0x20 && b <= 0x7E {
        b as char
    } else {
        '.'
    }
}

fn format_total_bytes(bytes: u64) -> String {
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

#[component]
pub fn HexViewer(
    bytes: Vec<u8>,
    #[props(default = 0)] base_offset: u64,
    #[props(default = 0)] total_size: u64,
    #[props(default)] title: Option<String>,
    #[props(default = 4096)] page_size: usize,
    #[props(default = 340.0)] max_height_px: f64,
    #[props(default)] on_seek_offset: Option<EventHandler<u64>>,
) -> Element {
    let mut cols_8 = use_signal(|| false);
    let mut local_offset = use_signal(|| 0_u64);
    let mut active_idx = use_signal(|| 0_usize);
    let mut jump_input = use_signal(String::new);
    let mut copied = use_signal(|| false);

    let cols: usize = if cols_8() { 8 } else { 16 };
    let win_cap = page_size.clamp(256, 16_384);
    let external_stream = on_seek_offset.is_some();

    let effective_total = if total_size > 0 {
        total_size
    } else {
        bytes.len() as u64
    };

    let (eff_base, slice): (u64, &[u8]) = if external_stream {
        let len = bytes.len().min(win_cap);
        (base_offset, &bytes[..len])
    } else {
        let lo = (local_offset() as usize).min(bytes.len().saturating_sub(1));
        let hi = (lo + win_cap).min(bytes.len());
        if bytes.is_empty() {
            (0, &[])
        } else {
            (lo as u64, &bytes[lo..hi])
        }
    };

    let mut emit_seek = move |target: u64| {
        let max_off = effective_total.saturating_sub(cols as u64);
        let aligned = (target.min(max_off) / cols as u64) * cols as u64;
        active_idx.set(0);
        if let Some(cb) = &on_seek_offset {
            cb.call(aligned);
        } else {
            local_offset.set(aligned);
        }
    };

    let sel_i = active_idx().min(slice.len().saturating_sub(1));
    let sel_byte = slice.get(sel_i).copied();
    let sel_abs_offset = eff_base + sel_i as u64;
    let sel_i32_le = if sel_i + 4 <= slice.len() {
        let mut arr = [0_u8; 4];
        arr.copy_from_slice(&slice[sel_i..sel_i + 4]);
        Some(i32::from_le_bytes(arr))
    } else {
        None
    };

    let safe_h = max_height_px.max(180.0);
    let max_seek = effective_total.saturating_sub(win_cap as u64);
    let can_prev = eff_base > 0;
    let can_next = eff_base + (slice.len() as u64) < effective_total;

    let copy_hex: String = slice
        .iter()
        .take(512)
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ");

    let row_count = slice.len().div_ceil(cols);

    rsx! {
        div {
            class: "cw-card cw-media-shell",
            div {
                class: "cw-media-header",
                div {
                    class: "cw-row cw-truncate",
                    style: "gap:8px;min-width:0;",
                    InfoBadge { value: "HEX".to_string(), severity: BadgeSeverity::Caution }
                    if let Some(t) = title {
                        span { class: "cw-text-sm cw-text-fg cw-truncate", style: "font-weight:700;", "{t}" }
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0",
                        "0x{format_hex_offset(eff_base, effective_total)} · {format_total_bytes(effective_total)}"
                    }
                }

                div {
                    class: "cw-row-wrap",
                    style: "gap:5px;",
                    div {
                        class: "cw-explorer-search",
                        style: "width:128px;flex:0 1 128px;height:26px;",
                        input {
                            r#type: "text",
                            placeholder: "0xOffset...",
                            aria_label: "Jump to hex offset",
                            class: "cw-mono",
                            value: "{jump_input}",
                            oninput: move |evt| jump_input.set(evt.value()),
                            onkeydown: move |evt| {
                                if evt.key() == Key::Enter {
                                    if let Some(off) = parse_hex_offset_input(&jump_input()) {
                                        emit_seek(off);
                                    }
                                }
                            },
                        }
                    }
                    button {
                        r#type: "button",
                        disabled: !can_prev,
                        aria_label: "Previous window",
                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                        onclick: move |_| emit_seek(eff_base.saturating_sub(win_cap as u64)),
                        Icon { name: IconName::ChevronLeft, size: 13 }
                    }
                    button {
                        r#type: "button",
                        disabled: !can_next,
                        aria_label: "Next window",
                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                        onclick: move |_| emit_seek(eff_base.saturating_add(win_cap as u64)),
                        Icon { name: IconName::ChevronRight, size: 13 }
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn-subtle cw-mono cw-text-xs",
                        style: "height:26px;padding:0 8px;border-radius:7px;font-weight:700;cursor:pointer;",
                        onclick: move |_| cols_8.set(!cols_8()),
                        if cols_8() { "8B" } else { "16B" }
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn-subtle cw-row cw-text-xs",
                        style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;gap:4px;",
                        onclick: move |_| {
                            copied.set(true);
                            let js_str = format!("{copy_hex:?}");
                            let _ = document::eval(&format!(
                                "if (navigator.clipboard) {{ navigator.clipboard.writeText({js_str}).catch(() => {{}}); }}"
                            ));
                        },
                        Icon { name: if copied() { IconName::Check } else { IconName::Copy }, size: 12 }
                        span { if copied() { "Copied" } else { "Copy" } }
                    }
                }
            }

            if effective_total > win_cap as u64 {
                div {
                    class: "cw-row",
                    style: "padding:6px 14px;gap:10px;border-bottom:1px solid var(--cw-border);background:var(--cw-bg-subtle);",
                    span { class: "cw-mono cw-text-xs cw-text-muted cw-shrink-0", "Seek" }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "{max_seek}",
                        step: "{cols}",
                        value: "{eff_base.min(max_seek)}",
                        aria_label: "File byte offset scrubber",
                        class: "cw-range cw-flex-1",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<u64>() {
                                emit_seek(v);
                            }
                        },
                    }
                    span {
                        class: "cw-mono cw-text-xs cw-tabular cw-text-accent cw-shrink-0",
                        "{((eff_base as f64 / effective_total.max(1) as f64) * 100.0):.1}%"
                    }
                }
            }

            div {
                class: "cw-hex-scroll cw-mono",
                style: "max-height:{safe_h:.0}px;",
                div {
                    class: "cw-hex-header-row",
                    span { class: "cw-hex-offset-col", "Offset(h)" }
                    span {
                        class: "cw-hex-bytes-col",
                        for c in 0..cols {
                            span {
                                key: "hc-{c}",
                                class: if c == 8 { "cw-hex-cell cw-hex-gap" } else { "cw-hex-cell" },
                                "{c:02X}"
                            }
                        }
                    }
                    span { class: "cw-hex-ascii-col", "Decoded text" }
                }

                if slice.is_empty() {
                    div {
                        class: "cw-text-xs cw-text-muted",
                        style: "padding:16px;text-align:center;",
                        "Empty byte stream (0 bytes)"
                    }
                } else {
                    for r in 0..row_count {
                        {
                            let row_start = r * cols;
                            let row_end = (row_start + cols).min(slice.len());
                            let row_bytes = &slice[row_start..row_end];
                            let row_off = eff_base + row_start as u64;
                            rsx! {
                                div {
                                    key: "hr-{row_off}",
                                    class: "cw-hex-row",
                                    span {
                                        class: "cw-hex-offset-col",
                                        "{format_hex_offset(row_off, effective_total)}"
                                    }
                                    span {
                                        class: "cw-hex-bytes-col",
                                        for c in 0..cols {
                                            if let Some(&b) = row_bytes.get(c) {
                                                {
                                                    let idx = row_start + c;
                                                    let is_sel = idx == sel_i;
                                                    let gap_cls = if c == 8 { " cw-hex-gap" } else { "" };
                                                    let tone_cls = if b == 0 {
                                                        "cw-hex-zero"
                                                    } else if (0x20..=0x7E).contains(&b) {
                                                        "cw-hex-print"
                                                    } else {
                                                        "cw-hex-high"
                                                    };
                                                    rsx! {
                                                        span {
                                                            key: "hb-{c}",
                                                            "data-selected": "{is_sel}",
                                                            class: "cw-hex-cell {tone_cls}{gap_cls}",
                                                            onclick: move |_| active_idx.set(idx),
                                                            "{b:02X}"
                                                        }
                                                    }
                                                }
                                            } else {
                                                span {
                                                    key: "hp-{c}",
                                                    class: if c == 8 { "cw-hex-cell cw-hex-gap" } else { "cw-hex-cell" },
                                                    "  "
                                                }
                                            }
                                        }
                                    }
                                    span {
                                        class: "cw-hex-ascii-col",
                                        for (c, &b) in row_bytes.iter().enumerate() {
                                            {
                                                let idx = row_start + c;
                                                let is_sel = idx == sel_i;
                                                let ch = decode_ascii_byte(b);
                                                rsx! {
                                                    span {
                                                        key: "ha-{c}",
                                                        "data-selected": "{is_sel}",
                                                        class: if b == 0 { "cw-hex-ascii-ch cw-hex-zero" } else { "cw-hex-ascii-ch" },
                                                        onclick: move |_| active_idx.set(idx),
                                                        "{ch}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(b) = sel_byte {
                div {
                    class: "cw-hex-inspector cw-mono cw-text-xs",
                    span { "Offset: 0x{sel_abs_offset:X} ({sel_abs_offset})" }
                    span { "Hex: 0x{b:02X}" }
                    span { "UInt8: {b}" }
                    span { "Bin: {b:08b}" }
                    if let Some(v32) = sel_i32_le {
                        span { "Int32 LE: {v32}" }
                    }
                }
            }
        }
    }
}
