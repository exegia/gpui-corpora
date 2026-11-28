//! Adapts the Default theme to Kit's component tokens.
use crate::ely::theme::Mode;
use crate::styles::palette::{build, color};
use gpui_kit::component::ThemeColor;

pub(super) fn colors(mode: Mode) -> ThemeColor {
    let p = build(mode);
    let role = |name| color(name, mode);
    let mut colors = ThemeColor::default();
    // Kit uses accent for Ghost hover and halves its alpha in dark mode.
    colors.accent = p.fg.opacity(if matches!(mode, Mode::Dark) {
        0.16
    } else {
        0.08
    });
    colors.accent_foreground = p.fg;
    colors.accordion = p.surface;
    colors.background = p.bg;
    colors.border = p.border;
    colors.button = p.surface;
    colors.button_active = p.fg.opacity(0.12);
    colors.button_foreground = p.fg;
    colors.button_hover = p.hover;
    colors.button_danger = p.danger;
    colors.button_danger_active = p.danger;
    colors.button_danger_foreground = role("on-danger");
    colors.button_danger_hover = p.danger;
    colors.button_info = p.info;
    colors.button_info_active = p.info;
    colors.button_info_foreground = role("on-info");
    colors.button_info_hover = p.info;
    colors.button_primary = p.accent;
    colors.button_primary_active = p.accent_hover;
    colors.button_primary_foreground = p.on_accent;
    colors.button_primary_hover = p.accent_hover;
    colors.button_secondary = role("secondary");
    colors.button_secondary_active = role("secondary-active");
    colors.button_secondary_foreground = role("on-secondary");
    colors.button_secondary_hover = role("secondary-hover");
    colors.button_success = p.success;
    colors.button_success_active = p.success;
    colors.button_success_foreground = role("on-success");
    colors.button_success_hover = p.success;
    colors.button_warning = p.warning;
    colors.button_warning_active = p.warning;
    colors.button_warning_foreground = role("on-warning");
    colors.button_warning_hover = p.warning;
    colors.group_box = p.surface;
    colors.group_box_foreground = p.fg;
    colors.caret = p.accent;
    colors.chart_1 = p.chart[0];
    colors.chart_2 = p.chart[1];
    colors.chart_3 = p.chart[2];
    colors.chart_4 = p.chart[3];
    colors.chart_5 = p.chart[4];
    colors.chart_bullish = p.success;
    colors.chart_bearish = p.danger;
    colors.chart_grid = role("border-subtle");
    colors.danger = p.danger;
    colors.danger_active = p.danger;
    colors.danger_foreground = role("on-danger");
    colors.danger_hover = p.danger;
    colors.description_list_label = p.sunken;
    colors.description_list_label_foreground = p.fg;
    colors.drag_border = p.accent;
    colors.drop_target = p.selection;
    colors.foreground = p.fg;
    colors.info = p.info;
    colors.info_active = p.info;
    colors.info_foreground = role("on-info");
    colors.info_hover = p.info;
    colors.input = p.border;
    colors.link = p.link;
    colors.link_active = p.link;
    colors.link_hover = p.link;
    colors.list = p.surface;
    colors.list_active = p.active;
    colors.list_active_border = p.focus;
    colors.list_even = p.sunken;
    colors.list_head = p.sunken;
    colors.list_hover = p.hover;
    colors.muted = p.sunken;
    colors.muted_foreground = p.fg_muted;
    colors.popover = p.overlay;
    colors.popover_foreground = p.fg;
    colors.primary = p.accent;
    colors.primary_active = p.accent_hover;
    colors.primary_foreground = p.on_accent;
    colors.primary_hover = p.accent_hover;
    colors.progress_bar = p.accent;
    colors.ring = p.focus.opacity(0.0);
    colors.scrollbar = p.bg.opacity(0.0);
    colors.scrollbar_thumb = p.fg_subtle;
    colors.scrollbar_thumb_hover = p.fg_muted;
    // Kit Ghost buttons read the generic secondary foreground. Keep this
    // neutral; filled Secondary buttons use the button-specific roles above.
    colors.secondary = p.sunken;
    colors.secondary_active = p.active;
    colors.secondary_foreground = p.fg;
    colors.secondary_hover = p.hover;
    colors.selection = p.selection;
    colors.sidebar = p.surface;
    colors.sidebar_accent = p.selection;
    colors.sidebar_accent_foreground = p.fg;
    colors.sidebar_border = p.border;
    colors.sidebar_foreground = p.fg;
    colors.sidebar_primary = p.accent;
    colors.sidebar_primary_foreground = p.on_accent;
    colors.skeleton = p.sunken;
    colors.slider_bar = p.accent;
    colors.slider_thumb = p.surface;
    colors.success = p.success;
    colors.success_foreground = role("on-success");
    colors.success_hover = p.success;
    colors.success_active = p.success;
    colors.switch = p.sunken;
    colors.switch_thumb = p.surface;
    colors.tab = p.surface;
    colors.tab_active = p.active;
    colors.tab_active_foreground = p.fg;
    colors.tab_bar = p.surface;
    colors.tab_bar_segmented = p.sunken;
    colors.tab_foreground = p.fg_muted;
    colors.table = p.surface;
    colors.table_active = p.active;
    colors.table_active_border = p.focus;
    colors.table_even = p.sunken;
    colors.table_head = p.sunken;
    colors.table_head_foreground = p.fg;
    colors.table_foot = p.sunken;
    colors.table_foot_foreground = p.fg;
    colors.table_hover = p.hover;
    colors.table_row_border = role("border-subtle");
    colors.title_bar = p.surface;
    colors.title_bar_border = p.border;
    colors.status_bar = p.surface;
    colors.status_bar_border = p.border;
    colors.warning = p.warning;
    colors.warning_active = p.warning;
    colors.warning_hover = p.warning;
    colors.warning_foreground = role("on-warning");
    colors.overlay = p.backdrop;
    colors.window_border = p.border;
    colors.red = p.ansi[1];
    colors.red_light = p.ansi[9];
    colors.green = p.ansi[2];
    colors.green_light = p.ansi[10];
    colors.blue = p.ansi[4];
    colors.blue_light = p.ansi[12];
    colors.yellow = p.ansi[3];
    colors.yellow_light = p.ansi[11];
    colors.magenta = p.ansi[5];
    colors.magenta_light = p.ansi[13];
    colors.cyan = p.ansi[6];
    colors.cyan_light = p.ansi[14];
    colors
}

