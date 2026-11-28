# Crates, layering and runtime flow

Paths are relative to the repo root. Sizes are Rust files and lines on
2026-11-25, tests included, and only show relative weight.

## Workspace

`Cargo.toml` is both the workspace manifest and the `gpui-corpora` package.
Members are the root package plus nine crates under `crates/`. Each crate's
library root is `src/<crate_name>.rs`, not `lib.rs`. Lints and versions come
from the workspace. `vendor/*` is excluded from the workspace and wired in
through `[patch.crates-io]`.

## Crates

| Crate | Workspace deps | Size | Owns |
| --- | --- | --- | --- |
| `corpora_foundation` | none | 57 files, 763 lines | `AppError` and severity, `EventId`/`TaskId`, `AppTimestamp`, input validation. Route path constants (`navigation::HOME`, `EXPLORE`, ...), the `SECTIONS` shortcut order, and `corpora://` deep links (`parse_deep_link`, `to_url`, `VALID_HOSTS`). |
| `corpora_conversion` | none | 7 files, 1,541 lines | EPUB tooling: `EpubTools` discovery in the app bundle, the `Sidecar` process, protocol version 1 wire types, and `EpubJob`, which folds sidecar events into a `JobResult`. No GPUI dependency. |
| `corpora_persistence` | none | 13 files, 301 lines | SQLite schema migrations (`db_migrations::run_migrations`). |
| `corpora_platform` | foundation | 106 files, 2,608 lines | OS integration: `AppPaths` (`com.corpora.Corpora` project dirs, `state.json`), single instance plus newline-JSON IPC over a local socket, process reload, environment, a feature-gated WebSocket client, Windows deep-link registration and toast identity. Also `runtime::capabilities` (`CapabilityRegistry`) and `runtime::events` (`AppEventQueue`). |
| `corpora_ui` | none (external UI libraries only) | 45 files, 6,097 lines | The app's UI layer. Re-exports Ely as `ely` and published Corpora UI as `design`. `assets::Assets` is the single asset router. `atoms` (button re-export and `icon_button`, tab, badge), `composed::breadcrumb`, `styles` (TOML-driven palette, Default theme, Kit sync, Manhattan UI font), `ui` (glass, material, layout surfaces, toasts). |
| `corpora_runtime` | conversion, foundation, platform, ui | 122 files, 2,507 lines | Leaf services: accessibility, connectivity, i18n, secure storage (keyring), session, streaming, background tasks (including EPUB conversion), telemetry (`otlp` feature), the shared tokio runtime. |
| `corpora_config` | foundation, platform, runtime, ui | 236 files, 5,204 lines | Persisted `AppConfig` store with debounced atomic writes and quarantine of bad files, config validation lints, config migrations, locale, theme mode, notifications (service, per-platform backends, inbox), the undo stack, Windows toasts. |
| `corpora_services` | config, foundation, persistence, platform, runtime | 206 files, 5,409 lines | Lifecycle (panic hook, crash marker, stages), SQLite storage, crash reports, error surface, desktop actions, logging, first run, the signed-manifest updater, `corpus_client` (Supabase and Corpora API), `native_corpus` (Context-Fabric). |
| `corpora_shell` | config, foundation, platform, runtime, services, ui | 173 files, 10,858 lines | The app UI: `Workspace`, chrome, workspace tabs, the route tree, pages, the Settings window, actions, keys, window creation, the command registry, global shortcuts, the tray icon. |
| `gpui-corpora` (root, `src/`) | all nine | 70 files, 2,497 lines | `main.rs` shim, `entry::bootstrap`, `app::init`, native menus, tray, splash. `lib.rs` is a facade that re-exports the crates under flat paths. |

Dependencies point one way: foundation, conversion and persistence at the
bottom; platform; ui; runtime; config; services; shell; the root package on top.
A change that needs an upward dependency belongs in a higher crate or needs an
event through `AppEventQueue`.

### Flat `crate::` paths

Each crate root re-exports the modules of the crates below it with
`pub(crate) use`, so code everywhere writes `crate::events`,
`crate::app_state`, `crate::navigation`, `crate::tasks` and so on. Follow that
convention instead of importing `corpora_platform::runtime::events` directly.
When a module moves between crates, update these re-export blocks in every crate
above it and in `src/lib.rs`, `src/services/mod.rs` and `src/platform/mod.rs`.

Aliases worth knowing: `app_state` is `corpora_config::state::config_store`,
`config_migrations` is `state::migrations`, `views` is
`corpora_shell::features::pages`, `shortcuts` is
`corpora_shell::platform::input::shortcuts`.

### Features

| Feature (root) | Forwards to | Effect |
| --- | --- | --- |
| `otlp` | `corpora_runtime/otlp` | OTLP telemetry export over HTTP/Protobuf |
| `websocket` | `corpora_platform/websocket` | Real tokio-tungstenite client instead of the `FeatureDisabled` stub |
| `notifications-portal` | `corpora_config/notifications-portal` | XDG Desktop Portal notification backend for Flatpak and Snap |

## UI libraries and how they connect

- `gpui` is the package `gpui-pre` `=0.3.12`, patched to `vendor/gpui-pre` and
  `vendor/gpui-pre-apple`. The vendored copy adds a backdrop pass so glass can
  bend and frost what is behind it. Only Metal implements it; other renderers
  fall back to a translucent fill.
- `gpui-kit` `=0.10.0` supplies the platform entry point, window root and
  primitives.
