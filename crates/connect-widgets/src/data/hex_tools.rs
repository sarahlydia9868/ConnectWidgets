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
