use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HexBookmark {
    pub offset: u64,
    pub preview_byte: u8,
}

/// Identifies common binary & container formats from their leading magic header bytes.
pub fn detect_magic_signature(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("PNG")
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        Some("JPEG")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("GIF")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some("WEBP")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WAVE" {
        Some("WAV")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"AVI " {
        Some("AVI")
    } else if bytes.starts_with(b"%PDF-") {
        Some("PDF")
    } else if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        Some("ZIP/APK")
    } else if bytes.starts_with(b"SQLite format 3\0") {
        Some("SQLite")
    } else if bytes.starts_with(b"\x1A\x45\xDF\xA3") {
        Some("MKV/EBML")
    } else if bytes.len() >= 8 && &bytes[4..8] == b"ftyp" {
        Some("MP4/MOV")
    } else if bytes.starts_with(b"fLaC") {
        Some("FLAC")
    } else if bytes.starts_with(b"OggS") {
        Some("OGG")
    } else if bytes.starts_with(b"ID3") || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0) {
        Some("MP3")
    } else if bytes.starts_with(b"\x1F\x8B") {
        Some("GZIP")
    } else if bytes.starts_with(b"7z\xBC\xAF\x27\x1C") {
        Some("7Z")
    } else if bytes.starts_with(b"Rar!\x1A\x07") {
        Some("RAR")
    } else if bytes.starts_with(b"\0asm") {
        Some("WASM")
    } else if bytes.starts_with(b"\x7FELF") {
        Some("ELF")
    } else if bytes.starts_with(b"MZ") {
        Some("PE/EXE")
    } else if bytes.starts_with(b"\xCA\xFE\xBA\xBE") || bytes.starts_with(b"\xCF\xFA\xED\xFE") {
        Some("Mach-O")
    } else {
        None
    }
}

/// Parses a user search query into raw pattern bytes:
/// - `0x4D5A90` or `hex:4D 5A 90` -> exact hex bytes
/// - Space-separated 2-nibble hex tokens (`4D 5A` or `89 50 4E 47`) -> exact hex bytes
/// - Any other string (`MZ`, `ftyp`, `This program`) -> UTF-8 / ASCII bytes
pub fn parse_hex_or_ascii_pattern(query: &str) -> Vec<u8> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    if let Some(hex_raw) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .or_else(|| trimmed.strip_prefix("hex:"))
        .or_else(|| trimmed.strip_prefix("HEX:"))
    {
        let clean: Vec<char> = hex_raw
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect();
        let mut out = Vec::with_capacity(clean.len() / 2);
        let mut i = 0;
        while i + 1 < clean.len() {
            let pair: String = [clean[i], clean[i + 1]].iter().collect();
            if let Ok(b) = u8::from_str_radix(&pair, 16) {
                out.push(b);
            }
            i += 2;
        }
        return out;
    }

    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() >= 2
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
    {
        return parts
            .iter()
            .filter_map(|p| u8::from_str_radix(p, 16).ok())
            .collect();
    }

    trimmed.as_bytes().to_vec()
}

/// Finds the next occurrence of `needle` inside `haystack` starting at `start_from`,
/// wrapping around to `0` if not found after `start_from`.
pub fn find_pattern_in_slice(haystack: &[u8], needle: &[u8], start_from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let safe_start = start_from.min(haystack.len());
    if safe_start + needle.len() <= haystack.len() {
        if let Some(rel) = haystack[safe_start..]
            .windows(needle.len())
            .position(|w| w == needle)
        {
            return Some(safe_start + rel);
        }
    }
    if safe_start > 0 {
        let wrap_end = (safe_start + needle.len() - 1).min(haystack.len());
        if let Some(rel) = haystack[..wrap_end]
            .windows(needle.len())
            .position(|w| w == needle)
        {
            return Some(rel);
        }
    }
    None
}

