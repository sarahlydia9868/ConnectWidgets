use super::palette::{normalize_hex_with_fallback, ThemeMode};

/// Parses a 6-digit `RRGGBB` or 8-digit Android `AARRGGBB` hex token into `#rrggbb`.
pub fn parse_android_hex_token(token: &str) -> Option<String> {
    let clean = token.trim().trim_start_matches('#').trim_start_matches("0x").trim_start_matches("0X");
    if clean.len() == 6 && clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(format!("#{}", clean.to_ascii_lowercase()));
    }
    if clean.len() == 8 && clean.chars().all(|c| c.is_ascii_hexdigit()) {
        let alpha = u8::from_str_radix(&clean[0..2], 16).ok()?;
        if alpha == 0 {
            return None;
        }
        return Some(format!("#{}", clean[2..8].to_ascii_lowercase()));
    }
    None
}

fn extract_json_string_field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon = after_key.find(':')?;
    let rest = after_key[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end_quote = rest.find('"')?;
    Some(&rest[..end_quote])
}

/// Extracts the Material You / Monet accent or seed hex color from Android's
/// `theme_customization_overlay_packages` JSON payload.
pub fn parse_android_overlay_accent_hex(raw_json: &str) -> Option<String> {
    let trimmed = raw_json.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return None;
    }
    let unescaped = trimmed.replace("\\\"", "\"");
    for key in [
        "android.theme.customization.accent_color",
        "android.theme.customization.system_palette",
    ] {
        if let Some(val) = extract_json_string_field(&unescaped, key) {
            if let Some(hex) = parse_android_hex_token(val) {
                return Some(hex);
            }
        }
    }
    None
}

/// Parses a CSS color string (`#rrggbb`, `#rgb`, `rgb(r, g, b)`, or `rgba(r, g, b, a)`)
/// returned by `getComputedStyle` into normalized `#rrggbb`.
pub fn parse_css_color_to_hex(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("transparent") || s.eq_ignore_ascii_case("auto") {
        return None;
    }
    if let Some(hex_body) = s.strip_prefix('#') {
        if hex_body.len() == 6 && hex_body.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("#{}", hex_body.to_ascii_lowercase()));
        }
        if hex_body.len() == 3 && hex_body.chars().all(|c| c.is_ascii_hexdigit()) {
            let mut out = String::with_capacity(7);
            out.push('#');
            for ch in hex_body.chars() {
                let low = ch.to_ascii_lowercase();
                out.push(low);
                out.push(low);
            }
            return Some(out);
        }
        return None;
    }

    let inner = s
        .strip_prefix("rgba(")
        .or_else(|| s.strip_prefix("rgb("))
        .and_then(|v| v.strip_suffix(')'))?;
    let parts: Vec<&str> = inner
        .split(|c: char| c == ',' || c == '/' || c.is_ascii_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() < 3 {
        return None;
    }
    let r = parts[0].parse::<f32>().ok()?.round().clamp(0.0, 255.0) as u8;
    let g = parts[1].parse::<f32>().ok()?.round().clamp(0.0, 255.0) as u8;
    let b = parts[2].parse::<f32>().ok()?.round().clamp(0.0, 255.0) as u8;
    if parts.len() >= 4 {
        let alpha_str = parts[3].trim_end_matches('%');
        if let Ok(a) = alpha_str.parse::<f32>() {
            if a <= 0.001 {
                return None;
            }
        }
    }
    if r == 0 && g == 0 && b == 0 {
        return None;
    }
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

#[cfg(target_os = "windows")]
fn detect_os_native_accent_hex() -> Option<String> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};

    let settings = UISettings::new().ok()?;
    let color = settings.GetColorValue(UIColorType::Accent).ok()?;
    if color.A == 0 && color.R == 0 && color.G == 0 && color.B == 0 {
        return None;
    }
    Some(format!("#{:02x}{:02x}{:02x}", color.R, color.G, color.B))
}

#[cfg(target_os = "android")]
fn detect_os_native_accent_hex() -> Option<String> {
    let output = std::process::Command::new("settings")
        .args(["get", "secure", "theme_customization_overlay_packages"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    parse_android_overlay_accent_hex(&text)
}

#[cfg(not(any(target_os = "windows", target_os = "android")))]
fn detect_os_native_accent_hex() -> Option<String> {
    None
}

/// Queries the current host operating system accent color synchronously when available
/// (`CW_SYSTEM_ACCENT_HEX` override -> Windows WinRT `UISettings` -> Android Monet overlay).
pub fn detect_system_accent_hex() -> Option<String> {
    if let Ok(env_hex) = std::env::var("CW_SYSTEM_ACCENT_HEX") {
        let norm = normalize_hex_with_fallback(&env_hex, "");
        if !norm.is_empty() {
            return Some(norm);
        }
    }
    detect_os_native_accent_hex()
}

#[cfg(target_os = "windows")]
fn detect_os_native_theme_mode() -> Option<ThemeMode> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};

    let settings = UISettings::new().ok()?;
    let bg = settings.GetColorValue(UIColorType::Background).ok()?;
    let luma = 5 * u32::from(bg.G) + 2 * u32::from(bg.R) + u32::from(bg.B);
    Some(if luma > 1024 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    })
}

#[cfg(target_os = "android")]
fn detect_os_native_theme_mode() -> Option<ThemeMode> {
    let output = std::process::Command::new("settings")
        .args(["get", "secure", "ui_night_mode"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    match String::from_utf8(output.stdout).ok()?.trim() {
        "1" => Some(ThemeMode::Light),
        "2" => Some(ThemeMode::Dark),
        _ => None,
    }
}

#[cfg(not(any(target_os = "windows", target_os = "android")))]
fn detect_os_native_theme_mode() -> Option<ThemeMode> {
    None
}

/// Queries the host OS dark/light surface preference when available
/// (`CW_SYSTEM_THEME_MODE` -> Windows WinRT `UISettings` -> Android `ui_night_mode`).
pub fn detect_system_theme_mode() -> Option<ThemeMode> {
    if let Ok(env_mode) = std::env::var("CW_SYSTEM_THEME_MODE") {
        match env_mode.trim().to_ascii_lowercase().as_str() {
            "light" => return Some(ThemeMode::Light),
            "dark" => return Some(ThemeMode::Dark),
            _ => {}
        }
    }
    detect_os_native_theme_mode()
}
