use super::*;
use gpui::{
    AppContext, Bounds, Context, IntoElement, Render, TestAppContext, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};
use gpui_kit::test::TestWindowExt;
use std::{cell::Cell, rc::Rc};

const KINDS: [ButtonKind; 7] = [
    ButtonKind::Primary,
    ButtonKind::Secondary,
    ButtonKind::Outline,
    ButtonKind::Ghost,
    ButtonKind::Destructive,
    ButtonKind::DestructiveOutline,
    ButtonKind::Glass,
];
struct Harness {
    kind: ButtonKind,
    loading: bool,
    disabled: bool,
    clicks: Rc<Cell<usize>>,
}
impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_4()
            .child(
                Button::new("target")
                    .label("Open manuscript")
                    .tooltip("Open manuscript")
                    .with_kind(self.kind)
                    .loading(self.loading)
                    .disabled(self.disabled)
                    .icon(icon(crate::ely::primitives::IconName::BookOpen))
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .child(Button::new("other").label("Independent button"))
            .child(icon_button(
                "icon-only",
                crate::ely::primitives::IconName::Plus,
                "New tab",
            ))
    }
}
fn setup(cx: &mut TestAppContext) -> (gpui::AnyWindowHandle, gpui::Entity<Harness>) {
    cx.update(|cx| {
        corpora_design::init(cx);
        crate::ely::init_for_tests(cx);
        crate::styles::tokens::sync_kit_theme(cx);
        cx.set_reduce_motion(true);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(960.), px(600.)),
                })),
                ..Default::default()
            },
            cx,
            |_, cx| {
                cx.new(|_| Harness {
                    kind: ButtonKind::Primary,
                    loading: false,
                    disabled: false,
                    clicks: Rc::new(Cell::new(0)),
                })
            },
        )
        .unwrap()
    })
}
#[gpui::test]
fn published_buttons_preserve_activation_and_accessible_names_in_both_themes(
    cx: &mut TestAppContext,
) {
    let (handle, view) = setup(cx);
    for mode in [
        crate::ely::theme::Mode::Light,
        crate::ely::theme::Mode::Dark,
    ] {
        cx.update(|cx| {
            crate::ely::theme::Theme::set_mode_now(mode, cx);
            crate::styles::tokens::sync_kit_theme(cx);
        });
        for kind in KINDS {
            cx.update_window(handle, |_, window, cx| {
                view.update(cx, |view, cx| {
                    view.kind = kind;
                    cx.notify();
                });
                window.render_frame(cx);
                let before = view.read(cx).clicks.get();
                window.click("target", cx);
                window.blur(cx);
                window.focus_next(cx);
                window.render_frame(cx);
                window.press("enter", cx);
                window.press("space", cx);
                assert_eq!(view.read(cx).clicks.get(), before + 3, "{kind:?}");
                assert_eq!(window.find("target").label(), Some("Open manuscript"));
                assert_eq!(window.find("icon-only").label(), Some("New tab"));
            })
            .unwrap();
        }
    }
}
#[gpui::test]
fn disabled_and_loading_buttons_reject_activation_and_resume_afterwards(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx);
    for kind in KINDS {
        for loading in [false, true] {
            cx.update_window(handle, |_, window, cx| {
                view.update(cx, |view, cx| {
                    view.kind = kind;
                    view.loading = loading;
                    view.disabled = !loading;
                    cx.notify();
                });
                window.render_frame(cx);
                let before = view.read(cx).clicks.get();
                window.click("target", cx);
                window.press("enter", cx);
                window.press("space", cx);
                assert_eq!(
                    view.read(cx).clicks.get(),
                    before,
                    "{kind:?}, loading={loading}"
                );
                view.update(cx, |view, cx| {
                    view.loading = false;
                    view.disabled = false;
                    cx.notify();
                });
                window.render_frame(cx);
                window.click("target", cx);
                assert_eq!(view.read(cx).clicks.get(), before + 1);
            })
            .unwrap();
        }
    }
}

#[gpui::test]
fn ghost_buttons_only_paint_a_background_while_hovered(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx);
    for mode in [
        crate::ely::theme::Mode::Light,
        crate::ely::theme::Mode::Dark,
    ] {
        cx.update(|cx| {
            crate::ely::theme::Theme::set_mode_now(mode, cx);
            crate::styles::tokens::sync_kit_theme(cx);
        });
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |view, cx| {
                view.kind = ButtonKind::Ghost;
                cx.notify();
            });
            window.render_frame(cx);
            for id in ["target", "icon-only"] {
                let bounds = window.find(id).bounds().scale(window.scale_factor());
                let has_fill = |window: &Window| {
                    window.painted_quads().into_iter().any(|quad| {
                        quad.bounds == bounds
                            && quad.background.as_solid().is_some_and(|color| color.a > 0.)
                    })
                };
                window.hover("other", cx);
                window.render_frame(cx);
                assert!(!has_fill(window), "{id} must be transparent at rest");
                window.hover(id, cx);
                window.render_frame(cx);
                assert!(has_fill(window), "{id} needs a visible hover background");
                assert!(
                    window.painted_quads().into_iter().any(|quad| {
                        quad.bounds == bounds
                            && quad.background.as_solid().is_some_and(|color| {
                                color.s < 0.001 && (color.a - 0.08).abs() < 0.001
                            })
                    }),
                    "{id} needs a subtle neutral hover in both themes"
                );
                window.hover("other", cx);
                window.render_frame(cx);
                assert!(!has_fill(window), "{id} must clear its hover background");
            }
        })
        .unwrap();
    }
}

#[gpui::test]
fn button_hand_cursor_survives_repaints_and_tooltip_delay(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx);
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
    for id in ["target", "icon-only"] {
        cx.update_window(handle, |_, window, cx| {
            window.hover("other", cx);
            window.hover(id, cx);
            window.render_frame(cx);
        })
        .unwrap();
        assert_eq!(
            cx.cursor_style(),
            gpui::CursorStyle::PointingHand,
            "{id}: entry"
        );
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            view.update(cx, |_, cx| cx.notify());
            window.render_frame(cx);
        })
        .unwrap();
        assert_eq!(
            cx.cursor_style(),
            gpui::CursorStyle::PointingHand,
            "{id}: stationary repaint"
        );
        cx.update_window(handle, |_, window, cx| {
            window.hover(id, cx);
            window.render_frame(cx);
        })
        .unwrap();
        assert_eq!(
            cx.cursor_style(),
            gpui::CursorStyle::PointingHand,
            "{id}: repeated move"
        );
    }
}
