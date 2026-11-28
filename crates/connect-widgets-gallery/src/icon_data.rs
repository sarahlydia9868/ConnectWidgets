const PNG_BYTES: &[u8] = include_bytes!("../assets/app_icon.png");

#[cfg(feature = "desktop")]
const RGBA_128: &[u8] = include_bytes!("../assets/app_icon_128.rgba");

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn app_icon_data_uri() -> String {
    let mut out = String::with_capacity(24 + (PNG_BYTES.len() + 2) / 3 * 4);
    out.push_str("data:image/png;base64,");
    for chunk in PNG_BYTES.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(feature = "desktop")]
pub fn load_desktop_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    dioxus::desktop::tao::window::Icon::from_rgba(RGBA_128.to_vec(), 128, 128).ok()
}