pub(super) fn highlight(mode: Mode) -> gpui_kit::component::highlighter::HighlightTheme {
    use gpui_kit::component::highlighter::{HighlightTheme, ThemeStyle};
    let p = build(mode);
    let style = |color| {
        // Kit keeps ThemeStyle's fields private; its public serde format accepts colors.
        let fields = toml::Table::from_iter([(
            "color".into(),
            toml::Value::try_from(color).expect("syntax color"),
        )]);
        fields.try_into::<ThemeStyle>().expect("syntax style")
    };
    let mut theme = match mode {
        Mode::Light => HighlightTheme::default_light(),
        Mode::Dark => HighlightTheme::default_dark(),
    }
    .as_ref()
    .clone();
    theme.name = "Default".into();
    theme.appearance = match mode {
        Mode::Light => gpui_kit::component::ThemeMode::Light,
        Mode::Dark => gpui_kit::component::ThemeMode::Dark,
    };
    theme.style.editor_background = Some(p.bg);
    theme.style.editor_foreground = Some(p.fg);
    theme.style.editor_active_line = Some(p.hover);
    theme.style.editor_line_number = Some(p.fg_muted);
    theme.style.editor_active_line_number = Some(p.fg);
    theme.style.editor_invisible = Some(p.fg_subtle);
    theme.style.editor_gutter_background = Some(p.sunken);
    theme.style.syntax.attribute = Some(style(p.syntax.attribute));
    theme.style.syntax.boolean = Some(style(p.syntax.constant));
    theme.style.syntax.comment = Some(style(p.syntax.comment));
    theme.style.syntax.comment_doc = Some(style(p.syntax.comment));
    theme.style.syntax.constant = Some(style(p.syntax.constant));
    theme.style.syntax.constructor = Some(style(p.syntax.type_name));
    theme.style.syntax.embedded = Some(style(p.syntax.variable));
    theme.style.syntax.emphasis = Some(style(p.syntax.variable));
    theme.style.syntax.emphasis_strong = Some(style(p.syntax.variable));
    theme.style.syntax.enum_ = Some(style(p.syntax.type_name));
    theme.style.syntax.function = Some(style(p.syntax.function));
    theme.style.syntax.hint = Some(style(p.syntax.variable));
    theme.style.syntax.keyword = Some(style(p.syntax.keyword));
    theme.style.syntax.label = Some(style(p.syntax.attribute));
    theme.style.syntax.link_text = Some(style(p.syntax.variable));
    theme.style.syntax.link_uri = Some(style(p.syntax.variable));
    theme.style.syntax.number = Some(style(p.syntax.number));
    theme.style.syntax.operator = Some(style(p.syntax.operator));
    theme.style.syntax.predictive = Some(style(p.syntax.variable));
    theme.style.syntax.preproc = Some(style(p.syntax.keyword));
    theme.style.syntax.primary = Some(style(p.syntax.variable));
    theme.style.syntax.property = Some(style(p.syntax.property));
    theme.style.syntax.punctuation = Some(style(p.syntax.punctuation));
    theme.style.syntax.punctuation_bracket = Some(style(p.syntax.punctuation));
    theme.style.syntax.punctuation_delimiter = Some(style(p.syntax.punctuation));
    theme.style.syntax.punctuation_list_marker = Some(style(p.syntax.punctuation));
    theme.style.syntax.punctuation_special = Some(style(p.syntax.punctuation));
    theme.style.syntax.string = Some(style(p.syntax.string));
    theme.style.syntax.string_escape = Some(style(p.syntax.string));
    theme.style.syntax.string_regex = Some(style(p.syntax.string));
    theme.style.syntax.string_special = Some(style(p.syntax.string));
    theme.style.syntax.string_special_symbol = Some(style(p.syntax.string));
    theme.style.syntax.tag = Some(style(p.syntax.tag));
    theme.style.syntax.tag_doctype = Some(style(p.syntax.tag));
    theme.style.syntax.text_code_span = Some(style(p.syntax.variable));
    theme.style.syntax.text_literal = Some(style(p.syntax.variable));
    theme.style.syntax.title = Some(style(p.syntax.function));
    theme.style.syntax.type_ = Some(style(p.syntax.type_name));
    theme.style.syntax.variable = Some(style(p.syntax.variable));
    theme.style.syntax.variable_special = Some(style(p.syntax.variable));
    theme.style.syntax.variant = Some(style(p.syntax.constant));
    theme
}
