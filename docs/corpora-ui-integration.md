# Corpora UI integration

The app installs the published `corpora-ui =0.1.0` as `corpora_design`, with
`glass` enabled. The alias avoids the app's existing `corpora_ui` crate name.
All controls share GPUI Kit 0.10 / GPUI 0.3.12. Rust 1.99.1 is required.

Startup installs the app asset router (Reicon glyphs, published assets, and legacy fonts/images)
and calls `corpora_design::init` once. Existing app theme synchronization and
remaining Ely controls stay during the incremental migration. Renderer provenance and
Ely/Specular compatibility patches are recorded in `vendor/README.md`.

## Verification

- Workspace compile check with all features: passed.
- Formatting check: passed.
- Signed macOS development bundle: built and opened from this checkout.
- Clippy (`--workspace --all-features -- -D warnings`): passed.
- Four focused inspector tests passed after fixing the resize drag payload
  type expected by Kit 0.10. Before button migration, all 364 tests passed
  with two ignored.
- Live startup, command palette via Cmd+K, UI tab navigation, two temporary
  tabs created/closed with neighbor restoration, rapid sidebar/inspector
  toggles, light/dark mode and half-width/restore window actions: passed.
- Glass probe visibly refracts and blurs text in light and dark modes.
- One idle process sample after interaction reported 0.0% CPU and approximately
  178 MiB RSS; this is a spot check, not a performance benchmark.

These integration checks preceded the button migration below. Full corpus
import, authentication, all animation timing, reduced-motion behavior and every
route were not exhaustively retested.

## Button migration

App-owned labelled page, settings, diagnostics, notification-page and sidebar
action buttons now use the published Corpora UI `Button`.
The local `atoms::button` module reexports that type; it no longer implements
its own renderer. The playground and glass settings use the same published
component. Title-bar and activity-rail icon buttons use Kit with explicit
accessible names. Legacy Ely/Kit icon names resolve to Reicon drawings through the shared app asset router. Action handlers, stable IDs, disabled states and loading
states are retained. The published neutral Outline default replaces Ely's
Secondary default; selected controls explicitly choose Primary or Secondary.

Use Corpora UI for new components and GPUI Kit for missing primitives. Ely
remains for existing controls during incremental migration. Four integration
boundaries intentionally retain Kit buttons:

- Icon-only controls: published `Button::tooltip` sets a description, not the
  accessible name. The app uses Kit with `accessibility_label` until the public
  package exposes that hook. An activation/accessibility test caught this gap.
- Breadcrumb triggers and picker rows need externally managed focus and
  expanded/menu semantics.
- Tab-close controls need active-tab-only keyboard stops and event propagation.
- The EPUB notification API requires a concrete Kit button for its action.

The published button does not expose those hooks. These controls remain
functional; a later package API addition can remove the boundary. Pointer
activation follows Kit conventions and does not move keyboard focus; Enter
and Space activate after keyboard focus reaches the button. Theme-picker
radio cards, tab selection and notification rows retain their own semantics.

Button migration verification:

- Formatting, workspace Clippy with warnings denied and the workspace tests
  pass: 304 tests passed, two ignored. The old renderer's implementation-specific
  tests were replaced by published-component interaction coverage.
- All seven variants activate by pointer and by Enter/Space after keyboard
  focus. Disabled/loading controls reject activation and recover. Accessible
  names are checked for labelled buttons and the Kit icon fallback.
- The app theme previously assigned ten-percent shadow to Kit's `transparent`
  token. It now uses zero opacity. A rendered regression checks both published
  ghost and Kit icon buttons at rest, hover and pointer exit in both themes.
- Native checks before that theme correction passed Home-to-Explore navigation,
  opening the authentication form without submitting it, UI playground variant
  selection, loading blocking repeat activation, disabled state and recovery,
  and the command palette through Cmd+K. Both themes were opened.
