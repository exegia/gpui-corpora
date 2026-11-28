use corpora_ui::atoms::button::Button;
use corpora_ui::ely::{
    feedback::EmptyState,
    layout::{Card, CardHeader},
    primitives::IconName,
    project::{Priority, PriorityIndicator, Status, StatusSelect},
    typography::{Caption, Heading, Overline, Paragraph},
};
use gpui::{App, Div, WeakEntity, div, prelude::*};
use gpui_router::{use_navigate, use_params};

use crate::shell::Workspace;

mod authentication;
mod corpus;
mod empty;
mod explore_detail;
mod home;
mod information;
mod license;
mod license_create;
mod licenses;
pub mod native;
mod nav_button;
mod not_found;
mod page;
mod parameter;
mod project;
mod projects;
mod statuses;

pub use authentication::authentication;
pub use corpus::{CorpusPage, CorpusSession};
use empty::empty;
pub use explore_detail::explore_detail;
pub use home::home;
pub use information::information;
pub use license::license;
pub use license_create::license_create;
pub use licenses::licenses;
pub use nav_button::nav_button;
pub use not_found::not_found;
use page::page;
use parameter::parameter;
pub use project::project;
pub use projects::projects;

pub use statuses::statuses;
