use corpora_ui::ely::{motion, theme::IconSize};
use gpui::{Animation, AnimationExt, SharedString, px};

use super::*;

/// The selected item's indicator; Ely's `ActivityBar` draws 2px.
const MARK_WIDTH: gpui::Pixels = px(3.0);

const ITEMS: [(&str, IconName, &str); 3] = [
    (navigation::HOME, IconName::House, "Home"),
    (navigation::EXPLORE, IconName::Compass, "Explore"),
    (navigation::PROJECTS, IconName::Folder, "Projects"),
];
const FOOTER: [(&str, IconName, &str); 1] = [(navigation::PROFILE, IconName::User, "Profile")];

/// The window's icon rail. Ely's `ActivityBar` paints its selection in the text
/// color with a fixed indicator, so this rail follows it with the accent.
pub(super) fn activity(
    selected: &str,
    workspace: WeakEntity<Workspace>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let colors = &theme.colors;
    let side = theme.rail_width();
    let mark = theme.icon_size(IconSize::Xl);
    let grow = motion::duration(motion::BASE, cx);
    let entry = |(path, icon_name, label): (&'static str, IconName, &'static str)| {
        let is_selected = selected == path;
        let owner = workspace.clone();
        div()
            .id(path)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(side)
            .child(
                IconButton::new((gpui::ElementId::from(path), "button"))
                    .accessibility_label(label)
                    .tooltip(label)
                    .ghost()
                    .cursor_pointer()
                    .rounded_full()
                    .size(rems(2.25))
                    .p_0()
                    .when(!is_selected, |button| button.icon(icon(icon_name)))
                    .when(is_selected, |button| {
                        let name = match path {
                            navigation::HOME => "home",
                            navigation::EXPLORE => "compass",
                            navigation::PROJECTS => "folder",
                            _ => "user",
                        };
                        let mode = if theme.is_dark() { "dark" } else { "light" };
                        button.child(
                            gpui::img(SharedString::from(format!(
                                "images/reicon-glass/{name}-{mode}.png"
                            )))
                            .id(SharedString::from(format!("activity-glass-{name}-{mode}")))
                            .size(rems(1.75))
                            .flex_none(),
                        )
                    })
                    .on_click(move |_, _, cx| {
                        owner.update(cx, |state, cx| state.navigate(path, cx)).ok();
                    }),
            )
            .when(is_selected, |entry| {
                entry.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .h(mark)
                                .w(MARK_WIDTH)
                                .bg(colors.accent)
                                .with_animation(
                                    SharedString::from(format!("activity-mark-{path}")),
                                    Animation::new(grow).with_easing(motion::ease_out_cubic),
                                    move |line, t| line.h(mark * t),
                                ),
                        ),
                )
            })
    };
    div()
        .id("activity-bar")
        .flex()
        .flex_col()
        .flex_none()
        .justify_between()
        .w(side)
        .h_full()
        .pb_1()
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("activity-brand")
                        .role(gpui::Role::Image)
                        .aria_label("Corpora")
                        .size(side)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            super::brand::logo()
                                .flex_none()
                                .size(mark * 1.2)
                                .text_color(colors.fg),
                        ),
                )
                .children(ITEMS.map(entry)),
        )
        .child(div().flex().flex_col().children(FOOTER.map(entry)))
}
