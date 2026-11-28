use corpora_ui::atoms::badge::UnreadBadge;
use gpui_kit::{Anchor, base::Selectable, component::popover::Popover, px};

use super::*;

/// Keeps the notification popover's selected state and unread badge.
#[derive(IntoElement)]
struct NotificationsTrigger {
    unread: usize,
    selected: bool,
}

impl Selectable for NotificationsTrigger {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for NotificationsTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .relative()
            .flex_none()
            .child(
                icon_button(
                    "open-notifications",
                    IconName::Bell,
                    format!("Notifications ({} unread)", self.unread),
                )
                .when(self.selected, |button| button.secondary()),
            )
            .when(self.unread > 0, |bell| {
                bell.child(
                    div()
                        .absolute()
                        .top_neg_0p5()
                        .right_neg_0p5()
                        .child(UnreadBadge::new(self.unread)),
                )
            })
    }
}

pub(super) fn notifications(workspace: WeakEntity<Workspace>, cx: &App) -> Popover {
    let unread = crate::notifications::inbox::unread_count(cx);
    Popover::new("notifications-popover")
        .anchor(Anchor::TopRight)
        .arrow(false)
        .offset(px(-8.5))
        .p_0()
        .bg(cx.theme().colors.bg)
        .rounded(gpui_kit::component::Theme::global(cx).radius)
        .overflow_hidden()
        .trigger(NotificationsTrigger {
            unread,
            selected: false,
        })
        .content(move |_, window, cx| {
            let margin = cx.theme().window_margin() * 4.0;
            let size = window.viewport_size();
            let rem = cx.theme().base_rem();
            div()
                .w(rems(24.0).to_pixels(rem).min(size.width - margin))
                .h(rems(38.0).to_pixels(rem).min(size.height - margin))
                .children(workspace.upgrade().and_then(|workspace| {
                    workspace
                        .read(cx)
                        .pages()
                        .map(|pages| pages.notifications.clone())
                }))
        })
}
