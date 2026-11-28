use gpui_kit as gpui;
use gpui_kit::AssetSource;

#[test]
fn published_and_legacy_assets_share_the_application_source() {
    let assets = corpora_ui::assets::Assets;
    for path in [
        "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf",
        "images/owl-avatar.png",
        "icons/search.svg",
        "icons/sliders-horizontal.svg",
        "icons/app-window.svg",
        "icons/keyboard.svg",
        "icons/code.svg",
        "icons/settings.svg",
    ] {
        assert!(assets.load(path).unwrap().is_some(), "missing {path}");
    }
}

#[gpui::test]
fn published_theme_and_legacy_controls_initialize_together(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        corpora_design::init(cx);
        corpora_ui::ely::init_for_tests(cx);
        for mode in [
            gpui::component::ThemeMode::Light,
            gpui::component::ThemeMode::Dark,
        ] {
            gpui::component::Theme::change(mode, None, cx);
            corpora_ui::styles::tokens::sync_kit_theme(cx);
            assert_eq!(gpui::component::Theme::global(cx).mode, mode);
        }
    });
}
