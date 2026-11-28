#[allow(unused_imports)]
use super::*;

pub(crate) fn outline(id: &'static str, key: &str) -> Button {
    Button::new(id)
        .label(crate::i18n::localize(key))
        .with_kind(ButtonKind::Outline)
}
