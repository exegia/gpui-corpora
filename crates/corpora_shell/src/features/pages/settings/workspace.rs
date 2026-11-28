use corpora_ui::atoms::button::Button;
use corpora_ui::ely::{
    settings::{SettingsRow, SettingsSection},
    shell::set_dock_badge,
};
use gpui::{App, IntoElement, WeakEntity};

use crate::shell::Workspace;

/// Window-chrome previews: the loading skeleton and the Dock badge.
pub fn section(workspace: Option<WeakEntity<Workspace>>, cx: &App) -> impl IntoElement + use<> {
    let badge = workspace
        .as_ref()
        .and_then(WeakEntity::upgrade)
        .is_some_and(|entity| entity.read(cx).badge);
    let available = workspace.as_ref().and_then(WeakEntity::upgrade).is_some();
    let loading = workspace.clone();
    SettingsSection::new(crate::i18n::localize("settings_section_workspace"))
        .description(crate::i18n::localize("settings_workspace_desc"))
        .row(
            SettingsRow::new(crate::i18n::localize("settings_preview_loading")).control(
                Button::new("preview-loading")
                    .label(crate::i18n::localize("settings_preview"))
                    .disabled(!available)
                    .on_click(move |_, _, cx| {
                        if let Some(loading) = &loading {
                            loading
                                .update(cx, |workspace, cx| workspace.preview_loading(cx))
                                .ok();
                        }
                    }),
            ),
        )
        .row(
            SettingsRow::new(crate::i18n::localize("settings_preview_dock_badge")).control(
                Button::new("toggle-badge")
                    .label(crate::i18n::localize(if badge {
                        "settings_clear_dock_badge"
                    } else {
                        "settings_preview"
                    }))
                    .disabled(!available)
                    .on_click(move |_, _, cx| {
                        if let Some(workspace) = &workspace {
                            workspace
                                .update(cx, |state, cx| {
                                    let next = !state.badge;
                                    match set_dock_badge(next.then_some("1")) {
                                        Ok(()) => {
                                            state.badge = next;
                                            cx.notify();
                                        }
                                        Err(error) => tracing::warn!(
                                            target: "corpora::settings",
                                            %error,
                                            "dock badge unavailable"
                                        ),
                                    }
                                })
                                .ok();
                        }
                    }),
            ),
        )
}
