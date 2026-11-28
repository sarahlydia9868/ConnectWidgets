use connect_widgets::{
    build_month_grid, compute_heatmap_level, compute_line_diff, describe_cron_expression,
    diff_summary_counts, execute_builtin_repl_command, format_countdown_mm_ss,
    format_zone_time_from_utc, is_date_within_range, is_leap_year, mask_secret_value,
    normalize_iso_date_range, parse_iso_parts, parse_markdown_blocks, parse_repl_tokens,
    tokenize_code_line, ActivityHeatmap, AutoSuggestBox, CalendarView, CodeBlock, CodeTokenKind,
    CommandTerminal, ConnectThemeProvider, CronScheduleBuilder, DatePicker, DateRangePicker,
    DateRangeValue, DiffViewMode, DiffViewer, EnvVarEditor, EnvVarRow, FloatingDateTimePicker,
    HeatmapDay, IconName, Kbd, MarkdownPreview, NumberBox, PasswordBox, PomodoroTimerCard,
    SuggestionItem, SyntaxCodeEditor, TextArea, TextBox, TimePicker, TimezoneWorldClockStrip,
};
use dioxus::prelude::*;

#[test]
fn computes_calendar_grid_and_iso_roundtrip() {
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(2026));

    let grid = build_month_grid(2026, 12);
    assert_eq!(grid.len(), 42);
    assert_eq!(grid.iter().filter(|c| c.in_current_month).count(), 31);

    let parts = parse_iso_parts("2026-12-20T14:35:00Z");
    assert_eq!(parts.year, 2026);
    assert_eq!(parts.month, 12);
    assert_eq!(parts.day, 20);
    assert_eq!(parts.hour12(), 2);
    assert_eq!(parts.period(), "PM");
    assert_eq!(parts.to_iso_string(), "2026-12-20T14:35:00Z");
}

#[component]
fn TextAndDateProbe() -> Element {
    let iso = "2026-12-20T14:30:00Z".to_string();
    rsx! {
        ConnectThemeProvider {
            TextBox {
                label: Some("Maintainer Email".to_string()),
                left_icon: Some(IconName::Mail),
                clearable: true,
                value: "maintainer@example.dev".to_string(),
                on_change: move |_| {},
            }
            PasswordBox {
                label: Some("Signing Key".to_string()),
                value: "secret-token".to_string(),
                on_change: move |_| {},
            }
            AutoSuggestBox {
                label: Some("Quick Jump".to_string()),
                value: String::new(),
                on_change: move |_| {},
                suggestions: vec![SuggestionItem::new("1", "ResizableWindow")],
            }
            NumberBox {
                label: Some("Worker Replicas".to_string()),
                value: 4.0,
                min: 1.0,
                max: 32.0,
                on_change: move |_| {},
            }
            TextArea {
                label: Some("Release Notes".to_string()),
                value: "Glass controls".to_string(),
                max_length: Some(240),
                show_count: true,
                on_change: move |_| {},
            }
            Kbd { "Ctrl" }
            CodeBlock { code: "fn main() {}".to_string() }
            DatePicker {
                label: Some("Release Date".to_string()),
                value_iso: iso.clone(),
                on_change_iso: move |_| {},
            }
            TimePicker {
                label: Some("Window Start".to_string()),
                value_iso: iso.clone(),
                on_change_iso: move |_| {},
            }
            FloatingDateTimePicker {
                value_iso: iso.clone(),
                on_change_iso: move |_| {},
            }
            CalendarView {
                value_iso: iso,
                on_change_iso: move |_| {},
            }
            DiffViewer {
                title: Some("lib.rs".to_string()),
                before: "let a = 1;\nlet b = 2;".to_string(),
                after: "let a = 1;\nlet c = 3;".to_string(),
                default_mode: DiffViewMode::Split,
            }
            MarkdownPreview {
                markdown: "# Heading\n> [!NOTE] Frosted callout\n- **Bold** item".to_string(),
            }
            DateRangePicker {
                value: DateRangeValue::new("2026-12-05", "2026-12-12"),
                on_change: move |_| {},
            }
            ActivityHeatmap {
                days: vec![HeatmapDay::new("2026-12-01", 10)],
            }
            PomodoroTimerCard { completed_sessions: 4 }
            CommandTerminal { title: "Studio REPL".to_string() }
            EnvVarEditor {
                rows: vec![EnvVarRow::new("CW_MODE", "turbo", false)],
                on_change: move |_| {},
            }
            SyntaxCodeEditor {
                filename: "pass.rs".to_string(),
                code: "pub fn run() {\n    let x = 42;\n    rsx! { \"hi\" }\n}".to_string(),
            }
            CronScheduleBuilder {
                expression: "*/15 9-17 * * 1-5".to_string(),
            }
            TimezoneWorldClockStrip {
                utc_iso: "2026-12-20T22:30:00Z".to_string(),
            }
        }
    }
}

#[test]
fn renders_text_and_datetime_controls() {
    let mut vdom = VirtualDom::new(TextAndDateProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Maintainer Email"));
    assert!(html.contains("role=\"combobox\""));
    assert!(html.contains("14 / 240"));
    assert!(html.contains("December 2026"));
    assert!(html.contains("02:30 PM"));
    assert!(html.contains("lib.rs"));
    assert!(html.contains("Frosted callout"));

    let diff = compute_line_diff("a\nb\nc", "a\nx\nc\nd");
    assert_eq!(diff_summary_counts(&diff), (2, 1));
    let md = parse_markdown_blocks("# Title\n- item 1\n- item 2");
    assert_eq!(md.len(), 2);
    assert!(html.contains("2026-12-05 → 2026-12-12"));
    assert!(html.contains("Activity Heatmap"));
    let rng = normalize_iso_date_range("2026-12-20", "2026-12-04");
    assert_eq!(rng.start_iso, "2026-12-04");
    assert!(is_date_within_range("2026-12-10", &rng));
    assert_eq!(compute_heatmap_level(0, 20), 0);
    assert_eq!(compute_heatmap_level(20, 20), 4);
    assert_eq!(format_countdown_mm_ss(1500), "25:00");
    assert!(html.contains("4 sessions"));
    assert!(html.contains("Studio REPL"));
    assert!(html.contains("CW_MODE"));

    let toks = parse_repl_tokens("echo \"liquid glass\" v1");
    assert_eq!(toks, vec!["echo", "liquid glass", "v1"]);
    assert!(execute_builtin_repl_command("version").is_some());
    assert_eq!(mask_secret_value("abc"), "••••••");

    let code_toks = tokenize_code_line("pub fn demo() -> GlassCard { format!(\"ok\") } // note");
    assert!(code_toks.iter().any(|t| t.kind == CodeTokenKind::Keyword && t.text == "fn"));
    assert!(code_toks.iter().any(|t| t.kind == CodeTokenKind::TypeIdent && t.text == "GlassCard"));
    assert!(code_toks.iter().any(|t| t.kind == CodeTokenKind::MacroCall && t.text == "format!"));
    assert!(code_toks.iter().any(|t| t.kind == CodeTokenKind::Comment));
    assert!(html.contains("pass.rs"));
    assert!(html.contains("Code minimap overview"));
    assert!(describe_cron_expression("*/15 9-17 * * 1-5").contains("Every 15 minutes"));
    let (tyo_t, tyo_shift) = format_zone_time_from_utc(22, 30, 540);
    assert_eq!(tyo_t, "07:30");
    assert_eq!(tyo_shift, "Next Day");
    assert!(html.contains("Cron Schedule Builder"));
    assert!(html.contains("Ho Chi Minh"));
}
