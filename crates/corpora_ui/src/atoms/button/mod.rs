//! Published Corpora UI buttons shared by the application.

pub use corpora_design::atoms::{Button, ButtonKind};
pub use corpora_design::foundations::{AtomSize, Radius};
pub use gpui_kit::component::button::Button as IconButton;

use gpui::{ElementId, SharedString, Styled as _, rems};
use gpui_kit::component::button::ButtonVariants as _;

/// Untinted glass while the app consumes the published 0.1.0 defaults.
/// Call `.tint(color)` on the returned spec for an explicit colored surface.
pub fn glass_button_spec(cx: &gpui::App) -> corpora_design::atoms::GlassSpec {
    corpora_design::atoms::GlassSpec::button(cx).tint(gpui::transparent_black())
}

/// Keeps the application's icon assets while Corpora UI owns button rendering.
pub fn icon(name: crate::ely::primitives::IconName) -> gpui_kit::component::Icon {
    gpui_kit::component::Icon::default().path(name.path())
}

/// The published icon-only button lacks an independent accessible-name hook.
pub fn icon_button(
    id: impl Into<ElementId>,
    name: crate::ely::primitives::IconName,
    label: impl Into<SharedString>,
) -> IconButton {
    let label = label.into();
    IconButton::new(id)
        .icon(icon(name))
        .accessibility_label(label.clone())
        .tooltip(label)
        .ghost()
        .cursor_pointer()
        .rounded_full()
        .size(rems(2.))
}

#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