- Fresh signed-app screenshots verify transparent ghost rest states in both
  themes and dark hover feedback. The inspector icon still toggles its panel.
- Kit icon controls now explicitly request a hand cursor; published labelled
  controls already do. Rendered-control and full-workspace cursor tests verify
  the hand after entry, stationary repaint and the tooltip delay. A small
  test-support-only accessor in vendored GPUI exposes the selected cursor.
- A temporary native probe compared the requested GPUI cursor with macOS's
  current cursor. Both remained PointingHand over the large preview, inspector
  icon and ghost example, including pointer entry without clicking. The probe
  was removed after inspection. This sampling did not reproduce the user's
  reported arrow/flicker; that issue remains open pending the specific failing
  control or movement sequence. Do not treat passing tests as user acceptance.

See [component promotion](component-promotion.md) for the agreed process for
prototyping new UI in the app and replacing it with a published library component.


## Screenshot feedback and Reicon migration — 2026-11-25

Primary and Destructive buttons use white foregrounds in both appearances.
Secondary is white with black foreground in dark mode, and black with white
foreground in light mode. Filled Secondary uses Kit's button-specific roles;
the generic secondary foreground remains neutral because Kit Ghost controls
also read it. Native QA caught and corrected black Ghost labels/icons in dark
mode during this change. The regression test checks that separation.

The app's shared `glass_button_spec` passes an explicit zero-alpha tint through
the published 0.1.0 API. Both Glass examples use it, preserving blur/refraction
without the purple tint. Call `.tint(color)` for an intentional tint. Matching
untinted defaults and palette fixes are prepared locally in the Corpora UI
repository for a future release; this app still consumes crates.io 0.1.0.

All 358 known Ely/Kit/Corpora UI glyph paths now resolve to Reicon through
`corpora_ui::assets::Assets`. Existing published Reicon drawings are reused;
197 additional drawings are embedded from pinned `reicon` 1.2.5 and
`reicon-brands` 1.0.2 packages. Five inline Settings SVGs now use the same
router. Corpora branding, app icons and appearance-preview artwork remain
separate assets. Some legacy concepts use equivalent or combined Reicon
symbols; on/off and operation distinctions have explicit coverage. See the
[asset provenance and regeneration instructions](../crates/corpora_ui/assets/reicon/README.md).

Validation on the final signed development app:

- `cargo fmt --all -- --check`, workspace Clippy with warnings denied, and
  `cargo test --workspace --all-features` passed: 307 passed, two ignored.
  Asset coverage includes all mapped glyphs and the five Settings paths.
- The button route test verifies zero-alpha glass tint in both appearances;
  theme tests check white Primary/Destructive foregrounds and inverted Secondary.
- Native screenshots verified all seven button variants in light and dark,
  readable Ghost labels/icons, and no purple tint on the Glass sample/preview.
  Clicking Primary and Glass previews advanced the activation count from 0 to 2.
- Native inspection verified Reicon glyphs in the toolbar, activity rail, tabs,
  and all Settings tabs/header in both appearances. Settings opening/closing,
  theme switching and UI-tab navigation worked. The app was left open in dark.
- In the library repository, `cargo test -p corpora-ui --features glass` passed
  (131 passed, 73 ignored including documentation examples), with formatting
  and diff checks passing. The new library defaults are not published yet.

This pass covers the screenshot feedback and icon migration. It does not close
the previously reported cursor issue or claim every app route was visually
inspected; generated asset coverage checks the full icon inventory.

## Active tabs and selected navigation feedback (2026-11-25)

Active horizontal tabs now use the same untinted Corpora UI Glass specification
as the button example, with a filled Reicon Window. Tabs reserve a 9rem minimum
width (144 logical px at default zoom), at least 12px between label and close
hitbox, and a smaller 10px filled Reicon X. Tab selection, close-button event
isolation and keyboard handling remain covered by the tab tests.

