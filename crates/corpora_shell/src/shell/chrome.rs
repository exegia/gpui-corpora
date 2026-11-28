use corpora_ui::atoms::button::{Button, ButtonKind, IconButton, icon, icon_button};
use corpora_ui::ely::theme::ActiveTheme;
use corpora_ui::ely::{motion::Skeleton, primitives::IconName, shell::TitleBar};
use gpui::{App, IntoElement, Rems, StyleRefinement, WeakEntity, Window, div, prelude::*, rems};
use gpui_kit::component::{Disableable as _, button::ButtonVariants as _};
use gpui_router::{Outlet, use_location};

use super::{EMPTY_TAB_PREFIX, Workspace};
use crate::{navigation, routes};

mod activity;
mod brand;
mod frame;
mod notifications;
mod panels;
mod style_chrome;
mod tabs;

pub use brand::{LOGO_SVG, logo, register_brand_fonts};
pub use frame::frame;
pub(super) use style_chrome::style_chrome;

pub(crate) const TITLEBAR_PADDING: Rems = rems(0.3);
