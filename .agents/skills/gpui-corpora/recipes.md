# Recipes

Current paths for common changes. `CONTRIBUTING.md` and `docs/architecture.md`
describe these steps with template-era paths (`src/features/pages/`,
`src/shell/sidebar.rs`, `MacosClassic`) that no longer exist. Use this file.

Read the neighboring files before writing; match their imports and layout.

## Run and iterate

```sh
just dev          # or: just mac, python3 scripts/dev.py
```

The watcher rebuilds and restarts on saves under `src/`, `crates/`, `locales/`
and the root Cargo files. On macOS it builds and signs
`target/debug/Corpora.app` so native notifications get the `com.corpora.app`
identity. Quit any running Corpora first: the app is single-instance.

`just fmt` rewrites files (sort-derives, rustfmt, taplo, rumdl). It is not the
format check. `just clean -n` previews a reset; `just clean` prompts before
touching app state.

On Linux set `PKG_CONFIG=/usr/bin/pkg-config` for direct Cargo commands when
Homebrew's `pkg-config` is first on `PATH`. `just dev` does this itself.

## Add a route and page

1. Decide whether the page keeps state.
   - Stateless: add a function in `crates/corpora_shell/src/pages/<name>.rs`,
     then declare and re-export it in `crates/corpora_shell/src/pages.rs`.
   - Retained: add the view type, add an `Entity` field to `Pages` in
     `crates/corpora_shell/src/shell/pages.rs`, and construct it in
     `TabWorkspace::new` (`crates/corpora_shell/src/shell/tab_workspace.rs`).
     Each tab gets its own instance.
2. Add the `Route` in `crates/corpora_shell/src/routes/view.rs`. Retained pages
   use the `page(|p| p.<field>.clone().into_any_element())` helper, which also
   calls `prepare_route`.
3. For a new top-level section, also:
   - add a path constant under `crates/corpora_foundation/src/navigation/` and
     re-export it in `navigation/mod.rs`;
   - add the host to `VALID_HOSTS` in `navigation/deep_link/valid_hosts.rs` so
     `corpora://<host>` parses;
   - add it to `SECTIONS` in `navigation/sections.rs` if it should take a
     `secondary-<digit>` shortcut (the first nine are bound);
   - map it in `crates/corpora_shell/src/routes/section.rs`;
   - give it panes in `crates/corpora_shell/src/routes/panes.rs` if the default
     sidebar plus inspector is wrong.
4. Update the route table in `README.md`.
5. Navigate with `events::emit(AppEventKind::Navigate(path), cx)` or
   `Workspace::navigate`.

## Add a command

All under `crates/corpora_shell/src/services/commands/`:

1. Add the variant to `CommandId` in `command_id.rs`.
2. Add a `command(...)` entry in `registry.rs` with title and subtitle keys and
   an icon.
3. Add the title and subtitle keys to `locales/en.yml`.
4. Handle it in `execute.rs`. Report failures through `report_error`.
5. Add availability logic in `availability.rs` if it can be disabled.
6. For a shortcut, bind it in `src/app/init.rs` with
   `corpora_ui::ely::key_binding`. Use the `secondary-` modifier (cmd on macOS,
   ctrl elsewhere), not `cmd-`. Shared keystroke constants live in
   `crates/corpora_shell/src/app/keys/`. OS-global hotkeys live in
   `crates/corpora_shell/src/platform/input/shortcuts/`.

`ExecuteCommand` checks availability before calling `execute`.

## Add a locale

Only `locales/en.yml` exists. `zh-CN` is an accepted locale value with no
catalog, so it renders the English fallback.

1. Add `locales/<code>.yml` with the keys of `en.yml`. The `rust_i18n::i18n!`
   macro at the crate roots embeds every file in `locales/`.
2. Add a constant beside `locale_en.rs` in
   `crates/corpora_config/src/app/locale/` and re-export it.
3. Add it to `KNOWN_LOCALES` in
   `crates/corpora_config/src/state/config_validation/known_locales.rs`.
4. Extend the locale check in `AppConfig::normalized`
   (`crates/corpora_config/src/state/config_store/app_config.rs`). Unknown
   locales reset to English on load.
5. Add it to the language menu (`src/app/menus/language_menu.rs`) and the
   Settings page.

## Change a theme color

No color values live in Rust.

