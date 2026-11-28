# AGENTS.md — ConnectWidgets Repository Rules

Follow these repository invariants whenever modifying `crates/connect-widgets`, `crates/connect-widgets-gallery`, tests, stylesheets, or documentation.

## 1. Safety, Lints & File Size Limits

- **Zero Unsafe Code**: Workspace lints enforce `unsafe_code = "forbid"`, `warnings = "deny"`, and `clippy::all = "deny"`. Never add `unsafe` blocks or leave unused imports/variables.
- **560-Line Modularity Cap**: Every `.rs`, `.css`, `.toml`, and `.md` file in the workspace MUST stay at or below **560 lines** (enforced automatically by `crates/connect-widgets/tests/theme_and_hygiene.rs`). Split growing modules by responsibility before approaching the limit.
- **Zero External Bundlers**: Stylesheets live in `crates/connect-widgets/assets/*.css` and are embedded at compile time via `include_str!` inside `ConnectThemeProvider`. Never introduce Node.js, npm, Tailwind, or PostCSS build steps.

## 2. UI Identity & Minimal Copy

- **Neutral Native Naming**: Use clean, generic component and token names (`Panel`, `Card`, `SurfaceSettings`, `AppearancePanel`, `AppearancePopover`, `--cw-surface-*`). Never describe the UI or APIs with marketing jargon such as `"Liquid Glass"`, `"Frosted Glass"`, `"Acrylic"`, `"Refractive"`, or `"See-Through"`.
- **Uncluttered UI Text**: Keep component titles, section headers, and gallery sample cards concise. Omit paragraph-length descriptions, parenthetical marketing titles, and redundant badges so interactive controls remain the visual focus.
- **Full English**: All code, identifiers, UI strings, comments, tests, docs, and commit messages must be written in English.

## 3. CSS & Rendering Invariants

- **CSS Backdrop Root Protection**: `.cw-panel`, `.cw-window`, and `.cw-topbar` isolate `backdrop-filter` onto their `::before` pseudo-element (`z-index: -1`) so containers never trap `position: fixed` descendants. Never apply `opacity < 1`, `filter`, or `mask` directly to these host elements (including `data-dragging="true"` and `data-ghost="true"` states), or the browser will form a CSS Backdrop Root and cancel `::before` backdrop blur.
- **SVG Fill Compatibility**: CSS `linear-gradient(...)` values (such as `--cw-bg-flyout`) are invalid in SVG `fill` attributes and resolve to solid black in Light Mode. Always use solid RGBA tokens (`--cw-bg-flyout-solid`) for SVG shapes like `.cw-radial-wedge`.
- **Keyed VirtualDom Lists**: Dynamic animated lists (such as `ToastViewport`) must attach stable `key` attributes directly in `rsx!` so inserting or removing items never remounts surviving siblings.

## 4. Domain Module Structure

- **`crates/connect-widgets/src/`**: Keep components grouped by domain (`theme`, `icons`, `inputs`, `datetime`, `windows`, `overlays`, `navigation`, `layout`, `data`, `feedback`, `code`, `studio`) and re-export public APIs cleanly from `src/lib.rs`.
- **`crates/connect-widgets-gallery/src/pages/`**: Keep showcase pages grouped in matching domain folders (`home.rs`, `inputs/`, `windows/`, `overlays/`, `navigation/`, `layout/`, `data/`, `feedback/`, `studio/`, `appearance.rs`).
- **Usage Skill**: Consult `.agents/skills/connect-widgets/SKILL.md` and `.agents/skills/connect-widgets/references/` when composing or extending widgets.

## 5. Verification & Git Workflow

Run all target checks before finishing changes:

```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo check -p connect-widgets --no-default-features --features web
cargo check -p connect-widgets --no-default-features --features mobile
```

Split changes into small, atomic Conventional Commits (`feat(...)`, `fix(...)`, `refactor(...)`, `docs(...)`, `chore(...)`). Do not run `git push` unless explicitly requested by the user.