Panel visibility toggles stay Ghost in both states. Activity-rail buttons also
stay Ghost; selected Home, Explore, Projects and Profile use the official Reicon
glass exports colored with the app primary palette. SVG sources, MIT notice,
provenance and regeneration tools live under `assets/reicon-glass` and `scripts`.
The selected icons load pre-rendered 96px PNGs to preserve colored engraving
without running expensive SVG morphology filters during navigation. Native
light-mode QA caught delayed/missing selected images with the original runtime
SVG path; a GPUI rasterization check confirmed the SVGs contained visible pixels
but took 77.66 seconds for eight exports in the debug test build. Rasterization
is now an offline asset step, not part of app startup or navigation. Stable
image IDs also retain GPUI loading state so first-load completion repaints the
selected icon without requiring another click.

Validation:

- The full workspace test suite passed (309 passed, two ignored); Clippy with
  warnings denied, formatting and the signed macOS development build passed. Asset tests cover SVG color layers,
  PNG availability/dimensions, and the full 360-path Reicon icon routing map.
- Native checks covered active/inactive tab selection, filled versus outline
  Window glyphs, close-button spacing, and panel toggles without resting fills.
  Two QA tabs were created and closed; active-tab closing selected its neighbor.
- Four tabs, New tab and the toolbar remained reachable with the window tiled
  to half the display (approximately 1,270 logical px wide). This is not a claim
  that arbitrary tab counts fit every narrow window; tab overflow is unchanged.

- Final signed-app checks verified first-load selected glass icons and theme
  changes without a second click: Home/Explore in light, Projects and Profile
  in light and dark. The app was left open on UI / Button in dark appearance,
  at full desktop width. The earlier cursor complaint remains unresolved and
  is outside this screenshot-feedback pass.

## Capsule tabs, neutral Settings and pane spacing (2026-11-25)

The latest screenshot refinement makes horizontal workspace tabs fully
capsule-shaped. Their glass specification adds an 8% white tint when selected;
both theme gains are fixed at 1.0 so the white wash does not darken to gray
in light appearance. The shared Glass button default remains untinted. Existing minimum width,
close spacing, filled active Window icon and tab actions are preserved.

Settings now stays visually Ghost even while its window is open, with a
transparent resting surface and neutral foreground-derived hover (8%) and
pressed (12%) fills. The marked main/split and upper/Activity gaps are reduced
from 8 to 4 logical px at default zoom. Resize hitboxes are unchanged.

Validation on the rebuilt, signed macOS app:

- Workspace Clippy with warnings denied, formatting and all-feature tests
  passed: 309 passed, two ignored. The rendered tab regression checks the
  capsule radius and selected white tint alongside close spacing and actions.
- Native light and dark checks verified the capsule, neutral Settings hover,
  transparent Settings rest state, and narrower vertical/horizontal gaps.
  Settings opened and closed, and theme switching worked.
- Both split and Activity dividers moved during live dragging and were restored.
  One temporary tab was created and closed; closing it selected its neighbor.
  Switching back to the original tab worked. Existing tabs were retained.
- The app is left open on New tab 3 with the original System appearance
  (currently dark). The previous cursor complaint remains outside this pass.

### White tab tint follow-up

The button glass preset was still multiplying light-mode backdrop brightness
by 0.549, making the white-tinted tab look gray. Workspace tabs now use gain
1.0 in both themes, retaining the 8% white tint, blur, lens and capsule shape.
The rendered regression verifies white tint and neutral gain in light and dark.
All 309 workspace tests passed (two ignored), along with Clippy, formatting and
the signed build. A native screenshot of the rebuilt app verified white active
and hover tab surfaces in light mode. The user resumed interacting during QA;
no additional dark-mode native pass was performed for this follow-up.

## Tab contrast, icon weight and shared spacing refinement (2026-11-25)

