---
name: gpui-corpora
description: Knowledge base for the gpui-corpora repository, the Corpora desktop app built on GPUI as a Rust workspace of nine crates. Use before changing or reviewing code in this repo, when deciding which crate owns a change, adding a route, page, command, locale or theme color, touching Cargo pins or vendor/, judging whether a doc is current, or planning CI and release work. Covers crate responsibilities and layering, startup and navigation flow, the UI library policy (Corpora UI, GPUI Kit, Ely), must-have rules, lessons learned, and which documents are stale template leftovers.
---

# gpui-corpora knowledge base

Snapshot date: 2026-11-25, read from the working tree on branch
`ai/install-corpora-ui`. Pins, counts and branch heads below were true on that
date. Re-check anything version-shaped before relying on it; the last section
lists the commands.

## How to use this skill

Read this file first. Load a reference file only when the task needs it:

| File | Load it when |
| --- | --- |
| `crates.md` | Deciding which crate or module owns a change; tracing startup, navigation or shutdown |
| `recipes.md` | Adding a route, page, command, locale, theme color, icon, crate or test |
| `docs.md` | About to trust or cite a document in `docs/`, `.github/`, `README.md` or `CONTRIBUTING.md` |
| `lessons.md` | Touching UI libraries, glass, icons, Cargo pins, `vendor/`, async work, the sidecar, CI or release scripts |

`AGENTS.md` at the repo root holds the hard rules for comments, prose,
de-bloat, quality gates and the UI glitch check. Read it before editing. This
skill does not repeat it.

Statements marked "inference" were reasoned from the code, not observed
running. Verify them before acting on them.

## What the project is

Corpora is a native desktop app for reading and searching text corpora, written
in Rust on GPUI. Repository: `exegia/gpui-corpora`. It started from the
`gpui-starter` boilerplate, which explains the service layer (settings,
notifications, updater, telemetry, crash reports) and a large amount of
leftover template documentation.

Working today:

- A workspace window with title bar, workspace tabs, activity rail, sidebar,
  inspector, split pane, bottom dock, status bar and command palette. Settings
  is a separate window. A splash window and a menu-bar tray precede it.
- Explore: opens local Text-Fabric feature directories and compiled CFR files
  through Context-Fabric, with structure paging, passages and search.
- Online corpus library and Profile Authentication: Supabase sign-in (email,
  Apple, Google) and reads through the Corpora API.
- EPUB to Text-Fabric conversion through a bundled Python sidecar, on macOS and
  Linux.

Placeholders: projects, licenses, statuses and profile information pages.
Project status changes stay in memory for the session.

## State of affairs

- Branch flow is `dev` to `next` to `main`. On the snapshot date `main` was the
  initial commit, `next` held the native corpus workspace (#21), and `dev` was
  at `88d59be` (#32, EPUB slot limit).
- The checkout sits on `ai/install-corpora-ui` at the same commit as `dev`, with
  a large uncommitted change set. `git diff --stat dev` reported 201 files.
  Everything about Corpora UI integration lives only in that working tree.
- What the uncommitted work changes relative to `dev`:

  | Item | `dev` | Working tree |
  | --- | --- | --- |
  | GPUI (`gpui-pre`) | `=0.3.8` | `=0.3.12` |
  | GPUI Kit | `=0.7.1` | `=0.10.0` |
  | Corpora UI (`corpora-ui`, aliased `corpora_design`) | absent | `=0.1.0`, feature `glass` |
  | Rust toolchain and MSRV | 1.98.1 pinned, MSRV 1.95 | 1.99.1 for both |
  | Vendored crates | `gpui-pre`, `gpui-pre-apple` | plus `gpui-agentation-ely`, `gpui-specular` |

  It also migrates labelled buttons to the published `Button`, routes every UI
  glyph to Reicon, and reworks workspace tabs as glass capsules.
- `docs/corpora-ui-integration.md` records 310 tests passing with two ignored
  after the last pass. That figure comes from the doc; it was not re-run for
  this snapshot.
- Open items recorded in the docs: a user-reported cursor arrow or flicker that
  sampling did not reproduce, tab-strip overflow with many tabs, the Windows
  updater swap, and Ely removal (50 production files still reference it).

Do not revert, stage or commit that working tree unless the user asks.

## Must-haves

1. Run the three gates from the repo root before calling work done:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --all-features
   cargo test --workspace --all-features
   ```

   Keep `--workspace`. See `lessons.md` for why CI may not cover the crates.
2. One GPUI type graph. `gpui` is `gpui-pre` at an exact pin, patched from
   `vendor/`. Every UI library must resolve to that same copy. Never add a
   second GPUI source, and never add upstream `ely-gpui-component` beside the
   pinned `gpui-agentation-ely`: two Ely copies register duplicate action names
   and panic at startup.
3. UI library order for new or replaced controls: published Corpora UI
   (`corpora_ui::design`), then GPUI Kit for what it lacks. Existing Ely
   controls (`corpora_ui::ely`) stay until migrated. New reusable UI follows
   `docs/component-promotion.md`.
4. Start work from `dev`. PRs target `dev` or a parent work branch, with a
   lowercase Conventional Commit title. `next` and `main` accept only the
   generated promotion drafts. Squash merge.
5. No credentials in the repo. The app may embed only the Supabase publishable
   key, never a service-role key. Gitleaks runs in pre-commit and in CI.
6. `AppConfig` is an on-disk schema. Add fields with `#[serde(default)]`;
   never rename or repurpose one.
7. `render()` is a pure projection. No `cx.notify()`, `subscribe`, `observe`,
   `spawn`, entity updates or I/O inside it. Store every `Task` or detach it.
   Use `WeakEntity` across awaits and treat a dropped entity as normal.
8. Follow the module layout: a parent `foo.rs` declares child modules and
   re-exports; each child file holds one item and starts with
   `use super::*;`. Tests sit beside the code as `foo.test.rs` or
   `foo.test/mod.rs`, wired with `#[cfg(test)] #[path = "..."]`.
9. Every `localize` literal must exist in `locales/en.yml`;
   `tests/qa_localization.rs` enforces it. `rust_i18n::i18n!` must stay at each
   crate root that uses it.
10. Every UI icon path resolves through the Reicon map. Add a mapping when a
    new control introduces an icon path; coverage tests reject unmapped ones.
11. Change `vendor/` only as `vendor/README.md` describes, and record what
    differs from the published package there.
12. UI changes end with the glitch check in `AGENTS.md`, in the rebuilt app
    from the edited checkout. Passing tests are not user acceptance.

## Keeping this current

Refresh the snapshot when pins move, a crate is added, or the Corpora UI work
merges. Commands, run from the repo root:

```sh
git --no-pager log --oneline -n 10
git --no-optional-locks status --short
git --no-pager diff --stat dev
grep -n 'gpui\|corpora_design\|rust-version' Cargo.toml
cat rust-toolchain.toml
ls crates docs .github/workflows
```

Update the table under "State of affairs", then the affected reference file.
Move a lesson out of `lessons.md` once the cause is gone, and correct `docs.md`
when a stale document is rewritten or deleted.
