use connect_widgets::{CodeBlock, DiffViewMode, DiffViewer, MarkdownPreview, SyntaxCodeEditor, TextArea};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn CodeViewsSection() -> Element {
    let mut shader_src = use_signal(|| {
        "// Surface Shader Uniforms\npub struct SurfaceUniforms {\n    pub blur_px: f32,\n    pub tint_hex: &'static str,\n}\n\npub fn build_pass() -> SurfaceUniforms {\n    let caption = \"ConnectWidgets v0.49\";\n    let _ = format!(\"{caption}\");\n    SurfaceUniforms { blur_px: 22.0, tint_hex: \"#38bdf8\" }\n}"
            .to_string()
    });
    let mut md_source = use_signal(|| {
        "# Release Notes\n\
         > [!NOTE] Zero external JS/CSS bundlers required.\n\n\
         ## Highlights\n\
         - **Adaptive Theme**: Automatic `--cw-on-accent` contrast guard\n\
         - *Cross-Platform*: Desktop, WebAssembly, Android & iOS\n\n\
         ```rust\n\
         ConnectThemeProvider { default_auto_accent: true, App {} }\n\
         ```"
        .to_string()
    });

    let before_code = "pub struct WindowConfig {\n    pub width: u32,\n    pub height: u32,\n    pub resizable: bool,\n}"
        .to_string();
    let after_code = "pub struct WindowConfig {\n    pub width: u32,\n    pub height: u32,\n    pub resizable: bool,\n    pub snap_to_edges: bool,\n}"
        .to_string();

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "SyntaxCodeEditor & CodeBlock".to_string(),
            code: "SyntaxCodeEditor {\n    filename: \"surface_pass.rs\".into(),\n    code: shader_src(),\n    on_change: Some(EventHandler::new(move |next| shader_src.set(next))),\n}".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                SyntaxCodeEditor {
                    filename: "surface_pass.rs".to_string(),
                    language: "Rust".to_string(),
                    code: shader_src(),
                    on_change: Some(EventHandler::new(move |next| shader_src.set(next))),
                }
                CodeBlock {
                    language: "toml".to_string(),
                    code: "connect-widgets = { version = \"0.49\", features = [\"desktop\"] }".to_string(),
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "DiffViewer".to_string(),
            code: "DiffViewer {\n    title: Some(\"crates/connect-widgets/src/windows/mod.rs\".into()),\n    before: old_src,\n    after: new_src,\n    default_mode: DiffViewMode::Unified,\n}".to_string(),
            DiffViewer {
                title: Some("crates/connect-widgets/src/windows/mod.rs".to_string()),
                before: before_code,
                after: after_code,
                default_mode: DiffViewMode::Unified,
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "MarkdownPreview".to_string(),
            code: "MarkdownPreview { markdown: md_source() }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                TextArea {
                    label: Some("Markdown".to_string()),
                    value: md_source(),
                    on_change: move |v| md_source.set(v),
                }
                MarkdownPreview {
                    markdown: md_source(),
                }
            }
        }
    }
}
