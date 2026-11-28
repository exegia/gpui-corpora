use gpui::{AppContext, Context, Render, TestAppContext};
use gpui_kit::test::TestWindowExt;

use super::*;
use crate::ely::theme::ActiveTheme as _;

struct Harness {
    selected: usize,
    closed: Option<usize>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                Tabs::new("tabs")
                    .items([
                        Tab::new("General"),
                        Tab::new("Workspace"),
                        Tab::new("Developer"),
                    ])
                    .selected_index(self.selected)
                    .on_change(cx.listener(|this, index, _, cx| {
                        this.selected = *index;
                        cx.notify();
                    })),
            )
            .child(
                Tabs::new("horizontal-tabs")
                    .variant(TabVariant::Horizontal)
                    .items([
                        Tab::new("UI").icon(div().size_2()),
                        Tab::new("New tab 1").icon(div().size_2()).closable(true),
                        Tab::new("New tab 2").icon(div().size_2()).closable(true),
                    ])
                    .selected_index(self.selected)
                    .on_change(cx.listener(|this, index, _, cx| {
                        this.selected = *index;
                        cx.notify();
                    }))
                    .on_close(cx.listener(|this, index, _, cx| {
                        this.closed = Some(*index);
                        cx.notify();
                    })),
            )
            .child(Tabs::new("other-tabs").items([Tab::new("Independent")]))
            .child(
                Tabs::new("unselected-tabs")
                    .selected_index(None::<usize>)
                    .items([Tab::new("Available")]),
            )
            .child(Tabs::new("empty-tabs"))
    }
}

fn setup(cx: &mut TestAppContext, reduced: bool) -> (gpui::AnyWindowHandle, gpui::Entity<Harness>) {
    cx.update(|cx| {
        corpora_design::init(cx);
        crate::ely::init_for_tests(cx);
        cx.set_reduce_motion(reduced);
        gpui_kit::open_window(Default::default(), cx, |_, cx| {
            cx.new(|_| Harness {
                selected: 0,
                closed: None,
            })
        })
        .expect("open tabs harness")
    })
}

fn indicator(window: &mut Window) -> gpui::Bounds<gpui::Pixels> {
    let bounds = window
        .find((ElementId::from("tabs"), "selected-indicator"))
        .bounds();
    #[cfg(target_os = "macos")]
    assert!(window.painted_backdrop_blurs().iter().any(|glass| {
        glass.bounds == bounds.scale(window.scale_factor())
            && glass.lens.0 > 0.
            && glass.magnify > 1.3
            && glass.dispersion >= 0.02
            && [
                glass.edge.top,
                glass.edge.right,
                glass.edge.bottom,
                glass.edge.left,
            ]
            .iter()
            .all(|edge| *edge > 0.3)
            && [
                glass.edge_width.top,
                glass.edge_width.right,
                glass.edge_width.bottom,
                glass.edge_width.left,
            ]
            .iter()
            .all(|width| width.0 >= 2.)
    }));
    bounds
}

#[gpui::test]
fn pointer_and_keyboard_select_tabs_with_roving_focus(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx, true);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let hover_bounds = window.within("tabs").find(1usize).bounds();
        window.within("tabs").hover(1usize, cx);
        window.render_frame(cx);
        let hover_fill = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.bounds == hover_bounds.scale(window.scale_factor()))
            .filter_map(|quad| quad.background.as_solid())
            .next_back()
            .expect("tab hover paints a muted fill");
        assert_eq!(hover_fill, cx.theme().colors.fg_subtle.opacity(0.4));
        window.within("tabs").click(1usize, cx);
        assert_eq!(view.read(cx).selected, 1);
        window.press("right", cx);
        assert_eq!(view.read(cx).selected, 2);
        window.press("right", cx);
        assert_eq!(view.read(cx).selected, 0);
        window.press("left", cx);
        assert_eq!(view.read(cx).selected, 2);
        window.press("home", cx);
        assert_eq!(view.read(cx).selected, 0);
        window.press("end", cx);
        window.press("space", cx);
        window.press("enter", cx);
        assert_eq!(view.read(cx).selected, 2);
        window.render_frame(cx);
        assert_eq!(window.within("tabs").find(2usize).role(), Some(Role::Tab));
        assert_eq!(
            window.within("tabs").find(2usize).label(),
            Some("Developer")
        );
        assert_eq!(window.within("tabs").find(2usize).selected(), Some(true));
        assert_eq!(window.within("tabs").find(1usize).selected(), Some(false));
        assert_eq!(
            window.within("unselected-tabs").find(0usize).selected(),
            Some(false)
        );
        assert_eq!(
            indicator(window),
            window.within("tabs").find(2usize).bounds()
        );
        let other = window
            .find((ElementId::from("other-tabs"), "selected-indicator"))
            .bounds();
        assert_eq!(other, window.within("other-tabs").find(0usize).bounds());
    })
    .unwrap();
}

