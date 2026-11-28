use crate::ely::theme::Palette;
use gpui::Hsla;

pub(super) const VERTICAL_TAB_RADIUS: f32 = 14.;
pub(super) const VERTICAL_TAB_LABEL_SIZE: f32 = 9.;
pub(super) const HORIZONTAL_TAB_GAP: f32 = 6.;

/// Workspace tab colors are shared by both layouts.
pub(super) fn content_color(colors: &Palette, active: bool) -> Hsla {
    if active {
        colors.fg
    } else {
        colors.fg.opacity(0.6)
    }
}

/// A neutral white wash distinguishes workspace tabs from the title bar.
pub(super) fn glass_spec(cx: &gpui::App, strength: f32) -> corpora_design::atoms::GlassSpec {
    let mut spec =
        crate::atoms::button::glass_button_spec(cx).tint(gpui::white().opacity(0.14 * strength));
    spec.blur_radius *= strength;
    spec.lens *= strength;
    spec.magnify *= strength;
    // Preserve the backdrop luminance so the white wash never becomes gray.
    spec.gain_light = 1.;
    spec.gain_dark = 1.;
    for edge in [
        &mut spec.edges.top,
        &mut spec.edges.right,
        &mut spec.edges.bottom,
        &mut spec.edges.left,
    ] {
        edge.brightness *= strength;
    }
    spec
}
