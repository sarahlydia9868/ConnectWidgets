use connect_widgets::{DiffViewMode, DiffViewer, MarkdownPreview, SyntaxCodeEditor, TextArea};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn TextStudioDemoSection() -> Element {
    let mut shader_src = use_signal(|| {
        "// Frosted Liquid Glass WGSL / Rust Pass\npub struct GlassUniforms {\n    pub blur_px: f32,\n    pub tint_hex: &'static str,\n}\n\npub fn build_pass() -> GlassUniforms {\n    let caption = \"Liquid Glass v0.42\";\n    let _ = format!(\"{caption}\");\n    GlassUniforms { blur_px: 22.0, tint_hex: \"#38bdf8\" }\n}"
            .to_string()
    });
    let mut md_source = use_signal(|| {
        "# Liquid Glass Release Notes\n\
         > [!NOTE] Zero external JS/CSS bundlers required.\n\n\
         ## Key Highlights\n\
         - **Refractive Surfaces**: Adaptive blur & `--cw-on-accent` contrast guard\n\
         - *Cross-Platform*: Desktop, WebAssembly, Android & iOS\n\n\
         ```rust\n\
         ConnectThemeProvider { default_auto_accent: true, App {} }\n\
         ```"
        .to_string()
    });

    let before_code = "pub struct WindowConfig {\n    pub width: u32,\n    pub height: u32,\n    pub opaque: bool,\n}"
        .to_string();
    let after_code = "pub struct WindowConfig {\n    pub width: u32,\n    pub height: u32,\n    pub translucent_glass: bool,\n    pub aero_snap: bool,\n}"
        .to_string();

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "MarkdownPreview (Live Zero-Dependency GFM Renderer)".to_string(),
            description: "Edit Markdown on the left to preview headings, inline bold/italic/code spans, callout alerts, lists, and fenced code blocks live.".to_string(),
            code: "MarkdownPreview { markdown: md_source() }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                TextArea {
                    label: Some("Markdown Source".to_string()),
                    value: md_source(),
                    on_change: move |v| md_source.set(v),
                }
                MarkdownPreview {
                    markdown: md_source(),
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "DiffViewer (Pure-Rust LCS Unified & Side-by-Side Diff)".to_string(),
            description: "Computes exact Longest Common Subsequence line diffs in Rust with dual line numbers, addition/deletion counters, and instant Unified / Split toggle.".to_string(),
            code: "DiffViewer {\n    title: Some(\"crates/connect-widgets/src/window.rs\".into()),\n    before: old_src,\n    after: new_src,\n    default_mode: DiffViewMode::Unified,\n}".to_string(),
            DiffViewer {
                title: Some("crates/connect-widgets/src/window.rs".to_string()),
                before: before_code,
                after: after_code,
                default_mode: DiffViewMode::Unified,
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "SyntaxCodeEditor (Rust/WGSL Tokenizer & Clickable Minimap)".to_string(),
            description: "Zero-dependency syntax highlighting for keywords, PascalCase types, macros, strings, numbers, and comments with an interactive line minimap and live Edit Source mode.".to_string(),
            code: "SyntaxCodeEditor {\n    filename: \"glass_pass.rs\".into(),\n    code: shader_src(),\n    on_change: Some(EventHandler::new(move |next| shader_src.set(next))),\n}".to_string(),
            SyntaxCodeEditor {
                filename: "glass_pass.rs".to_string(),
                language: "Rust".to_string(),
                code: shader_src(),
                on_change: Some(EventHandler::new(move |next| shader_src.set(next))),
            }
        }
    }
}
