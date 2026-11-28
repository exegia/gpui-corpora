# Reicon glass navigation icons

These selected-state icons use the official [Reicon glass](https://reicon.dev/glass)
converter with filled glyphs from `reicon` 1.2.5. The converter is preserved in
`scripts/reicon-glass-convert.mjs`; see `provenance.json` for its public source
and hash and `LICENSE` for the MIT notice.

Colors are the app primary palette converted to sRGB: light indigo.600
`#4f39f6`, dark indigo.500 `#6260ff`. If that palette changes, regenerate these
exports. Intrinsic size is 96 pixels for clear Retina rendering at rail size.

Regenerate the layered sources with
`node scripts/reicon-glass.mjs /path/to/unpacked/reicon/package`, then run
`cargo run --release --manifest-path scripts/reicon-raster/Cargo.toml -- crates/corpora_ui/assets/reicon-glass`.
The app loads the resulting PNGs so the engraving filters do not delay selected
icons at runtime. The original SVGs retain the masks, gradients and engraving
layers for future exports; monochrome `svg()` would discard their colors.
