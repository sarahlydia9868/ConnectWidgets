use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
#[cfg(any(feature = "desktop", test))]
use connect_widgets::{Icon, IconName};
#[cfg(feature = "desktop")]
use connect_widgets::{load_window_state, save_window_state, PersistedWindowState};

pub const GALLERY_STORAGE_KEY: &str = "connect-widgets-gallery";

#[cfg(feature = "desktop")]
fn desktop_ctx() -> Option<dioxus::desktop::DesktopContext> {
    try_consume_context::<dioxus::desktop::DesktopContext>()
}

#[cfg(feature = "desktop")]
pub fn persist_live_window(ctx: &dioxus::desktop::DesktopContext) {
    if cfg!(test) {
        return;
    }
    let scale = ctx.window.scale_factor().max(1.0);
    let inner = ctx.window.inner_size();
    let (x, y) = match ctx.window.outer_position() {
        Ok(pos) => (Some(pos.x), Some(pos.y)),
        Err(_) => (None, None),
    };
    let prev = load_window_state(GALLERY_STORAGE_KEY).unwrap_or_default();
    let maxed = ctx.window.is_maximized();
    let (width, height) = if maxed {
        (prev.width, prev.height)
    } else {
        (inner.width as f64 / scale, inner.height as f64 / scale)
    };
    save_window_state(
        GALLERY_STORAGE_KEY,
        &PersistedWindowState {
            width,
            height,
            x: if maxed { prev.x } else { x },
            y: if maxed { prev.y } else { y },
            maximized: maxed,
        },
    );
}

#[cfg(feature = "desktop")]
pub fn start_header_drag(evt: &MouseEvent, mut max_sig: Signal<bool>) {
    if evt.data().trigger_button() != Some(MouseButton::Primary) {
        return;
    }
    if let Some(desktop) = desktop_ctx() {
        let live_max = desktop.window.is_maximized();
        if *max_sig.peek() != live_max {
            max_sig.set(live_max);
        }
        if live_max {
            return;
        }
        desktop.drag();
    }
}

#[cfg(not(feature = "desktop"))]
pub fn start_header_drag(_evt: &MouseEvent, max_sig: Signal<bool>) {
    let _ = (MouseButton::Primary, max_sig);
}

#[cfg(feature = "desktop")]
pub fn toggle_header_maximize(mut max_sig: Signal<bool>) {
    if let Some(desktop) = desktop_ctx() {
        let next = !desktop.window.is_maximized();
        if next {
            persist_live_window(&desktop);
        }
        desktop.window.set_maximized(next);
        max_sig.set(next);
        persist_live_window(&desktop);
    }
}

#[cfg(not(feature = "desktop"))]
pub fn toggle_header_maximize(mut max_sig: Signal<bool>) {
    max_sig.set(!max_sig());
}

