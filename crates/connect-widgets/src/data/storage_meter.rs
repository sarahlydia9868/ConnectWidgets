use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct StorageSegment {
    pub id: String,
    pub label: String,
    pub used_mb: f64,
    pub color_hex: String,
}

impl StorageSegment {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        used_mb: f64,
        color_hex: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            used_mb: used_mb.max(0.0),
            color_hex: color_hex.into(),
        }
    }
}

/// Computes normalized width percentages `(id, width_pct)` and remaining `free_mb`.
pub fn compute_storage_fractions(
    segments: &[StorageSegment],
    capacity_mb: f64,
) -> (Vec<(String, f64)>, f64) {
    let total_used: f64 = segments.iter().map(|s| s.used_mb.max(0.0)).sum();
    let denom = capacity_mb.max(total_used).max(1e-6);
    let pcts = segments
        .iter()
        .map(|s| {
            let pct = ((s.used_mb.max(0.0) / denom) * 100.0).clamp(0.0, 100.0);
            (s.id.clone(), pct)
        })
        .collect();
    let free_mb = (capacity_mb - total_used).max(0.0);
    (pcts, free_mb)
}

fn format_mb(mb: f64) -> String {
    if mb >= 1024.0 {
        format!("{:.2} GB", mb / 1024.0)
    } else {
        format!("{mb:.0} MB")
    }
}

#[component]
pub fn StorageMeter(
    #[props(default = "VRAM & Asset Allocation".to_string())] title: String,
    segments: Vec<StorageSegment>,
    #[props(default = 8192.0)] capacity_mb: f64,
    #[props(default)] class: String,
) -> Element {
    let mut hovered_id: Signal<Option<String>> = use_signal(|| None);
    let (fractions, free_mb) = compute_storage_fractions(&segments, capacity_mb);
    let used_mb: f64 = segments.iter().map(|s| s.used_mb.max(0.0)).sum();
    let summary = format!(
        "{} / {} ({} free)",
        format_mb(used_mb),
        format_mb(capacity_mb),
        format_mb(free_mb)
    );

    rsx! {
        div {
            class: "cw-storage-card {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{summary}" }
            }
            div {
                class: "cw-storage-bar",
                for (idx, seg) in segments.iter().enumerate() {
                    {
                        let pct = fractions.get(idx).map(|(_, p)| *p).unwrap_or(0.0);
                        let dimmed = match hovered_id() {
                            Some(ref hid) => hid != &seg.id,
                            None => false,
                        };
                        let dim_attr = if dimmed { "true" } else { "false" };
                        let seg_style = format!("width:{pct:.2}%;background:{};", seg.color_hex);
                        let (sid, key_id) = (seg.id.clone(), seg.id.clone());
                        rsx! {
                            div {
                                key: "{key_id}",
                                class: "cw-storage-seg",
                                "data-dimmed": "{dim_attr}",
                                style: "{seg_style}",
                                onmouseenter: move |_| hovered_id.set(Some(sid.clone())),
                                onmouseleave: move |_| hovered_id.set(None),
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-row-wrap",
                style: "gap:8px;",
                for seg in segments.iter() {
                    {
                        let (sid, key_id) = (seg.id.clone(), seg.id.clone());
                        let val_txt = format!("{} · {}", seg.label, format_mb(seg.used_mb));
                        rsx! {
                            span {
                                key: "leg-{key_id}",
                                class: "cw-radar-legend-pill",
                                style: "cursor:pointer;",
                                onmouseenter: move |_| hovered_id.set(Some(sid.clone())),
                                onmouseleave: move |_| hovered_id.set(None),
                                span {
                                    class: "cw-radar-legend-dot",
                                    style: "background:{seg.color_hex};",
                                }
                                "{val_txt}"
                            }
                        }
                    }
                }
            }
        }
    }
}
