use connect_widgets::{CommandTerminal, EnvVarEditor, EnvVarRow};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn TerminalEnvDemoSection() -> Element {
    let mut env_rows = use_signal(|| {
        vec![
            EnvVarRow::new("CW_RENDER_BACKEND", "wgpu-dx12", false),
            EnvVarRow::new("CW_SURFACE_BLUR_PX", "22", false),
            EnvVarRow::new("CW_SIGNING_SECRET", "sk_live_98f3a21c7e", true),
        ]
    });
    let mut last_cmd = use_signal(|| "stats".to_string());

    let footer_note = format!("Last command: {}", last_cmd());

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "CommandTerminal & EnvVarEditor".to_string(),
            code: "CommandTerminal { title: \"Console\".into(), on_command: move |cmd| {} }\nEnvVarEditor { rows: vars(), on_change: move |next| vars.set(next) }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                div {
                    class: "cw-stack-xs",
                    CommandTerminal {
                        title: "Console REPL".to_string(),
                        on_command: move |cmd| last_cmd.set(cmd),
                    }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{footer_note}" }
                }
                EnvVarEditor {
                    title: "Environment (.env)".to_string(),
                    rows: env_rows(),
                    on_change: move |next| env_rows.set(next),
                }
            }
        }
    }
}