1. Edit `crates/corpora_ui/src/themes/default.toml`. Each role references a
   `scale.step` or named color from `themes/palette.toml`, or a raw `#rrggbb`.
2. Add scales or named colors in `themes/palette.toml`.
3. `styles/palette.rs` builds the Ely palettes; `styles/kit.rs` adapts them to
   Kit's component tokens. Change `kit.rs` when a Kit role needs a different
   mapping.
4. Run the `corpora_ui` tests (`palette.test.rs`, `tokens.test.rs`) and check
   both themes in the app.

`DefaultTheme::install` must run before `Theme::set_mode_now`, and
`sync_kit_theme` after a mode change. `src/app/init.rs` shows the order.

## Add an icon

1. Add the legacy path stem and its Reicon export to `scripts/reicon-map.json`.
   Suffix `:F` selects the filled drawing, `|Slash` an off state,
   `|badge:Name` a state symbol.
2. Regenerate with
   `node scripts/reicon.mjs /path/to/reicon/package /path/to/reicon-brands/package`
   using the pinned `reicon` 1.2.5 and `reicon-brands` 1.0.2 npm packages.
   `crates/corpora_ui/src/assets/reicon.rs` is generated; do not edit it.
3. For an icon-only button use `corpora_ui::atoms::button::icon_button(id, name, label)`.
   It sets the accessible name, which the published `Button` cannot.

See `crates/corpora_ui/assets/reicon/README.md` for provenance.

## Add a button or other control

- Labelled button: `corpora_ui::atoms::button::Button` (the published
  component). The default is neutral Outline; pick Primary or Secondary
  explicitly.
- Glass: start from `glass_button_spec(cx)`, which is untinted. Call
  `.tint(color)` only for an intended tint.
- A control Corpora UI lacks: build it from GPUI Kit. Prototype in the app,
  then follow `docs/component-promotion.md`.
- Do not add new Ely controls.

## Add a persisted setting

1. Add the field to `AppConfig` with `#[serde(default)]` or a default function,
   and to `Default`.
2. Mutate only through `app_state::update_config(cx, |config| ...)`. Writes are
   debounced and atomic; `force_save` runs at quit.
3. Add a lint in `crates/corpora_config/src/state/config_validation/` if the
   value can be invalid.
4. Add a migration in `crates/corpora_config/src/state/migrations.rs` only when
   an existing field changes meaning.

## Add a database migration

Append to `MIGRATIONS` in
`crates/corpora_persistence/src/persistence/sqlite/db_migrations/migrations.rs`.
`app::init` runs them at startup once storage is available.

## Add a crate

```sh
./scripts/new-crate.sh corpora_<name>
```

It creates `crates/<name>/` with the standard manifest and
`src/<name>.rs`. Then add the crate to `[workspace] members` and
`[workspace.dependencies]` in the root `Cargo.toml`, and add the flat
re-exports described in `crates.md`. Add a crate only when a second consumer
or a real layering need exists.

## Add a test

- Put it beside the code: `foo.test.rs`, or a `foo.test/` directory with one
  test per file and a `mod.rs`. Wire it from the parent with
  `#[cfg(test)] #[path = "foo.test.rs"] mod tests;`.
- GPUI tests use `#[gpui::test]` with `TestAppContext`. Enable `test-support`
  on `gpui` or `gpui-kit` in the crate's dev-dependencies.
- Advance the test clock for motion checks instead of sleeping.
- Cross-crate tests go in the root `tests/` directory.

## Try the local corpus feature

Open `crates/corpora_services/tests/fixtures/native` from Explore. The first
verse reads "hello world"; the search `word word=hello` finds it and
`word word=absent` returns nothing.

## Run the online features

Set `CORPORA_SUPABASE_PUBLISHABLE_KEY` at runtime or build time.
`CORPORA_SUPABASE_URL` and `CORPORA_API_URL` override the hosted defaults and
must be HTTPS, or HTTP on localhost. Apple and Google sign-in open the system
browser and return to a callback on localhost port 5173.

## Build the EPUB runtime

`scripts/build-epub-runtime.sh` builds it into `target/` on macOS or Linux and
needs `cargo`, `uv` and `git`. `scripts/create-release-app.sh` copies it into
`Contents/Resources/corpora-tools`. `scripts/macos-dev-app.sh` has no EPUB
step, so expect the conversion command to report the runtime as unavailable in
a plain dev bundle (inference from the scripts).
