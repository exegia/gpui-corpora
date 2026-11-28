use corpora_ui::{
    atoms::button::{AtomSize, Button, ButtonKind, icon},
    ely::{
        primitives::IconName,
        theme::ActiveTheme,
        typography::{Heading, Paragraph},
    },
};
use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*};

const KINDS: [(ButtonKind, &str); 7] = [
    (ButtonKind::Primary, "Primary"),
    (ButtonKind::Secondary, "Secondary"),
    (ButtonKind::Outline, "Outline"),
    (ButtonKind::Ghost, "Ghost"),
    (ButtonKind::Destructive, "Destructive"),
    (ButtonKind::DestructiveOutline, "Destructive outline"),
    (ButtonKind::Glass, "Glass"),
];
const SIZES: [(AtomSize, &str); 6] = [
    (AtomSize::Xs, "xs"),
    (AtomSize::Sm, "sm"),
    (AtomSize::Md, "md"),
    (AtomSize::Lg, "lg"),
    (AtomSize::Xl, "xl"),
    (AtomSize::Xxl, "xxl"),
];

/// Exercises the published button with application actions and theme settings.
pub struct ButtonShowcase {
    kind: ButtonKind,
    size: AtomSize,
    loading: bool,
    disabled: bool,
    clicks: usize,
}
impl ButtonShowcase {
    pub fn new() -> Self {
        Self {
            kind: ButtonKind::Primary,
            size: AtomSize::Md,
            loading: false,
            disabled: false,
            clicks: 0,
        }
    }
}
fn control_group(
    label: &'static str,
    children: impl IntoIterator<Item = Button>,
    cx: &App,
) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child(label),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .children(children),
        )
}
fn choice(group: &'static str, name: &'static str, selected: bool) -> Button {
    Button::new((gpui::ElementId::from(group), name))
        .label(name)
        .tooltip(format!("{group} {name}"))
        .with_atom_size(AtomSize::Sm)
        .with_kind(if selected {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        })
}
impl Render for ButtonShowcase {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = Button::new("button-preview")
            .glass_spec(corpora_ui::atoms::button::glass_button_spec(cx))
            .with_kind(self.kind)
            .with_atom_size(self.size)
            .loading(self.loading)
            .disabled(self.disabled)
            .label("Button")
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            }));
        let controls = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(control_group(
                "Variant",
                KINDS.map(|(kind, name)| {
                    choice("variant", name, self.kind == kind).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.kind = kind;
                            cx.notify();
                        },
                    ))
                }),
                cx,
            ))
            .child(control_group(
                "Size",
                SIZES.map(|(size, name)| {
                    choice("size", name, self.size == size).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.size = size;
                            cx.notify();
                        },
                    ))
                }),
                cx,
            ))
            .child(control_group(
                "Loading",
                [false, true].map(|value| {
                    choice(
                        "loading",
                        if value { "true" } else { "false" },
                        self.loading == value,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.loading = value;
                        cx.notify();
                    }))
                }),
                cx,
            ))
            .child(control_group(
                "Disabled",
                [false, true].map(|value| {
                    choice(
                        "disabled",
                        if value { "true" } else { "false" },
                        self.disabled == value,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.disabled = value;
                        cx.notify();
                    }))
                }),
                cx,
            ))
            .child(
                div()
                    .id("button-click-count")
                    .text_sm()
                    .child(format!("Activated {} times", self.clicks)),
            );
        let variants = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .children(KINDS.map(|(kind, name)| {
                Button::new((gpui::ElementId::from("example-variant"), name))
                    .glass_spec(corpora_ui::atoms::button::glass_button_spec(cx))
                    .label(name)
                    .with_kind(kind)
            }));
        let sizes = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .children(SIZES.map(|(size, name)| {
                Button::new((gpui::ElementId::from("example-size"), name))
                    .label(name)
                    .with_atom_size(size)
            }));
        let states = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .child(Button::new("example-loading").label("Saving").loading(true))
            .child(
                Button::new("example-disabled")
                    .label("Unavailable")
                    .disabled(true),
            )
            .child(
                Button::new("example-composition")
                    .label("Open manuscript")
                    .icon(icon(IconName::BookOpen)),
            )
            .child(
                Button::new("example-copy")
                    .label("Copy sample")
                    .icon(icon(IconName::Copy))
                    .copy_feedback()
                    .on_click(|_, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string("Corpora UI".into()))
                    }),
            );
        div().id("button-showcase").w_full().min_w_0().flex().flex_col().gap_8()
            .child(div().flex().flex_col().gap_2().child(Heading::h1("Button"))
                .child(Paragraph::new("Published Corpora UI buttons: variants, sizes, loading, and disabled states.")))
            .child(super::example("Playground", "Activate with a click, Enter, or Space.",
                div().flex().flex_col().gap_6().child(div().flex().justify_center().p_6().child(preview)).child(controls),cx))
            .child(super::example("Variants", "Seven treatments from the published design system.",variants,cx))
            .child(super::example("Sizes", "The shared atom size scale follows interface zoom.",sizes,cx))
            .child(super::example("States and composition", "Loading, disabled, leading icons, and copy feedback.",states,cx))
    }
}
#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
