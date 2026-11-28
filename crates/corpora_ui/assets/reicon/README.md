# Reicon assets

All application UI glyph paths resolve to Reicon. The app embeds the drawings here with a consistent heavier weight.
The application logo, app icons, and theme-preview artwork are separate assets.

Sources: [Reicon](https://reicon.dev/icons), `reicon` 1.2.5 and
`reicon-brands` 1.0.2, MIT. See `LICENSE-REICON`.

`scripts/reicon-map.json` maps legacy Ely/Kit path stems to Reicon exports.
`scripts/reicon-published.json` records the drawings already supplied by
`corpora-ui` 0.1.0 for provenance. Both control stacks use the same app asset router.

Reicon provides Outline and Filled variants, not a Bold weight. The generator
increases outline strokes by one third (1.5 to 2 units) and adds a 0.4-unit
rounded stroke to filled path geometry. This preserves the outline/filled
distinction while making glyphs more legible at small sizes. Brand logos and
selected glass artwork retain their original treatment.

To regenerate, unpack the pinned npm packages into a scratch directory and run
`node scripts/reicon.mjs /path/to/reicon/package /path/to/reicon-brands/package`
from the repository root. No Node dependencies are installed in the app.

A `:F` suffix selects a filled drawing. `|Slash` combines Reicon drawings for an
off state; `|badge:Name` adds a smaller Reicon state/operation symbol. Numbered
heading icons use one, two or three Reicon dots to distinguish their levels.
Some legacy concepts use the closest Reicon equivalent, such as Shuffle for
dice/randomization. Existing text labels, tooltips and actions are retained.

Coverage tests check every bundled Ely/Kit/Corpora icon path. Unknown UI icon
paths cannot silently fall back to Lucide; add a mapping when adding a control.