/// Computes a per-byte boolean highlight mask and total match count for `slice`.
pub fn compute_match_mask(slice: &[u8], needle: &[u8]) -> (Vec<bool>, usize) {
    let mut mask = vec![false; slice.len()];
    if needle.is_empty() || slice.len() < needle.len() {
        return (mask, 0);
    }
    let mut count = 0_usize;
    let mut i = 0_usize;
    while i + needle.len() <= slice.len() {
        if &slice[i..i + needle.len()] == needle {
            for cell in &mut mask[i..i + needle.len()] {
                *cell = true;
            }
            count += 1;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    (mask, count)
}

/// Compares `slice` byte-by-byte against a pinned `reference` window, returning a
/// per-byte difference mask and total changed byte count.
pub fn compute_diff_mask(slice: &[u8], reference: &[u8]) -> (Vec<bool>, usize) {
    if reference.is_empty() {
        return (vec![false; slice.len()], 0);
    }
    let mut mask = vec![false; slice.len()];
    let mut diffs = 0_usize;
    for (i, &b) in slice.iter().enumerate() {
        if reference.get(i).copied() != Some(b) {
            mask[i] = true;
            diffs += 1;
        }
    }
    (mask, diffs)
}

pub(super) fn render_hex_subbar(
    mut bookmarks: Signal<Vec<HexBookmark>>,
    mut diff_ref: Signal<Option<(u64, Vec<u8>)>>,
    diff_count: usize,
    on_jump: EventHandler<u64>,
) -> Element {
    let bms = bookmarks.read().clone();
    let ref_off = diff_ref.read().as_ref().map(|(off, _)| *off);
    if bms.is_empty() && ref_off.is_none() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "cw-hex-subbar cw-mono",
            if let Some(ro) = ref_off {
                span {
                    class: "cw-hex-bookmark-chip",
                    style: "border-color:rgba(244,63,94,0.48);background:rgba(244,63,94,0.14);",
                    span { "Diff vs 0x{ro:08X} · {diff_count} Δ" }
                    span {
                        role: "button",
                        tabindex: "0",
                        aria_label: "Clear diff snapshot",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            diff_ref.set(None);
                        },
                        Icon { name: IconName::X, size: 11 }
                    }
                }
            }
            for bm in bms {
                {
                    let boff = bm.offset;
                    let bval = bm.preview_byte;
                    rsx! {
                        span {
                            key: "bm-{boff}",
                            class: "cw-hex-bookmark-chip",
                            onclick: move |_| on_jump.call(boff),
                            Icon { name: IconName::Bookmark, size: 11 }
                            span { "0x{boff:06X} ({bval:02X})" }
                            span {
                                role: "button",
                                tabindex: "0",
                                aria_label: "Remove bookmark",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    bookmarks.write().retain(|x| x.offset != boff);
                                },
                                Icon { name: IconName::X, size: 10 }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct HexInspectedValues {
    pub u8_val: u8,
    pub i8_val: i8,
    pub i16_val: Option<i16>,
    pub i32_val: Option<i32>,
    pub i64_val: Option<i64>,
    pub f32_val: Option<f32>,
    pub f64_val: Option<f64>,
    pub utf16_ch: Option<char>,
}

/// Decodes multi-width integer, IEEE-754 float, and UTF-16 values starting at `idx`
/// in either Little-Endian (`big_endian == false`) or Big-Endian (`big_endian == true`).
pub fn inspect_bytes_at(slice: &[u8], idx: usize, big_endian: bool) -> Option<HexInspectedValues> {
    let &u8_val = slice.get(idx)?;
    let i8_val = u8_val as i8;
    let i16_val = slice.get(idx..idx + 2).map(|s| {
        let arr = [s[0], s[1]];
        if big_endian { i16::from_be_bytes(arr) } else { i16::from_le_bytes(arr) }
    });
    let utf16_ch = slice.get(idx..idx + 2).and_then(|s| {
        let code = if big_endian {
            u16::from_be_bytes([s[0], s[1]])
        } else {
            u16::from_le_bytes([s[0], s[1]])
        };
        char::from_u32(code as u32).filter(|c| !c.is_control())
    });
    let (i32_val, f32_val) = match slice.get(idx..idx + 4) {
        Some(s) => {
            let arr = [s[0], s[1], s[2], s[3]];
            if big_endian {
                (Some(i32::from_be_bytes(arr)), Some(f32::from_be_bytes(arr)))
            } else {
                (Some(i32::from_le_bytes(arr)), Some(f32::from_le_bytes(arr)))
            }
        }
        None => (None, None),
    };
    let (i64_val, f64_val) = match slice.get(idx..idx + 8) {
        Some(s) => {
            let arr = [s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]];
            if big_endian {
                (Some(i64::from_be_bytes(arr)), Some(f64::from_be_bytes(arr)))
            } else {
                (Some(i64::from_le_bytes(arr)), Some(f64::from_le_bytes(arr)))
            }
        }
        None => (None, None),
    };
    Some(HexInspectedValues {
        u8_val,
        i8_val,
        i16_val,
        i32_val,
        i64_val,
        f32_val,
        f64_val,
        utf16_ch,
    })
}

fn format_float_compact(val: f64) -> String {
    if !val.is_finite() {
        format!("{val}")
    } else if val == 0.0 || (val.abs() >= 1e-4 && val.abs() < 1e7) {
        format!("{val:.4}")
    } else {
        format!("{val:.3e}")
    }
}

pub(super) fn render_hex_inspector(
    abs_offset: u64,
    inspected: Option<HexInspectedValues>,
    ref_byte: Option<u8>,
    mut big_endian: Signal<bool>,
) -> Element {
    let Some(v) = inspected else {
        return rsx! {};
    };
    let is_be = big_endian();
    let end_lbl = if is_be { "BE" } else { "LE" };

    rsx! {
        div {
            class: "cw-hex-inspector cw-mono cw-text-xs",
            button {
                r#type: "button",
                title: "Toggle Little-Endian / Big-Endian",
                class: if is_be { "cw-btn-accent cw-mono" } else { "cw-btn-subtle cw-mono" },
                style: "height:20px;padding:0 6px;border-radius:5px;font-size:10.5px;font-weight:700;cursor:pointer;",
                onclick: move |_| big_endian.set(!big_endian()),
                "{end_lbl}"
            }
            span { "0x{abs_offset:X}" }
            span { "U8: {v.u8_val} ({v.i8_val:+})" }
            span { "Bin: {v.u8_val:08b}" }
            if let Some(v16) = v.i16_val {
                span { "I16: {v16}" }
            }
            if let Some(v32) = v.i32_val {
                span { "I32: {v32}" }
            }
            if let Some(v64) = v.i64_val {
                span { "I64: {v64}" }
            }
            if let Some(vf32) = v.f32_val {
                span { "F32: {format_float_compact(vf32 as f64)}" }
            }
            if let Some(vf64) = v.f64_val {
                span { "F64: {format_float_compact(vf64)}" }
            }
            if let Some(ch16) = v.utf16_ch {
                span { "UTF16: '{ch16}'" }
            }
            if let Some(rb) = ref_byte {
                span { class: "cw-text-accent", "Ref: 0x{rb:02X}" }
            }
        }
    }
}
