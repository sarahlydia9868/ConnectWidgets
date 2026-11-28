use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiffOp {
    Equal,
    Delete,
    Insert,
}

impl DiffOp {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Equal => "equal",
            Self::Delete => "delete",
            Self::Insert => "insert",
        }
    }

    pub const fn marker(self) -> &'static str {
        match self {
            Self::Equal => " ",
            Self::Delete => "-",
            Self::Insert => "+",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DiffLine {
    pub op: DiffOp,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DiffViewMode {
    #[default]
    Unified,
    Split,
}

/// Computes a Longest Common Subsequence (LCS) line-by-line diff between `before` and `after`.
pub fn compute_line_diff(before: &str, after: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    let n = a.len();
    let m = b.len();

    let mut dp = vec![vec![0_usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut out = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            out.push(DiffLine {
                op: DiffOp::Equal,
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(DiffLine {
                op: DiffOp::Delete,
                old_line: Some(i + 1),
                new_line: None,
                text: a[i].to_string(),
            });
            i += 1;
        } else {
            out.push(DiffLine {
                op: DiffOp::Insert,
                old_line: None,
                new_line: Some(j + 1),
                text: b[j].to_string(),
            });
            j += 1;
        }
    }
    while i < n {
        out.push(DiffLine {
            op: DiffOp::Delete,
            old_line: Some(i + 1),
            new_line: None,
            text: a[i].to_string(),
        });
        i += 1;
    }
    while j < m {
        out.push(DiffLine {
            op: DiffOp::Insert,
            old_line: None,
            new_line: Some(j + 1),
            text: b[j].to_string(),
        });
        j += 1;
    }
    out
}

pub fn diff_summary_counts(lines: &[DiffLine]) -> (usize, usize) {
    let added = lines.iter().filter(|l| l.op == DiffOp::Insert).count();
    let removed = lines.iter().filter(|l| l.op == DiffOp::Delete).count();
    (added, removed)
}

#[component]
pub fn DiffViewer(
    #[props(default)] title: Option<String>,
    before: String,
    after: String,
    #[props(default)] default_mode: DiffViewMode,
) -> Element {
    let mut mode = use_signal(|| default_mode);
    let diff = compute_line_diff(&before, &after);
    let (added, removed) = diff_summary_counts(&diff);
    let cur_mode = mode();

    let left_rows: Vec<&DiffLine> = diff
        .iter()
        .filter(|l| matches!(l.op, DiffOp::Equal | DiffOp::Delete))
        .collect();
    let right_rows: Vec<&DiffLine> = diff
        .iter()
        .filter(|l| matches!(l.op, DiffOp::Equal | DiffOp::Insert))
        .collect();

    rsx! {
        div {
            class: "cw-diff-card",
            div {
                class: "cw-diff-header",
                div {
                    class: "cw-row-wrap",
                    style: "gap:10px;",
                    if let Some(t) = title {
                        span { class: "cw-mono cw-text-xs cw-text-fg", style: "font-weight:700;", "{t}" }
                    }
                    span {
                        class: "cw-mono cw-text-xs",
                        style: "color:var(--cw-status-success);font-weight:700;",
                        "+{added}"
                    }
                    span {
                        class: "cw-mono cw-text-xs",
                        style: "color:var(--cw-status-error);font-weight:700;",
                        "-{removed}"
                    }
                }
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    for (m, lbl) in [(DiffViewMode::Unified, "Unified"), (DiffViewMode::Split, "Split")] {
                        Button {
                            key: "{lbl}",
                            size: ControlSize::Sm,
                            variant: if cur_mode == m {
                                ButtonVariant::Accent
                            } else {
                                ButtonVariant::Standard
                            },
                            onclick: move |_| mode.set(m),
                            "{lbl}"
                        }
                    }
                }
            }

            div {
                class: "cw-diff-body",
                if cur_mode == DiffViewMode::Unified {
                    for (idx, row) in diff.iter().enumerate() {
                        div {
                            key: "u-{idx}",
                            "data-op": "{row.op.as_str()}",
                            class: "cw-diff-row",
                            span {
                                class: "cw-diff-ln",
                                "{row.old_line.map(|n| n.to_string()).unwrap_or_default()}"
                            }
                            span {
                                class: "cw-diff-ln",
                                "{row.new_line.map(|n| n.to_string()).unwrap_or_default()}"
                            }
                            span { class: "cw-diff-sig", "{row.op.marker()}" }
                            span { "{row.text}" }
                        }
                    }
                } else {
                    div {
                        class: "cw-diff-split-grid",
                        div {
                            class: "cw-diff-split-col",
                            for (idx, row) in left_rows.iter().enumerate() {
                                div {
                                    key: "l-{idx}",
                                    "data-op": "{row.op.as_str()}",
                                    class: "cw-diff-row",
                                    span {
                                        class: "cw-diff-ln",
                                        "{row.old_line.map(|n| n.to_string()).unwrap_or_default()}"
                                    }
                                    span { class: "cw-diff-sig", "{row.op.marker()}" }
                                    span { "{row.text}" }
                                }
                            }
                        }
                        div {
                            class: "cw-diff-split-col",
                            for (idx, row) in right_rows.iter().enumerate() {
                                div {
                                    key: "r-{idx}",
                                    "data-op": "{row.op.as_str()}",
                                    class: "cw-diff-row",
                                    span {
                                        class: "cw-diff-ln",
                                        "{row.new_line.map(|n| n.to_string()).unwrap_or_default()}"
                                    }
                                    span { class: "cw-diff-sig", "{row.op.marker()}" }
                                    span { "{row.text}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