Active workspace tab glass uses 14% white opacity with neutral gain in both
themes. Inactive labels and Window icons retain full foreground contrast;
inactive tabs paint no glass, including on hover, after selection motion settles.
The close hitbox is modestly smaller and label-to-close spacing is 8px instead
of 12px. The 10px filled X uses the heavier app icon geometry.

All app glyph routes now use generated Reicon assets with one-third heavier
outline strokes and a 0.4-unit stroke around filled path geometry. Outline and
Filled variants remain distinct. Brand marks retain their inherited fill and
original weight; selected Reicon glass artwork is unchanged.

The shared Kit accent role used by Ghost hover now paints neutral foreground at
8% alpha in either theme; pressed fills use 12%. Primary/selection roles retain
the primary color. This applies to published Corpora UI and Kit Ghost buttons.
Left sidebar and right inspector padding now use the same total 4px gap as the
middle split and Activity dock at default zoom; resize handles are unchanged.

Validation of the final controls build:

- `cargo clippy --workspace --all-features -- -D warnings`, workspace tests,
  formatting and signed macOS build passed: 310 passed, two ignored. Tests
  cover neutral Ghost hover in both themes, selected-only glass including
  inactive hover, white tint/gain, icon weight, brand fill and icon routing.
- Native light/dark inspection verified stronger white active-tab glass,
  full-contrast inactive tab labels/icons, the heavier Reicon drawings and
  tighter close spacing. Dark Home Ghost hover visibly uses a neutral fill.
  Both sidebar gaps match the middle split when the inspector is shown.
- Inspector opening and Settings/theme switching worked. Two temporary QA
  tabs (14 and 15) were created. The many-tab strip overflowed the viewport,
  preventing reliable pointer activation of the final close button. Tab 14
  subsequently disappeared during concurrent user interaction; tab 15 remained
  in the last observed state. Native cleanup, rapid close/toggle and resize
  checks were stopped when computer access repeatedly reported user changes.
  Existing automated close/keyboard/resize tests passed. Do not treat this pass
  as verification of arbitrary tab overflow; that behavior is unchanged.

## Removing Ely incrementally

The usage audit found direct references in 50 production Rust files:
24 shell, 17 shared UI, five app, three configuration, and one runtime file.
Tests and examples are excluded; children importing parent modules through
`super::*` make this a lower bound on dependent files.

1. Replace shared buttons, tabs, typography, icons, inputs and theme adapters
   with Corpora UI components. Preserve keyboard, focus and disabled behavior.
2. Replace shell composition: panels/dock, command palette, settings and toasts
   with Corpora UI/Kit equivalents. Preserve route and tab ownership.
3. Move remaining native tray/menu/dock-badge and locale helpers into the app's
   platform/configuration modules, then remove Ely's initialization, assets,
   inspector and dependency.

Representative entry points are `crates/corpora_ui/src/atoms`,
`crates/corpora_ui/src/styles`, `crates/corpora_shell/src/shell.rs`,
`crates/corpora_shell/src/pages/native.rs`, and `src/entry.rs`.

## Size measurements

Ely's source assets total 2,740,951 bytes (2.74 MB), including 2,414,332 font
bytes. These are not measured installed-app savings. The release package also
contains a Python/EPUB runtime, so executable size and complete app size must
be reported separately. No Ely-free build exists yet, so an Ely-removal delta
is not established.

The pre-integration ARM64 executable at commit `88d59be` measured 48,275,184
bytes (48.28 MB / 46.04 MiB), or 16,801,606 bytes gzipped. It was built with
Rust 1.99.1, the default release profile/features and the locked dependencies,
in an isolated checkout. This excludes the separately bundled Python/EPUB
runtime. The integrated executable measured 52,732,368 bytes (52.73 MB /
50.29 MiB): +4,457,184 bytes (+4.25 MiB / 9.23%). Gzip size increased from
16.02 to 17.80 MiB. Both builds passed with identical compiler/profile/target
settings and retained Ely. This measures package integration plus renderer/Kit
alignment before the button migration, not Ely-removal savings or full app size.
