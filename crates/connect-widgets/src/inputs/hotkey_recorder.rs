use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn Kbd(children: Element) -> Element {
    rsx! {
        kbd {
            class: "cw-card cw-mono cw-text-xs cw-text-fg",
            style: "display:inline-flex;align-items:center;padding:2px 7px;border-radius:8px;font-weight:700;\
                    border-bottom-width:2px;border-bottom-color:var(--cw-border-strong);",
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ShortcutChord {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub key: String,
}

impl ShortcutChord {
    pub fn new(ctrl: bool, alt: bool, shift: bool, key: impl Into<String>) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            meta: false,
            key: key.into(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.key.trim().is_empty()
    }

    pub fn parts(&self) -> Vec<String> {
        if self.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        if self.ctrl {
            out.push("Ctrl".to_string());
        }
        if self.alt {
            out.push("Alt".to_string());
        }
        if self.shift {
            out.push("Shift".to_string());
        }
        if self.meta {
            out.push("Meta".to_string());
        }
        out.push(self.key.clone());
        out
    }

    pub fn to_display_string(&self) -> String {
        self.parts().join("+")
    }
}

/// Converts a Dioxus `Key` and active modifier flags into a `ShortcutChord`, ignoring
/// standalone modifier presses.
pub fn capture_chord_from_key(
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
    key: &Key,
) -> Option<ShortcutChord> {
    let label = match key {
        Key::Control | Key::Shift | Key::Alt | Key::Meta | Key::CapsLock => return None,
        Key::Character(ch) => {
            let trimmed = ch.trim();
            if trimmed.is_empty() {
                "Space".to_string()
            } else {
                trimmed.to_ascii_uppercase()
            }
        }
        Key::Enter => "Enter".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::ArrowUp => "Up".to_string(),
        Key::ArrowDown => "Down".to_string(),
        Key::ArrowLeft => "Left".to_string(),
        Key::ArrowRight => "Right".to_string(),
        Key::Delete => "Del".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PgUp".to_string(),
        Key::PageDown => "PgDn".to_string(),
        Key::F1 => "F1".to_string(),
        Key::F2 => "F2".to_string(),
        Key::F3 => "F3".to_string(),
        Key::F4 => "F4".to_string(),
        Key::F5 => "F5".to_string(),
        Key::F6 => "F6".to_string(),
        Key::F7 => "F7".to_string(),
        Key::F8 => "F8".to_string(),
        Key::F9 => "F9".to_string(),
        Key::F10 => "F10".to_string(),
        Key::F11 => "F11".to_string(),
        Key::F12 => "F12".to_string(),
        _ => return None,
    };

    Some(ShortcutChord {
        ctrl,
        alt,
        shift,
        meta,
        key: label,
    })
}

#[component]
pub fn HotkeyRecorder(
    #[props(default)] label: Option<String>,
    value: ShortcutChord,
    on_change: EventHandler<ShortcutChord>,
) -> Element {
    let mut recording = use_signal(|| false);
    let is_rec = recording();
    let parts = value.parts();

    rsx! {
        div {
            class: "cw-stack-xs",
            if let Some(lbl) = &label {
                span { class: "cw-field-label", "{lbl}" }
            }
            div {
                role: "button",
                tabindex: "0",
                aria_label: label.unwrap_or_else(|| "Record keyboard shortcut".to_string()),
                "data-recording": "{is_rec}",
                class: "cw-hotkey-recorder cw-input-surface",
                onclick: move |_| recording.set(!is_rec),
                onblur: move |_| recording.set(false),
                onkeydown: move |evt| {
                    if !recording() {
                        if matches!(evt.key(), Key::Enter) {
                            evt.prevent_default();
                            recording.set(true);
                        }
                        return;
                    }
                    evt.prevent_default();
                    evt.stop_propagation();
                    match evt.key() {
                        Key::Escape => {
                            recording.set(false);
                        }
                        Key::Backspace => {
                            recording.set(false);
                            on_change.call(ShortcutChord::default());
                        }
                        other => {
                            let m = evt.modifiers();
                            if let Some(chord) = capture_chord_from_key(
                                m.ctrl(),
                                m.alt(),
                                m.shift(),
                                m.meta(),
                                &other,
                            ) {
                                recording.set(false);
                                on_change.call(chord);
                            }
                        }
                    }
                },

                div {
                    class: "cw-row",
                    style: "gap:5px;flex:1 1 0%;min-width:0;",
                    if is_rec {
                        span {
                            class: "cw-text-xs cw-text-accent cw-anim-fade",
                            style: "font-weight:700;",
                            "Press key combination... (Esc cancels)"
                        }
                    } else if parts.is_empty() {
                        span { class: "cw-text-xs cw-text-muted", "Click to record shortcut" }
                    } else {
                        for (idx, p) in parts.iter().enumerate() {
                            Kbd { key: "{idx}-{p}", "{p}" }
                        }
                    }
                }

                if !value.is_empty() && !is_rec {
                    button {
                        r#type: "button",
                        aria_label: "Clear shortcut",
                        title: "Clear shortcut",
                        class: "cw-filter-pill-rm",
                        onclick: move |evt| {
                            evt.stop_propagation();
                            on_change.call(ShortcutChord::default());
                        },
                        Icon { name: IconName::X, size: 12 }
                    }
                }
            }
        }
    }
}
