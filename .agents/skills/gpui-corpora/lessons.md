# Lessons learned

Each entry states what happened or what constraint exists, then what to do.
Sources are the repo's own records: `docs/corpora-ui-integration.md`,
`vendor/README.md`, `docs/native-corpus.md`, manifest comments and code
comments. Entries marked "inference" were reasoned from the code on 2026-11-25
and not observed.

## Dependencies and the GPUI type graph

- **Two copies of a UI library break the app.** A second Ely copy duplicates
  theme globals and GPUI action names and panics at startup. A second GPUI
  source is a different, type-incompatible crate. Keep exact `=` pins, keep one
  source per library, and re-export through `corpora_ui` (`ely`, `design`).
- **Upgrading GPUI means upgrading everything at once.** Moving from 0.3.8 to
  0.3.12 required Kit 0.10, the Rust 1.99.1 toolchain, re-applying the glass
  backdrop pass to the new GPUI sources, and vendoring Ely and Specular to raise
  their GPUI pins. Plan it as one change and follow the procedure in
  `vendor/README.md`.
- **Vendored crates are temporary overrides.** Remove the Ely and Specular
  copies when upstream releases support the pinned GPUI. Keep the list of
  differing files in `vendor/README.md` exact, because the next upgrade diffs
  against it.
- **The package alias matters.** `corpora-ui` on crates.io is imported as
  `corpora_design` because `corpora_ui` is the internal crate. Do not rename
  either without updating both.
- **A local path override for Corpora UI is a development check only.** The
  final app must resolve it from the registry at an exact version.
- **`Cargo.lock` lists a `gpui-fast` family** through Kit 0.10.
  `cargo tree -i gpui-fast` printed nothing for the macOS host, so it is not in
  that build graph. Do not read its presence in the lockfile as a second GPUI.
- **`ashpd` uses `async-io`, not tokio.** `notify-rust` forces zbus with
  async-io, and zbus forbids enabling both.
- **`keyring` has store features for Apple and Windows only.** A platform
  without its store feature falls back to keyring's mock: writes vanish and
  reads miss. Secure storage on Linux needs a store feature before it can be
  relied on.

## Corpora UI, Kit and Ely

- **The published `Button::tooltip` sets a description, not the accessible
  name.** Icon-only controls therefore use Kit's button through
  `corpora_ui::atoms::button::icon_button`, which sets `accessibility_label`.
  An activation and accessibility test caught this.
- **Four places keep Kit buttons on purpose:** icon-only controls, breadcrumb
  triggers and picker rows (externally managed focus and expanded state),
  tab-close controls (active-tab-only keyboard stops and event isolation), and
  the EPUB notification action. Leave them until the published API exposes the
  hooks.
- **Kit's `transparent` token carried a ten percent shadow in the app theme,**
  so Ghost buttons were not transparent at rest. It is now zero alpha. A
  rendered regression covers rest, hover and pointer exit in both themes.
- **Kit Ghost controls read the generic secondary foreground.** Filled
  Secondary buttons use Kit's button-specific roles so that Ghost labels stay
  readable. Changing the generic role turned Ghost labels black in dark mode.
- **Ghost hover uses Kit's accent role.** It now paints neutral foreground at
  8% alpha, 12% when pressed. Primary and selection roles keep the primary
  color.
- **The published glass default is tinted.** `glass_button_spec` passes a
  zero-alpha tint to keep blur and refraction without the purple cast.
- **A glass gain below 1.0 darkens a white tint to gray in light mode.** The
  button preset multiplied backdrop brightness by 0.549. Workspace tabs use gain
  1.0 in both themes with a white tint.
- **Inactive tabs paint no glass,** including on hover, once selection motion
  settles. Only the active tab is glass.
- **Install the theme palettes before setting the mode.** `set_mode_now` cancels
  the palette fade and jumps to the new palette. Sync Kit's theme after every
  appearance change, or Kit roots, popovers and tooltips keep stale colors and
  fonts.
- **Pointer activation follows Kit:** a click does not move keyboard focus.
  Enter and Space activate after focus reaches the button by keyboard.

## Icons and assets

- **Runtime SVG rasterization of the Reicon glass exports was too slow.** Eight
  exports took 77.66 seconds in a debug test build, and selected icons appeared
  late or not at all. They are pre-rendered 96px PNGs now. Rasterize offline;
  do not add heavy SVG filters to startup or navigation.
- **Give images stable IDs.** GPUI keeps loading state per ID, so the first
  load repaints the icon without a second click.
- **Unknown icon paths must not fall back silently.** All UI glyph paths go
  through the Reicon map and coverage tests check every bundled path. Brand
  marks keep their own fill and weight.
- **One asset source for the app.** `corpora_ui::assets::Assets` is passed to
  the application once. A second source would split fonts and icons between
  control stacks.

## GPUI behavior

- **Router hooks need a laid-out tree.** `Workspace` stores a `pending_path` and
  applies it after the routes render, rather than navigating during
  construction.
- **Events queued before the window exists are drained on open.** Startup deep
  links are emitted before the workspace is created and drained with
  `cx.defer`.
- **`AsyncApp::update` is infallible in this GPUI snapshot.** The fallible
  boundary is the entity handle: `WeakEntity::update` returns `Err` once the
  entity is released. Use `.ok()` there; never `unwrap` after an await.
