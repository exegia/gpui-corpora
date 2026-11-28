use corpora_ui::atoms::button::Button;
use corpora_ui::ely::{
    forms::Switch,
    settings::{SettingsRow, SettingsSection},
};
use gpui::{App, IntoElement, SharedString};

use crate::app::{self, LOCALE_EN, LOCALE_ZH_CN};

mod section;
mod shortcuts_section;
mod storage_section;
mod theme_picker;

pub use section::section;
pub use shortcuts_section::shortcuts_section;
pub use storage_section::storage_section;
