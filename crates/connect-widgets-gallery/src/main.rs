use connect_widgets::{ConnectThemeProvider, Icon, IconName, CONNECT_WIDGETS_VERSION};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        ConnectThemeProvider {
            div {
                class: "cw-ambient-canvas cw-shell",
                div {
                    class: "cw-main-scroll",
                    div {
                        class: "cw-panel",
                        style: "padding: 24px; border-radius: 24px;",
                        div {
                            class: "cw-row",
                            Icon { name: IconName::Sparkles, size: 18 }
                            span { "ConnectWidgets v{CONNECT_WIDGETS_VERSION}" }
                        }
                    }
                }
            }
        }
    }
}