#[gpui::test]
fn horizontal_tabs_render_glass_and_close_the_requested_item(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx, true);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.within("horizontal-tabs").click(1usize, cx);
        window.render_frame(cx);

        let tab = window.within("horizontal-tabs").find(1usize);
        assert_eq!(tab.label(), Some("New tab 1"));
        assert_eq!(tab.selected(), Some(true));
        assert!(tab.bounds().size.width >= gpui::rems(9.).to_pixels(window.rem_size()));
        let label = window
            .find((ElementId::from("horizontal-tabs"), "label-1"))
            .bounds();
        let close_bounds = window
            .find((ElementId::from("horizontal-tabs"), "close-1"))
            .bounds();
        assert!(close_bounds.left() - label.right() >= px(8.));
        #[cfg(target_os = "macos")]
        let bounds = tab.bounds().scale(window.scale_factor());
        #[cfg(target_os = "macos")]
        for mode in [
            gpui_kit::component::ThemeMode::Light,
            gpui_kit::component::ThemeMode::Dark,
        ] {
            gpui_kit::component::Theme::change(mode, Some(window), cx);
            window.render_frame(cx);
            assert!(
                window
                    .painted_backdrop_blurs()
                    .iter()
                    .any(|glass| glass.bounds == bounds
                        && (glass.tint.a - 0.14).abs() < 0.001
                        && glass.tint.l == 1.
                        && glass.gain == 1.
                        && glass.corner_radii.top_left >= bounds.size.height * 0.5
                        && glass.blur_radius.0 > 0.)
            );
        }

        let close_id = (ElementId::from("horizontal-tabs"), "close-1");
        let close = window.find(close_id.clone());
        assert_eq!(close.role(), Some(Role::Button));
        assert_eq!(close.label(), Some("Close New tab 1"));
        window.click(close_id, cx);
        assert_eq!(view.read(cx).closed, Some(1));
    })
    .unwrap();
}

#[cfg(target_os = "macos")]
#[gpui::test]
fn horizontal_glass_only_paints_the_selected_tab(cx: &mut TestAppContext) {
    fn glass_edge(window: &mut Window, tab: &'static str, index: usize) -> f32 {
        let bounds = window
            .within(tab)
            .find(index)
            .bounds()
            .scale(window.scale_factor());
        window
            .painted_backdrop_blurs()
            .iter()
            .find(|glass| glass.bounds == bounds)
            .map_or(0., |glass| glass.edge.top)
    }

    let (handle, _view) = setup(cx, true);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let selected = glass_edge(window, "horizontal-tabs", 0);
        let idle = glass_edge(window, "horizontal-tabs", 2);
        assert!(selected > 0.);
        assert_eq!(idle, 0.);

        window.within("horizontal-tabs").hover(2usize, cx);
        window.render_frame(cx);
        let hovered = glass_edge(window, "horizontal-tabs", 2);
        assert_eq!(hovered, 0.);
    })
    .unwrap();
}

#[gpui::test]
fn selection_spring_moves_and_retargets_without_jumping(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx, false);
    let initial = cx
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let initial = indicator(window);
            window.within("tabs").click(2usize, cx);
            window.render_frame(cx);
            assert_eq!(indicator(window), initial);
            initial
        })
        .unwrap();
    cx.executor().advance_clock(Duration::from_millis(80));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let middle = indicator(window);
        let target = window.within("tabs").find(2usize).bounds();
        assert!(middle.left() > initial.left() && middle.left() < target.left());
        view.update(cx, |view, cx| {
            view.selected = 0;
            cx.notify();
        });
        window.render_frame(cx);
        assert!((indicator(window).left() - middle.left()).abs() < px(1.));
    })
    .unwrap();
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(indicator(window), initial);
    })
    .unwrap();
}

#[gpui::test]
fn reduced_motion_snaps_and_out_of_range_selection_stays_in_bounds(cx: &mut TestAppContext) {
    let (handle, view) = setup(cx, true);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        view.update(cx, |view, cx| {
            view.selected = usize::MAX;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(
            indicator(window),
            window.within("tabs").find(2usize).bounds()
        );
    })
    .unwrap();
}
