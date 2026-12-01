use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

static NEXT_TRAP_ID: AtomicU64 = AtomicU64::new(1);

/// Cycles through enabled menu indices (`enabled_flags[i] == true`) by `delta` (`+1` or `-1`),
/// wrapping smoothly at boundaries.
pub fn step_enabled_menu_index(
    enabled_flags: &[bool],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = enabled_flags.len();
    if len == 0 || !enabled_flags.iter().any(|e| *e) {
        return None;
    }
    let start = match current {
        Some(idx) if idx < len => idx as isize,
        _ => {
            if delta >= 0 {
                -1
            } else {
                len as isize
            }
        }
    };
    let step = if delta >= 0 { 1_isize } else { -1_isize };
    for offset in 1..=len as isize {
        let cand = (start + step * offset).rem_euclid(len as isize) as usize;
        if enabled_flags[cand] {
            return Some(cand);
        }
    }
    None
}

/// Resolves the first (`last = false`) or last (`last = true`) enabled menu item index.
pub fn boundary_enabled_menu_index(enabled_flags: &[bool], last: bool) -> Option<usize> {
    if last {
        enabled_flags.iter().rposition(|e| *e)
    } else {
        enabled_flags.iter().position(|e| *e)
    }
}

/// Attaches a `Tab` / `Shift+Tab` focus trap inside `[data-cw-trap-id="{id}"]`
/// while `is_open` is true, focusing the first interactive control on open and restoring
/// focus to the previously active trigger element when closed.
pub fn use_dialog_focus_trap(is_open: bool) -> String {
    let trap_id = use_hook(|| format!("cw-trap-{}", NEXT_TRAP_ID.fetch_add(1, Ordering::Relaxed)));
    let mut was_open = use_signal(|| false);
    let id_for_effect = trap_id.clone();

    use_effect(use_reactive!(|is_open| {
        let prev_open = *was_open.peek();
        if is_open && !prev_open {
            was_open.set(true);
            let selector_id = id_for_effect.clone();
            let _ = document::eval(&format!(
                r#"
                window.__cwPrevFocus = window.__cwPrevFocus || {{}};
                window.__cwPrevFocus["{selector_id}"] = document.activeElement;
                const root = document.querySelector('[data-cw-trap-id="{selector_id}"]');
                const sel = 'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
                if (root) {{
                    const getNodes = () => Array.from(root.querySelectorAll(sel));
                    const nodes = getNodes();
                    if (nodes.length > 0) nodes[0].focus(); else root.focus();
                    if (!root.dataset.cwTrapBound) {{
                        root.dataset.cwTrapBound = "1";
                        root.addEventListener('keydown', (e) => {{
                            if (e.key !== 'Tab') return;
                            const list = getNodes();
                            if (list.length === 0) {{ e.preventDefault(); return; }}
                            const first = list[0];
                            const last = list[list.length - 1];
                            if (e.shiftKey) {{
                                if (document.activeElement === first || !root.contains(document.activeElement)) {{
                                    e.preventDefault();
                                    last.focus();
                                }}
                            }} else {{
                                if (document.activeElement === last || !root.contains(document.activeElement)) {{
                                    e.preventDefault();
                                    first.focus();
                                }}
                            }}
                        }});
                    }}
                }}
                "#
            ));
        } else if !is_open && prev_open {
            was_open.set(false);
            let selector_id = id_for_effect.clone();
            let _ = document::eval(&format!(
                r#"
                if (window.__cwPrevFocus && window.__cwPrevFocus["{selector_id}"]) {{
                    const el = window.__cwPrevFocus["{selector_id}"];
                    delete window.__cwPrevFocus["{selector_id}"];
                    if (el && typeof el.focus === 'function') {{
                        try {{ el.focus(); }} catch (_) {{}}
                    }}
                }}
                "#
            ));
        }
    }));

    trap_id
}

/// Tracks mount and exit-animation state `(mounted, closing)` for overlays and drawers.
pub fn use_presence(is_open: bool, exit_ms: u32) -> (bool, bool) {
    let mut rendered = use_signal(|| is_open);
    let mut gen_id = use_signal(|| 0_u64);

    if is_open && !*rendered.peek() {
        rendered.set(true);
    }

    use_effect(use_reactive!(|(is_open, exit_ms)| {
        let next_gen = *gen_id.peek() + 1;
        gen_id.set(next_gen);
        if is_open {
            if !*rendered.peek() {
                rendered.set(true);
            }
        } else if *rendered.peek() {
            spawn(async move {
                let mut timer = document::eval(&format!(
                    "setTimeout(() => {{ try {{ dioxus.send(true); }} catch (_) {{}} }}, {exit_ms});"
                ));
                let _ = timer.recv::<bool>().await;
                if *gen_id.peek() == next_gen {
                    rendered.set(false);
                }
            });
        }
    }));

    let mounted = is_open || rendered();
    let closing = !is_open && mounted;
    (mounted, closing)
}
