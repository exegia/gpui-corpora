# Corpora GPUI

A native macOS workspace bootstrap using Ely's default components and theme,
with `gpui-router` for navigation. The attached design guides the title bar,
activity rail, overview cards, and status bar.

```sh
cargo run
```

Requires Rust 1.99.1 or newer. Runtime Metal shaders are enabled, so the build
does not require the full Xcode Metal toolchain.

On Linux, install the native dependencies listed in
[`scripts/install-linux-deps.sh`](scripts/install-linux-deps.sh). If Homebrew's
`pkg-config` is first on `PATH`, select the system executable so Cargo can find
the system font and display libraries:

```sh
export PKG_CONFIG=/usr/bin/pkg-config
cargo run --locked
```

Keep that variable set for direct Cargo commands, Clippy, and tests.
`just dev` selects `/usr/bin/pkg-config` automatically on Linux when available;
an explicit `PKG_CONFIG` setting takes precedence.

Automatic updates are disabled unless `GPUI_UPDATE_MANIFEST_URL` is set to a
release manifest URL at build time.

## Development watcher

Quit any running Corpora instance, then start dev mode:

```sh
just mac
# Equivalent alternatives:
just dev
python3 scripts/dev.py
```

Save changes in your editor (`Cmd+S` on macOS) to rebuild and restart the app.
The watcher covers `src/`, `crates/`, `locales/`, `assets/`, root Cargo files,
`build.rs`, and `rust-toolchain.toml`. It ignores build output and temporary
editor files, and groups rapid saves into one rebuild. A failed build leaves
the current app running; saving a fix retries it. Saves during a build trigger
another rebuild. Press `Ctrl+C` to stop the watcher and its app.

On macOS the watcher builds, signs, and launches `target/debug/Corpora.app` so
native notifications have the `com.corpora.app` identity. Unbundled launches
use in-app notifications when native delivery is unavailable.

`corpora_ui::ely` re-exports the pinned Ely snapshot (`gpui-agentation-ely`,
aliased as `ely-gpui-component`). App controls share one initialization, asset
source, theme, and focus system; linking a second Ely copy would register
duplicate GPUI actions.

The in-app annotation tools (`gpui-agentation`) are removed for now. To bring
them back, add the dependency, wrap window roots with `Agentation::root`, and
re-add `shell::dev_target` around the views you want inspectable.

## Window

The Ely title bar supplies native macOS traffic-light spacing and its built-in
`drag_region` for dragging and double-click zoom. The tab bar lists only
workspace tabs, with the New tab button after the last one. Route pages share
one view outside the tab bar, which the activity rail and sidebar navigate. Each
tab, and the route view, owns its retained pages, scroll position, sidebar
visibility, and inspector visibility and width. Closing the active tab shows its
neighbor, else the route view; with neither, the window is empty.

`routes::panes` sets which panes each page offers: sidebar, inspector, a second
content pane, and a bottom panel. Route pages keep the sidebar and inspector;
workspace tabs get all four. The sidebar has a fixed gap beside the workspace;
the inspector, second pane, and bottom panel have draggable splitters. All panes
share the same fill and inset shadows and round every corner except where they
meet the window's right edge. The title-bar controls animate their visibility
and respect reduced motion. Use Ctrl+B for the sidebar and Ctrl+Shift+B for the
inspector (Cmd on macOS).

The activity dock starts closed and uses Ely's `Dock` with a movable activity
panel. A splash window precedes the workspace, which briefly shows `Skeleton`
placeholders. Unconnected pages use `EmptyState`.

The menu-bar tray opens the workspace or navigates to its main sections.
Settings provides light/dark mode, connectivity previews, a loading preview,
and a native Dock badge preview. The status bar includes `OfflineIndicator`.
Connectivity defaults to offline; the preview does not detect network status.

## Routes

| Page | Path |
| --- | --- |
| Home | `/` |
| Explore / Search (index) | `/explore` |
| Explore detail | `/explore/detail/:type/:id` |
| Online corpus library | `/explore/library` |
| Explore viewer | `/explore/detail/:type/:id/viewer` |
| Projects / List (index) | `/projects` |
| Project detail | `/projects/detail/:projectId` |
| Create project | `/projects/create` |
| Statuses / List (index) | `/projects/statuses` |
| Licenses / List (index) | `/projects/licenses` |
| License detail | `/projects/licenses/detail/:licenseId` |
| Create license | `/projects/licenses/create` |
| Settings | `/settings` |
| Profile / Information (index) | `/profile` |
| Profile information | `/profile/information` |
| Profile authentication | `/profile/authentication` |

Unknown paths show a page-not-found state. All navigation shares the same
route tree, including when the activity dock is open.

The online corpus library and Profile Authentication pages support Apple, Google, or email
sign-in and browse owned corpora through the Corpora API. Shared-corpus
browsing requires an API deployment that exposes the shared-corpora route. The app
keeps the session in memory, so sign in again after quitting. Apple and Google
open the system browser and use an isolated callback on localhost port 5173.

Set `CORPORA_SUPABASE_PUBLISHABLE_KEY` to the project's publishable key at
runtime or build time. The default Supabase and API URLs point to the hosted
Corpora project; `CORPORA_SUPABASE_URL` and `CORPORA_API_URL` override them.
Never put a service-role key in the app.

Project/license creation and profile data remain placeholders. Project detail/create pages use Ely's
`PriorityIndicator` and interactive `StatusSelect`; changes stay in memory for
this session. No runtime metrics or saved records are simulated.

## Dependencies and checks

The app installs `corpora-ui 0.1.0` from crates.io as `corpora_design` because
`corpora_ui` already names the app's internal UI crate. Its `glass` feature is
enabled, with the pinned macOS renderer documented in [vendor/README.md](vendor/README.md).
GPUI Kit 0.10 and all controls share GPUI 0.3.12. The existing Ely and Specular
releases have local compatibility patches for those GPUI versions.

The application uses Kit's platform entry point and window root. Corpora UI
initializes Kit once and supplies runtime assets. The app asset router maps all UI
glyph paths to Reicon while retaining Ely fonts and non-icon images
for existing controls. Both themes and focus systems are initialized before any
window opens. This installs the published library without replacing existing
application controls.

```sh
cargo fmt --check
cargo check --locked
cargo build --locked
```

## GitHub automation

Rust CI checks formatting, Clippy, and tests on `dev`, `next`, and `main`.
Dependabot checks Cargo and GitHub Actions dependencies. The release flow is
`dev` → `next` → `main`; this repository does not use the template's Python
wheel or Make-based release pipeline.

Copilot agent jobs require the organization's **Allow use of Copilot CLI
billed to the organization** policy. See [.github/WORKFLOW.md](.github/WORKFLOW.md)
for configuration and verification commands.

### UI component policy

Use the published Corpora UI library for new controls, with GPUI Kit for
primitives and behaviors the library does not expose. Existing Ely components
remain during the incremental migration. See [the integration report](docs/corpora-ui-integration.md)
for the installed package, button migration, and verification scope.

## Shared component development

Follow [component promotion](docs/component-promotion.md): prove UI in the app,
promote accepted reusable components to Corpora UI, publish, then update the
app dependency and remove the prototype.