#[component]
pub fn DesktopWindowControls(is_maximized: Signal<bool>) -> Element {
    #[cfg(not(any(feature = "desktop", test)))]
    {
        let _ = is_maximized;
        rsx! {}
    }

    #[cfg(any(feature = "desktop", test))]
    {
        #[cfg(feature = "desktop")]
        use_effect(move || {
            if cfg!(test) {
                return;
            }
            spawn(async move {
                let mut ev = document::eval(
                    r#"
                    let t = 0;
                    const notify = () => {
                        if (t) clearTimeout(t);
                        t = setTimeout(() => { try { dioxus.send(true); } catch (_) {} }, 60);
                    };
                    window.addEventListener('resize', notify, { passive: true });
                    notify();
                    dioxus.recv().finally(() => window.removeEventListener('resize', notify));
                    "#,
                );
                while ev.recv::<bool>().await.is_ok() {
                    if let Some(ctx) = desktop_ctx() {
                        let live = ctx.window.is_maximized();
                        if *is_maximized.peek() != live {
                            is_maximized.set(live);
                        }
                    }
                }
            });
        });

        let maxed = is_maximized();
        let max_label = if maxed { "Restore window" } else { "Maximize window" };

        rsx! {
            div {
                class: "cw-app-win-controls",
                onmousedown: move |evt| evt.stop_propagation(),
                ondoubleclick: move |evt| evt.stop_propagation(),
                span { class: "cw-app-win-sep", aria_hidden: "true" }
                button {
                    r#type: "button",
                    title: "Minimize window",
                    aria_label: "Minimize window",
                    class: "cw-app-win-btn",
                    onclick: move |_| {
                        #[cfg(feature = "desktop")]
                        if let Some(ctx) = desktop_ctx() {
                            ctx.window.set_minimized(true);
                        }
                    },
                    Icon { name: IconName::Minus, size: 14 }
                }
                button {
                    r#type: "button",
                    title: "{max_label}",
                    aria_label: "{max_label}",
                    class: "cw-app-win-btn",
                    onclick: move |_| {
                        #[cfg(feature = "desktop")]
                        if let Some(ctx) = desktop_ctx() {
                            let next = !ctx.window.is_maximized();
                            if next {
                                persist_live_window(&ctx);
                            }
                            ctx.window.set_maximized(next);
                            is_maximized.set(next);
                            persist_live_window(&ctx);
                            return;
                        }
                        is_maximized.set(!maxed);
                    },
                    Icon {
                        name: if maxed { IconName::Minimize } else { IconName::Maximize },
                        size: 13,
                    }
                }
                button {
                    r#type: "button",
                    title: "Close window",
                    aria_label: "Close window",
                    class: "cw-app-win-btn cw-app-win-btn-close",
                    onclick: move |_| {
                        #[cfg(feature = "desktop")]
                        if let Some(ctx) = desktop_ctx() {
                            persist_live_window(&ctx);
                            ctx.close();
                        }
                    },
                    Icon { name: IconName::X, size: 15 }
                }
            }
        }
    }
}

#[component]
pub fn DesktopResizeBorders(is_maximized: ReadOnlySignal<bool>) -> Element {
    #[cfg(not(feature = "desktop"))]
    {
        let _ = is_maximized;
        rsx! {}
    }

    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::tao::window::ResizeDirection;

        let desktop = try_use_context::<dioxus::desktop::DesktopContext>();
        if is_maximized() || desktop.is_none() {
            return rsx! {};
        }

        let start_resize = move |dir: ResizeDirection| {
            if let Some(ctx) = desktop_ctx() {
                let _ = ctx.window.drag_resize_window(dir);
            }
        };

        rsx! {
            div {
                style: "position:fixed;top:0;left:10px;right:10px;height:5px;z-index:9998;cursor:ns-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::North); },
            }
            div {
                style: "position:fixed;bottom:0;left:10px;right:10px;height:5px;z-index:9998;cursor:ns-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::South); },
            }
            div {
                style: "position:fixed;left:0;top:10px;bottom:10px;width:5px;z-index:9998;cursor:ew-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::West); },
            }
            div {
                style: "position:fixed;right:0;top:10px;bottom:10px;width:5px;z-index:9998;cursor:ew-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::East); },
            }
            div {
                style: "position:fixed;top:0;left:0;width:10px;height:10px;z-index:9999;cursor:nwse-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::NorthWest); },
            }
            div {
                style: "position:fixed;top:0;right:0;width:10px;height:10px;z-index:9999;cursor:nesw-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::NorthEast); },
            }
            div {
                style: "position:fixed;bottom:0;left:0;width:10px;height:10px;z-index:9999;cursor:nesw-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::SouthWest); },
            }
            div {
                style: "position:fixed;bottom:0;right:0;width:10px;height:10px;z-index:9999;cursor:nwse-resize;",
                onmousedown: move |e| { e.prevent_default(); start_resize(ResizeDirection::SouthEast); },
            }
        }
    }
}
