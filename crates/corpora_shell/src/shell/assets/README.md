# Corpora artwork

Source: [exegia-ui, Logos page](https://www.sketch.com/s/01945ba6-1dcb-4f55-bc46-c0cf4d09aa7c/p/7B4743CE-2574-49FC-800B-6367D376BC01/canvas).

`brand/corpora.svg` is the mark in `currentColor`. The title bar, splash and
menu-bar icon draw it. `brand/corpora-light.svg` (`#CA8900`) and
`brand/corpora-dark.svg` (`#FFB71E`) are the colored versions for light and dark
backgrounds.

The Linux hicolor PNGs show the light mark on a cream disc.

Regenerate the platform app icons on macOS:

```sh
python3 scripts/export-brand-assets.py
```

The dev app uses `app-icon/Corpora.icon`, the Icon Composer source for the
macOS 26 glass, dark, and tinted icon. `scripts/macos-dev-app.sh` compiles it
with `actool` (Xcode 26+) into `Assets.car` and a fallback `Corpora.icns`, and
sets `CFBundleIconName` to `Corpora`. If `actool` fails, it falls back to
`light.icns`. Set `CORPORA_ICON_VARIANT=light`, `dark`, or `beta` when running
`just mac` to use a flat `.icns` instead. `corpora.icns`, `corpora.ico`, and the
Linux hicolor PNGs use the light artwork.

The startup splash retains Ely's title, tagline, status, progress, and entrance
animation. Only its placeholder mark is replaced by the approved icon.

The earlier full splash wordmarks and beta icon can also be re-exported by
passing the downloaded Sketch document as the script's optional argument.
