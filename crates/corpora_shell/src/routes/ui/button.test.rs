use gpui::{AppContext, Bounds, TestAppContext, WindowBounds, WindowOptions, px, size};
use gpui_kit::test::TestWindowExt;

use super::*;

fn id(group: &'static str, name: &'static str) -> (gpui::ElementId, &'static str) {
    (group.into(), name)
}

#[gpui::test]
fn playground_controls_cover_variants_sizes_and_inert_states(cx: &mut TestAppContext) {
    cx.update(|cx| {
        corpora_ui::design::init(cx);
        corpora_ui::ely::init_for_tests(cx);
        cx.set_reduce_motion(true);
    });
    let (handle, view) = cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(1000.), px(2200.)),
                })),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| ButtonShowcase::new()),
        )
        .unwrap()
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for (kind, name) in KINDS {
            window.click(id("variant", name), cx);
            assert_eq!(view.read(cx).kind, kind);
        }
        for mode in [
            gpui_kit::component::ThemeMode::Light,
            gpui_kit::component::ThemeMode::Dark,
        ] {
            gpui_kit::component::Theme::change(mode, None, cx);
            window.render_frame(cx);
            let glass = window.painted_backdrop_blurs();
            assert_eq!(glass.len(), 2, "preview and example glass surfaces");
            assert!(glass.iter().all(|surface| surface.tint.a == 0.));
        }
        for (size, name) in SIZES {
            window.click(id("size", name), cx);
            assert_eq!(view.read(cx).size, size);
        }
        assert_eq!(window.find("button-preview").label(), Some("Button"));
        window.click("button-preview", cx);
        window.blur(cx);
        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find("button-preview").focused(), Some(true));
        window.press("enter", cx);
        assert_eq!(view.read(cx).clicks, 2);
        window.click(id("loading", "true"), cx);
        window.click("button-preview", cx);
        window.press("enter", cx);
        assert_eq!(view.read(cx).clicks, 2);
        window.click(id("loading", "false"), cx);
        window.click(id("disabled", "true"), cx);
        window.click("button-preview", cx);
        assert_eq!(view.read(cx).clicks, 2);
        window.click(id("disabled", "false"), cx);
        window.click("button-preview", cx);
        assert_eq!(view.read(cx).clicks, 3);
    })
    .unwrap();
}
