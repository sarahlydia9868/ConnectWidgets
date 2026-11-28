use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

static NEXT_MEDIA_DOM_ID: AtomicU64 = AtomicU64::new(1);

fn next_dom_id(prefix: &str) -> String {
    let n = NEXT_MEDIA_DOM_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{n}")
}

pub fn format_media_timestamp(seconds: f64) -> String {
    if !seconds.is_finite() || seconds <= 0.0 {
        return "00:00".to_string();
    }
    let total = seconds.floor() as u64;
    let hrs = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    if hrs > 0 {
        format!("{hrs}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

fn cycle_playback_rate(cur: f64) -> f64 {
    if (cur - 1.0).abs() < 0.05 {
        1.25
    } else if (cur - 1.25).abs() < 0.05 {
        1.5
    } else if (cur - 1.5).abs() < 0.05 {
        2.0
    } else if (cur - 2.0).abs() < 0.05 {
        0.5
    } else {
        1.0
    }
}

fn poll_media_dom(
    dom_id: String,
    mut current_sec: Signal<f64>,
    mut duration_sec: Signal<f64>,
    mut playing: Signal<bool>,
) {
    spawn(async move {
        let js = format!(
            "const e = document.getElementById({dom_id:?}); \
             if (e) {{ \
                 const d = (isFinite(e.duration) && e.duration > 0) ? e.duration : 0; \
                 dioxus.send(`${{e.currentTime || 0}}|${{d}}|${{e.paused ? 0 : 1}}`); \
             }}"
        );
        let mut ev = document::eval(&js);
        if let Ok(raw) = ev.recv::<String>().await {
            let mut parts = raw.split('|');
            if let (Some(c_s), Some(d_s), Some(p_s)) = (parts.next(), parts.next(), parts.next()) {
                if let Ok(c) = c_s.parse::<f64>() {
                    current_sec.set(c.max(0.0));
                }
                if let Ok(d) = d_s.parse::<f64>() {
                    if d > 0.0 {
                        duration_sec.set(d);
                    }
                }
                playing.set(p_s == "1");
            }
        }
    });
}

#[component]
pub fn VideoPlayer(
    src: String,
    #[props(default)] title: Option<String>,
    #[props(default)] poster: Option<String>,
    #[props(default)] meta: Option<String>,
    #[props(default = 320.0)] max_height_px: f64,
) -> Element {
    let dom_id = use_hook(|| next_dom_id("cw-video"));
    let mut prev_src = use_signal(|| src.clone());
    let mut playing = use_signal(|| false);
    let mut current_sec = use_signal(|| 0.0_f64);
    let mut duration_sec = use_signal(|| 0.0_f64);
    let mut volume_pct = use_signal(|| 85.0_f64);
    let mut muted = use_signal(|| false);
    let mut rate = use_signal(|| 1.0_f64);
    let mut looping = use_signal(|| false);
    let mut codec_err = use_signal(|| false);

    if *prev_src.peek() != src {
        prev_src.set(src.clone());
        playing.set(false);
        current_sec.set(0.0);
        duration_sec.set(0.0);
        codec_err.set(false);
    }

    let toggle_play = {
        let id = dom_id.clone();
        move || {
            let js = format!(
                "const e = document.getElementById({id:?}); \
                 if (e) {{ if (e.paused) {{ e.play().catch(() => {{}}); }} else {{ e.pause(); }} }}"
            );
            let _ = document::eval(&js);
        }
    };

    let dur = duration_sec();
    let cur = current_sec().min(if dur > 0.0 { dur } else { current_sec() });
    let safe_max = if dur > 0.0 { dur } else { 100.0 };
    let safe_h = max_height_px.max(180.0);
    let is_playing = playing();
    let is_muted = muted();
    let vol = volume_pct();
    let spd = rate();

    let id_meta = dom_id.clone();
    let id_time = dom_id.clone();
    let id_play = dom_id.clone();
    let id_pause = dom_id.clone();
    let id_end = dom_id.clone();
    let id_seek = dom_id.clone();
    let id_vol = dom_id.clone();
    let id_mute = dom_id.clone();
    let id_rate = dom_id.clone();
    let id_fs = dom_id.clone();
    let toggle_stage = toggle_play.clone();
    let toggle_btn = toggle_play;

    rsx! {
        div {
            class: "cw-card cw-media-shell",
            if title.is_some() || meta.is_some() {
                div {
                    class: "cw-media-header",
                    div {
                        class: "cw-row cw-truncate",
                        style: "gap:8px;min-width:0;",
                        Icon { name: IconName::Film, size: 15, class: "cw-text-accent cw-shrink-0".to_string() }
                        if let Some(t) = title {
                            span { class: "cw-text-sm cw-text-fg cw-truncate", style: "font-weight:700;", "{t}" }
                        }
                    }
                    if let Some(m) = meta {
                        span { class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0", "{m}" }
                    }
                }
            }

            div {
                class: "cw-video-stage",
                onclick: move |_| toggle_stage(),
                video {
                    id: "{dom_id}",
                    src: "{src}",
                    poster: poster.unwrap_or_default(),
                    preload: "metadata",
                    playsinline: true,
                    r#loop: looping(),
                    muted: is_muted,
                    style: "max-height:{safe_h:.0}px;width:100%;display:block;object-fit:contain;",
                    onloadedmetadata: move |_| poll_media_dom(id_meta.clone(), current_sec, duration_sec, playing),
                    ontimeupdate: move |_| poll_media_dom(id_time.clone(), current_sec, duration_sec, playing),
                    onplay: move |_| poll_media_dom(id_play.clone(), current_sec, duration_sec, playing),
                    onpause: move |_| poll_media_dom(id_pause.clone(), current_sec, duration_sec, playing),
                    onended: move |_| {
                        playing.set(false);
                        poll_media_dom(id_end.clone(), current_sec, duration_sec, playing);
                    },
                    onerror: move |_| {
                        playing.set(false);
                        codec_err.set(true);
                    },
                }
                if codec_err() {
                    div {
                        class: "cw-flyout cw-text-xs cw-text-fg",
                        style: "position:absolute;inset:auto 16px 16px 16px;padding:10px 14px;border-radius:12px;text-align:center;",
                        "Video stream opened — codec unsupported by system WebView. Switch to Hex (HxD) to inspect container bytes."
                    }
                } else if !is_playing {
                    span {
                        aria_hidden: "true",
                        class: "cw-video-play-badge cw-flyout cw-anim-pop",
                        Icon { name: IconName::Play, size: 22 }
                    }
                }
            }

            div {
                class: "cw-av-controls",
                button {
                    r#type: "button",
                    aria_label: if is_playing { "Pause video" } else { "Play video" },
                    class: "cw-icon-btn cw-icon-btn-sm cw-btn-accent cw-shrink-0",
                    onclick: move |_| toggle_btn(),
                    Icon { name: if is_playing { IconName::Pause } else { IconName::Play }, size: 14 }
                }

                span {
                    class: "cw-mono cw-text-xs cw-tabular cw-text-muted cw-shrink-0",
                    "{format_media_timestamp(cur)} / {format_media_timestamp(dur)}"
                }

                input {
                    r#type: "range",
                    min: "0",
                    max: "{safe_max:.2}",
                    step: "0.05",
                    value: "{cur:.2}",
                    aria_label: "Seek video timeline",
                    class: "cw-range cw-flex-1",
                    style: "min-width:72px;",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f64>() {
                            current_sec.set(v);
                            let id = id_seek.clone();
                            let _ = document::eval(&format!(
                                "const e = document.getElementById({id:?}); if (e) {{ e.currentTime = {v}; }}"
                            ));
                        }
                    },
                }

                button {
                    r#type: "button",
                    title: "Playback speed",
                    class: "cw-btn-subtle cw-mono cw-text-xs cw-shrink-0",
                    style: "height:26px;padding:0 7px;border-radius:7px;font-weight:700;cursor:pointer;",
                    onclick: move |_| {
                        let next = cycle_playback_rate(rate());
                        rate.set(next);
                        let id = id_rate.clone();
                        let _ = document::eval(&format!(
                            "const e = document.getElementById({id:?}); if (e) {{ e.playbackRate = {next}; }}"
                        ));
                    },
                    "{spd}x"
                }

                button {
                    r#type: "button",
                    class: if looping() { "cw-btn-accent cw-text-xs cw-shrink-0" } else { "cw-btn-subtle cw-text-xs cw-shrink-0" },
                    style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                    onclick: move |_| looping.set(!looping()),
                    "Loop"
                }

                button {
                    r#type: "button",
                    aria_label: if is_muted { "Unmute" } else { "Mute" },
                    class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle cw-shrink-0",
                    onclick: move |_| {
                        let next = !muted();
                        muted.set(next);
                        let id = id_mute.clone();
                        let _ = document::eval(&format!(
                            "const e = document.getElementById({id:?}); if (e) {{ e.muted = {next}; }}"
                        ));
                    },
                    Icon {
                        name: IconName::Volume,
                        size: 14,
                        class: if is_muted { "cw-text-subtle".to_string() } else { String::new() },
                    }
                }

                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    step: "1",
                    value: "{vol:.0}",
                    aria_label: "Video volume",
                    class: "cw-range",
                    style: "width:64px;flex-shrink:0;",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f64>() {
                            let clamped = v.clamp(0.0, 100.0);
                            volume_pct.set(clamped);
                            muted.set(clamped <= 0.5);
                            let id = id_vol.clone();
                            let frac = clamped / 100.0;
                            let _ = document::eval(&format!(
                                "const e = document.getElementById({id:?}); if (e) {{ e.volume = {frac:.3}; e.muted = false; }}"
                            ));
                        }
                    },
                }

                button {
                    r#type: "button",
                    title: "Fullscreen",
                    aria_label: "Fullscreen video",
                    class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle cw-shrink-0",
                    onclick: move |_| {
                        let id = id_fs.clone();
                        let _ = document::eval(&format!(
                            "const e = document.getElementById({id:?}); if (e && e.requestFullscreen) {{ e.requestFullscreen().catch(() => {{}}); }}"
                        ));
                    },
                    Icon { name: IconName::Maximize, size: 13 }
                }
            }
        }
    }
}

#[component]
pub fn AudioPlayer(
    src: String,
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] meta: Option<String>,
) -> Element {
    let dom_id = use_hook(|| next_dom_id("cw-audio"));
    let mut prev_src = use_signal(|| src.clone());
    let mut playing = use_signal(|| false);
    let mut current_sec = use_signal(|| 0.0_f64);
    let mut duration_sec = use_signal(|| 0.0_f64);
    let mut volume_pct = use_signal(|| 85.0_f64);
    let mut rate = use_signal(|| 1.0_f64);
    let mut looping = use_signal(|| false);

    if *prev_src.peek() != src {
        prev_src.set(src.clone());
        playing.set(false);
        current_sec.set(0.0);
        duration_sec.set(0.0);
    }

    let dur = duration_sec();
    let cur = current_sec().min(if dur > 0.0 { dur } else { current_sec() });
    let safe_max = if dur > 0.0 { dur } else { 100.0 };
    let is_playing = playing();
    let vol = volume_pct();
    let spd = rate();

    let id_meta = dom_id.clone();
    let id_time = dom_id.clone();
    let id_play = dom_id.clone();
    let id_pause = dom_id.clone();
    let id_end = dom_id.clone();
    let id_btn = dom_id.clone();
    let id_seek = dom_id.clone();
    let id_vol = dom_id.clone();
    let id_rate = dom_id.clone();

    const EQ_WEIGHTS: [u8; 20] = [
        34, 62, 48, 84, 56, 92, 70, 44, 78, 96, 60, 86, 50, 74, 40, 82, 58, 68, 46, 32,
    ];

    rsx! {
        div {
            class: "cw-card cw-media-shell",
            audio {
                id: "{dom_id}",
                src: "{src}",
                preload: "metadata",
                r#loop: looping(),
                style: "display:none;",
                onloadedmetadata: move |_| poll_media_dom(id_meta.clone(), current_sec, duration_sec, playing),
                ontimeupdate: move |_| poll_media_dom(id_time.clone(), current_sec, duration_sec, playing),
                onplay: move |_| poll_media_dom(id_play.clone(), current_sec, duration_sec, playing),
                onpause: move |_| poll_media_dom(id_pause.clone(), current_sec, duration_sec, playing),
                onended: move |_| {
                    playing.set(false);
                    poll_media_dom(id_end.clone(), current_sec, duration_sec, playing);
                },
            }

            div {
                class: "cw-audio-stage",
                div {
                    class: "cw-row-between cw-w-full",
                    div {
                        class: "cw-row cw-truncate",
                        style: "gap:12px;min-width:0;",
                        span {
                            class: "cw-list-icon-tile",
                            style: "width:42px;height:42px;border-radius:12px;",
                            Icon { name: IconName::Volume, size: 19 }
                        }
                        div {
                            class: "cw-stack-xs cw-truncate",
                            style: "gap:2px;min-width:0;",
                            div { class: "cw-text-sm cw-text-fg cw-truncate", style: "font-weight:700;", "{title}" }
                            if let Some(sub) = subtitle {
                                div { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
                            }
                        }
                    }
                    if let Some(m) = meta {
                        span { class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0", "{m}" }
                    }
                }

                div {
                    aria_hidden: "true",
                    "data-playing": "{is_playing}",
                    class: "cw-audio-eq",
                    for (idx, w) in EQ_WEIGHTS.iter().enumerate() {
                        span {
                            key: "eq-{idx}",
                            class: "cw-audio-eq-bar",
                            style: "--cw-eq-h:{w}%;--cw-eq-delay:{(idx % 7) * 90}ms;",
                        }
                    }
                }
            }

            div {
                class: "cw-av-controls",
                button {
                    r#type: "button",
                    aria_label: if is_playing { "Pause audio" } else { "Play audio" },
                    class: "cw-icon-btn cw-icon-btn-sm cw-btn-accent cw-shrink-0",
                    onclick: move |_| {
                        let id = id_btn.clone();
                        let _ = document::eval(&format!(
                            "const e = document.getElementById({id:?}); \
                             if (e) {{ if (e.paused) {{ e.play().catch(() => {{}}); }} else {{ e.pause(); }} }}"
                        ));
                    },
                    Icon { name: if is_playing { IconName::Pause } else { IconName::Play }, size: 14 }
                }

                span {
                    class: "cw-mono cw-text-xs cw-tabular cw-text-muted cw-shrink-0",
                    "{format_media_timestamp(cur)} / {format_media_timestamp(dur)}"
                }

                input {
                    r#type: "range",
                    min: "0",
                    max: "{safe_max:.2}",
                    step: "0.05",
                    value: "{cur:.2}",
                    aria_label: "Seek audio timeline",
                    class: "cw-range cw-flex-1",
                    style: "min-width:72px;",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f64>() {
                            current_sec.set(v);
                            let id = id_seek.clone();
                            let _ = document::eval(&format!(
                                "const e = document.getElementById({id:?}); if (e) {{ e.currentTime = {v}; }}"
                            ));
                        }
                    },
                }

                button {
                    r#type: "button",
                    class: "cw-btn-subtle cw-mono cw-text-xs cw-shrink-0",
                    style: "height:26px;padding:0 7px;border-radius:7px;font-weight:700;cursor:pointer;",
                    onclick: move |_| {
                        let next = cycle_playback_rate(rate());
                        rate.set(next);
                        let id = id_rate.clone();
                        let _ = document::eval(&format!(
                            "const e = document.getElementById({id:?}); if (e) {{ e.playbackRate = {next}; }}"
                        ));
                    },
                    "{spd}x"
                }

                button {
                    r#type: "button",
                    class: if looping() { "cw-btn-accent cw-text-xs cw-shrink-0" } else { "cw-btn-subtle cw-text-xs cw-shrink-0" },
                    style: "height:26px;padding:0 8px;border-radius:7px;font-weight:600;cursor:pointer;",
                    onclick: move |_| looping.set(!looping()),
                    "Loop"
                }

                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    step: "1",
                    value: "{vol:.0}",
                    aria_label: "Audio volume",
                    class: "cw-range",
                    style: "width:64px;flex-shrink:0;",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f64>() {
                            let clamped = v.clamp(0.0, 100.0);
                            volume_pct.set(clamped);
                            let id = id_vol.clone();
                            let frac = clamped / 100.0;
                            let _ = document::eval(&format!(
                                "const e = document.getElementById({id:?}); if (e) {{ e.volume = {frac:.3}; }}"
                            ));
                        }
                    },
                }
            }
        }
    }
}