- **Supersede work by generation, not by entity liveness.**
  `native_corpus::Requests` hands out a generation and a cancellation flag;
  completions with an old generation are dropped. Reuse that pattern for any
  operation a newer request replaces.
- **Not everything can be interrupted.** Context-Fabric search honors the
  interrupt hook. Initial TF compilation and text rendering do not, so their
  results are discarded after the call returns, and a cache already written
  stays written.
- **Blocking work goes to a worker.** Corpus operations use
  `cx.background_spawn`; the connectivity probe uses a tokio blocking thread;
  error reports are persisted off the UI thread.
- **Bind shortcuts with `secondary-`.** `cmd-` maps to the Windows key on
  Windows and is mostly intercepted by the OS.
- **Global-hotkey and tray callbacks run off the GPUI thread.** `AsyncApp` is
  not `Send`, so those threads forward through a channel instead of calling
  `cx.update`.
- **Only render-originating panics swap in the error boundary.** Panics from
  background tasks or init must not.

## Process, files and security

- **Reload after `run` returns.** The relaunch happens once the app's stack
  frame has unwound, so the instance mutex is released and no App borrow is
  live. Never spawn the new process from the `Restart` handler.
- **The crash marker lives in the app data directory, never in `$TMPDIR`,** and
  is written by replacing the path, so a planted symlink is not followed. The
  single-instance socket likewise lives in an app-owned 0700 runtime directory.
- **Config writes are debounced, atomic and compared.** An unchanged update
  skips the write. `force_save` at quit drops the debounce task first so it
  cannot commit stale bytes afterwards. A corrupt or oversized state file is
  quarantined and defaults are used.
- **Hold the logging `WorkerGuard` for the app's lifetime.** Dropping it stops
  the non-blocking writer.
- **Updater checks fail closed.** A manifest without a signature never
  installs, signature mismatches are not retried, and the download file name is
  reduced to its last segment so it stays inside the updates directory.
- **Service URLs are validated.** `corpus_client` accepts HTTPS, or HTTP on
  localhost, and rejects URLs with credentials, a query or a fragment.
- **The sign-in session is kept in memory only.** Users sign in again after
  quitting. The OAuth callback listens on localhost port 5173, which collides
  with a Vite dev server on its default port (inference).

## EPUB sidecar

- **Set `PYTHONDONTWRITEBYTECODE=1`.** Writing bytecode into the app bundle
  invalidates its code signature. `PYTHONNOUSERSITE=1` keeps the user's Python
  packages out.
- **An unknown outcome is not a failure.** If the sidecar stops before
  reporting a result, files may remain at the staging path. Do not delete them
  and do not retry into the same destination.
- **Lost frame boundaries end the session.** After an invalid frame the sidecar
  must be shut down.
- **The event channel is bounded** so a stalled consumer applies backpressure
  instead of buffering. Reported issues are capped and de-duplicated.
- **Dropping `Sidecar` closes stdin,** which asks it to cancel and exit, then
  kills it after a short grace period.
- **The runtime is macOS and Linux only.** Bundle lookup paths on Linux still
  use the template name `lib/gpui-starter/corpora-tools`.

## CI, release and repo hygiene

- **CI may not exercise the nine crates (inference).** `ci.yml` runs
  `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test`
  without `--workspace`. The root manifest is also a package and sets no
  `default-members`, so Cargo selects only the root package for those commands.
  Run the local gates with `--workspace` and do not count on CI to catch a
  crate-level test or lint failure. Confirm against a CI log before changing
  the workflow.
- **CI runs on macOS only.** Linux and Windows code paths are compiled by
  nobody in CI.
- **Local clippy passing is not CI clippy passing.** CI adds `-D warnings`.
  Run `cargo clippy --workspace --all-features -- -D warnings` before pushing.
- **`src/tests/` is dead code.** It holds 52 tracked template tests that refer
  to `gpui-form`, Kit 0.7.3 and `gpui-starter://`. Nothing declares the module
  and Cargo only discovers `tests/*.rs` at the package root. Do not add tests
  there or cite them as coverage.
- **`.agents/` and `.claude/` are gitignored.** Skills under them, this one
  included, stay local to the checkout. `skills-lock.json` is tracked.
- **Template names survive in working code:** the `GPUI_UPDATE_MANIFEST_URL`
  build variable, `gpui-starter` in Linux bundle paths, and strings in
  `locales/en.yml` for pages that no longer exist. Rename deliberately, with
  the scripts and tests that depend on them, not in passing.
- **Automatic updates are off unless `GPUI_UPDATE_MANIFEST_URL` is set at build
  time.** The packaging scripts require it for tarball, AppImage and Windows
  builds and require it unset for deb, rpm and Flatpak.
- **Release packaging has not been adapted to Corpora.** The `justfile` release
  recipes and `docs/releasing.md` target the template's fork and workflow. The
  repo's actual pipeline is the `dev` to `next` to `main` promotion in
  `.github/`.

## Validation habits

- **Record what ran and what did not.** The integration notes list every check
  and name the gaps: arbitrary tab overflow, drag-resizing during motion, a
  production-sized corpus, exhaustive route coverage. Do the same.
- **A CPU or memory sample after interaction is a spot check,** not a
  benchmark. Say so.
- **Tests passing does not close a user-reported issue.** The cursor arrow and
  flicker report stayed open after tests and a native probe both passed.
- **Remove temporary probes** once they have answered the question.
- **Stop native QA when the user is interacting with the app,** and report what
  was left unchecked.
