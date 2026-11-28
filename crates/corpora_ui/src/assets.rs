//! Reicon glyphs for app-owned controls and inherited Ely/Kit primitives.
use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

mod reicon;

#[derive(Clone, Copy, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.starts_with("icons/") && path.ends_with(".svg") {
            return reicon::load(path);
        }
        if let Some(bytes) = glass_icon(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        match crate::ely::Assets.load(path)? {
            Some(bytes) => Ok(Some(bytes)),
            None => corpora_design::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = crate::ely::Assets.list(path)?;
        paths.extend(corpora_design::Assets.list(path)?);
        paths.retain(|p| !p.starts_with("icons/") || !p.ends_with(".svg"));
        paths.extend(
            reicon::PATHS
                .iter()
                .filter(|p| p.starts_with(path))
                .map(|p| (*p).into()),
        );
        paths.extend(
            GLASS_ICONS
                .iter()
                .filter(|(p, _)| p.starts_with(path))
                .map(|(p, _)| (*p).into()),
        );
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

const GLASS_ICONS: &[(&str, &[u8])] = &[
    (
        "images/reicon-glass/home-light.svg",
        include_bytes!("../assets/reicon-glass/home-light.svg"),
    ),
    (
        "images/reicon-glass/home-dark.svg",
        include_bytes!("../assets/reicon-glass/home-dark.svg"),
    ),
    (
        "images/reicon-glass/compass-light.svg",
        include_bytes!("../assets/reicon-glass/compass-light.svg"),
    ),
    (
        "images/reicon-glass/compass-dark.svg",
        include_bytes!("../assets/reicon-glass/compass-dark.svg"),
    ),
    (
        "images/reicon-glass/folder-light.svg",
        include_bytes!("../assets/reicon-glass/folder-light.svg"),
    ),
    (
        "images/reicon-glass/folder-dark.svg",
        include_bytes!("../assets/reicon-glass/folder-dark.svg"),
    ),
    (
        "images/reicon-glass/user-light.svg",
        include_bytes!("../assets/reicon-glass/user-light.svg"),
    ),
    (
        "images/reicon-glass/user-dark.svg",
        include_bytes!("../assets/reicon-glass/user-dark.svg"),
    ),
    (
        "images/reicon-glass/home-light.png",
        include_bytes!("../assets/reicon-glass/home-light.png"),
    ),
    (
        "images/reicon-glass/home-dark.png",
        include_bytes!("../assets/reicon-glass/home-dark.png"),
    ),
    (
        "images/reicon-glass/compass-light.png",
        include_bytes!("../assets/reicon-glass/compass-light.png"),
    ),
    (
        "images/reicon-glass/compass-dark.png",
        include_bytes!("../assets/reicon-glass/compass-dark.png"),
    ),
    (
        "images/reicon-glass/folder-light.png",
        include_bytes!("../assets/reicon-glass/folder-light.png"),
    ),
    (
        "images/reicon-glass/folder-dark.png",
        include_bytes!("../assets/reicon-glass/folder-dark.png"),
    ),
    (
        "images/reicon-glass/user-light.png",
        include_bytes!("../assets/reicon-glass/user-light.png"),
    ),
    (
        "images/reicon-glass/user-dark.png",
        include_bytes!("../assets/reicon-glass/user-dark.png"),
    ),
];

fn glass_icon(path: &str) -> Option<&'static [u8]> {
    GLASS_ICONS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, bytes)| *bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_inherited_icon_is_routed_to_reicon() {
        let mut paths = crate::ely::Assets.list("icons/").unwrap();
        paths.extend(corpora_design::Assets.list("icons/").unwrap());
        for path in paths.into_iter().filter(|p| p.ends_with(".svg")) {
            assert!(
                reicon::PATHS.contains(&path.as_ref()),
                "unmapped icon: {path}"
            );
            assert!(
                Assets.load(&path).unwrap().is_some(),
                "missing icon: {path}"
            );
        }
        for path in reicon::PATHS {
            let bytes = Assets.load(path).unwrap().expect("mapped SVG");
            assert!(
                std::str::from_utf8(&bytes).unwrap().starts_with("<svg"),
                "{path}"
            );
        }
    }

    #[test]
    fn glass_icons_preserve_their_color_layers() {
        for (path, _) in GLASS_ICONS
            .iter()
            .filter(|(path, _)| path.ends_with(".svg"))
        {
            let bytes = Assets.load(path).unwrap().unwrap();
            let svg = std::str::from_utf8(&bytes).unwrap();
            assert!(
                svg.contains("radialGradient") && svg.contains("<filter"),
                "{path}"
            );
        }
        for (path, _) in GLASS_ICONS
            .iter()
            .filter(|(path, _)| path.ends_with(".png"))
        {
            let bytes = Assets.load(path).unwrap().unwrap();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{path}");
            assert_eq!(&bytes[16..24], &[0, 0, 0, 96, 0, 0, 0, 96], "{path}");
        }
        assert_ne!(
            Assets.load("images/reicon-glass/home-light.svg").unwrap(),
            Assets.load("images/reicon-glass/home-dark.svg").unwrap()
        );
    }

    #[test]
    fn interface_glyphs_use_the_heavier_reicon_weight() {
        for (path, weight) in [("house", "2"), ("settings", "0.4"), ("tab-close", "0.4")] {
            let bytes = Assets.load(&format!("icons/{path}.svg")).unwrap().unwrap();
            let svg = std::str::from_utf8(&bytes).unwrap();
            assert!(
                svg.contains(&format!("stroke-width=\"{weight}\"")),
                "{path}"
            );
        }
        for path in ["apple", "github"] {
            let bytes = Assets.load(&format!("icons/{path}.svg")).unwrap().unwrap();
            let svg = std::str::from_utf8(&bytes).unwrap();
            assert!(
                svg.contains("<g fill=\"currentColor\">"),
                "{path} must retain its inherited fill"
            );
        }
        assert_ne!(
            Assets.load("icons/app-window.svg").unwrap(),
            Assets.load("icons/window-filled.svg").unwrap()
        );
    }

    #[test]
    fn fonts_and_images_remain_available() {
        for path in [
            "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf",
            "images/owl-avatar.png",
        ] {
            assert!(Assets.load(path).unwrap().is_some(), "{path}");
        }
    }

    #[test]
    fn on_off_and_operation_icons_stay_distinct() {
        for (first, second) in [
            ("captions", "captions-off"),
            ("screen-share", "screen-share-off"),
            ("git-pull-request", "git-pull-request-closed"),
            ("git-pull-request", "git-pull-request-draft"),
            ("heading-1", "heading-2"),
            ("heading-2", "heading-3"),
            ("list", "list-plus"),
            ("search", "search-x"),
        ] {
            assert_ne!(
                Assets.load(&format!("icons/{first}.svg")).unwrap(),
                Assets.load(&format!("icons/{second}.svg")).unwrap()
            );
        }
    }
}