- `corpora_design` is the published `corpora-ui` `=0.1.0`. The alias exists
  because `corpora_ui` already names the internal crate.
- `ely-gpui-component` is the package `gpui-agentation-ely` `=0.1.1`, vendored
  with its GPUI pins raised to 0.3.12.
- `gpui-specular` `=0.1.0`, vendored for the same reason.
- `gpui-router` is pinned to a git revision with the `gpui-pre` feature.

`corpora_ui::assets::Assets` routes `icons/*.svg` to generated Reicon glyphs,
serves pre-rendered Reicon glass images, then falls back to Ely assets and
finally to published Corpora UI assets.

## Startup

`src/main.rs` calls `gpui_corpora::entry::bootstrap()`
(`src/entry/bootstrap.rs`):

1. `single_instance::preflight()`. A second launch forwards its payload to the
   first instance and exits.
2. `gpui_kit::application().with_assets(corpora_ui::assets::Assets).run(...)`.
3. Inside `run`: `corpora_design::init`, `corpora_ui::ely::init`, brand fonts
   (Caudex), UI fonts (Manhattan UI), the Ely inspector in debug builds,
   `gpui_router::init`, `app::init`, `app::menus::init`.
4. Install the single-instance listener, queue any startup deep link, open the
   splash, then the workspace window and tray after about 400 ms.
5. When the last window closes, dispatch `Quit`.
6. After `run` returns, perform a requested reload.

`app::init` (`src/app/init.rs`) order: panic hook, config store, crash marker,
logging, Windows deep-link registration, capabilities, locale, theme (install
palettes, then set the mode, then sync Kit), theme and locale actions, the
event queue, runtime services (tasks, error surface, undo, shortcuts, tokio,
connectivity, desktop actions, accessibility, secure storage, session, storage,
DB migrations, telemetry), crash reports, notifications, updater, key bindings,
then the `Quit`, `Restart`, `About`, `OpenDiagnostics` and `ExecuteCommand`
handlers. Later steps depend on earlier ones; add new services in the
`runtime_services_init` block unless they need something later.

`Quit` flushes window bounds, drains tasks for up to five seconds, then shuts
services down in order and removes the crash marker. `Restart` sets the reload
flag and goes through the same `Quit` path.

## Workspace, tabs and routing

- `corpora_shell::shell::Workspace` (`crates/corpora_shell/src/shell/workspace.rs`)
  owns the dock, toaster, tabs, palette state and subscriptions. It observes
  `AppEventQueue` and drains it in `drain_events`.
- Navigation from anywhere is `events::emit(AppEventKind::Navigate(path), cx)`.
  Deep links arrive as `DeepLinkReceived`, second-instance commands as
  `RemoteCommand`.
- `WorkspaceTabs` holds the listed tabs plus one unlisted route view that all
  route pages share. Tab paths start with `/tabs/new/`. In debug builds `/ui` is
  a pinned tab.
- Each tab, and the route view, owns a `TabWorkspace`: its retained `Pages`
  entities, pane visibility, inspector width, split state and scroll handles.
- The single route tree is `routes::view` (`crates/corpora_shell/src/routes/view.rs`).
  Retained pages are selected from the active tab's `Pages`; stateless pages
  are plain functions in `crates/corpora_shell/src/pages/`.
- `routes::panes` decides which panes a path offers. Route pages get sidebar and
  inspector; workspace tabs also get the split and bottom dock.
- `/settings` paths never render in the workspace. `Workspace::navigate` opens
  the Settings window instead.
- The `/ui` showcase routes (button, glass, breadcrumb) exist only with
  `debug_assertions`.

## Feature code locations

| Feature | Service | UI |
| --- | --- | --- |
| Local corpus (Context-Fabric) | `crates/corpora_services/src/native_corpus.rs` | `crates/corpora_shell/src/pages/native.rs` |
| Online library and sign-in | `crates/corpora_services/src/services/corpus_client.rs` | `crates/corpora_shell/src/pages/corpus.rs` (`CorpusPage`, `CorpusSession` global) |
| EPUB conversion | `crates/corpora_conversion/`, `crates/corpora_runtime/src/services/tasks/` | `ConvertEpub` command, task notifications |
| Settings window | `corpora_config` state | `crates/corpora_shell/src/features/pages/settings/`, `app/window/open_settings_window.rs` |
| Commands and palette | `crates/corpora_shell/src/services/commands/` | `shell/open_palette.rs`, `src/app/menus/` |
| Chrome (title bar, tabs, rail, panels, status) | n/a | `crates/corpora_shell/src/shell/chrome/`, `shell/status/` |
| Theme | `crates/corpora_ui/src/themes/*.toml`, `styles/` | `corpora_config::app::theme` |

Context-Fabric is `context_fabric_core`, pinned by git revision in the
workspace manifest. The EPUB runtime is built by
`scripts/build-epub-runtime.sh` from pinned `corpora-core` and `corpora-cli`
commits and CPython 3.13.

## Tests

- Unit and rendered tests live beside the code in each crate.
- Root integration tests are `tests/corpora_ui_package.rs`,
  `tests/e2e_lifecycle.rs` and `tests/qa_localization.rs`.
- A local corpus fixture is at `crates/corpora_services/tests/fixtures/native`.
- Examples: `crates/corpora_ui/examples/tabs_glass_preview.rs` and
  `crates/corpora_shell/examples/settings_preview.rs`.
- Release workflow tests: `python3 -m unittest discover -s .github/scripts/tests -v`.
- `src/tests/` is not compiled. See `lessons.md`.
