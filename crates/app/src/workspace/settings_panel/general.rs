//! Settings › General: the language, how Arke starts and stays in the background (`startup.rs`
//! draws those), and the settings' own data: the backup, temporary files and "Reset all"
//! (`reset.rs`). The portable copy's note heads this page and Integration.

use std::borrow::Cow;

use gpui::{AnyElement, ClickEvent, Context, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, choice, expander, text_button};
use super::{Page, SettingsPanel, backup};
use crate::assets::Icon;
use crate::settings::Language;
use crate::theme;

/// The languages, the system's first. Language names are written in their own language, so every
/// locale uses the same strings.
pub(super) fn language_options() -> [(Language, Cow<'static, str>); 12] {
    [
        (Language::System, t!("settings.language_system")),
        (Language::ZhTw, t!("settings.language_zh")),
        (Language::ZhCn, t!("settings.language_zh_cn")),
        (Language::En, t!("settings.language_en")),
        (Language::Ja, t!("settings.language_ja")),
        (Language::De, t!("settings.language_de")),
        (Language::Es, t!("settings.language_es")),
        (Language::PtBr, t!("settings.language_pt_br")),
        (Language::Ru, t!("settings.language_ru")),
        (Language::Fr, t!("settings.language_fr")),
        (Language::Ko, t!("settings.language_ko")),
        (Language::Th, t!("settings.language_th")),
    ]
}

pub(super) fn language(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Globe,
        t!("settings.language"),
        None,
        choice(
            "language",
            &language_options(),
            p.s.language,
            |st, v| st.language = v,
            p.ui,
        ),
    )
}

/// A portable copy writes nothing outside its folder: this says why what would is off (#345).
/// Only drawn in a portable copy (`registry.rs`).
pub(super) fn portable_note(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .px(theme::s_4())
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(t!("settings.portable").to_string())
        .into_any_element()
}

/// The settings' backup: export to Downloads, import from a file, and how it went.
pub(super) fn backup(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let body = backup::backup_body(p.panel.backup.as_ref(), &p.panel.import_input, p.window, cx);
    expander(
        "backup",
        Icon::Restore,
        t!("backup.title"),
        t!("backup.desc"),
        backup::backup_summary(),
        p.panel.expanded.contains("backup"),
        body,
        cx,
    )
}

/// Temporary files under the portable `data\temp` folder. Only drawn in a portable copy
/// (`registry.rs`); clearing runs off the UI thread.
pub(super) fn temp_files(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Trash,
        t!("settings.temp_files"),
        Some(t!("settings.temp_files_desc")),
        text_button(
            "clear-temp-files",
            t!("settings.clear_temp_files"),
            cx.listener(|_, _: &ClickEvent, _, cx| SettingsPanel::clear_temp_files(cx)),
        ),
    )
}

impl SettingsPanel {
    pub(super) fn clear_temp_files(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_spawn(async {
                if crate::paths::is_portable() {
                    clear_dir(&crate::paths::scratch_dir());
                }
            })
            .await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }
}

/// Deletes the entries in `dir`, skipping files in use; a missing folder is fine.
fn clear_dir(dir: &std::path::Path) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        Err(err) => {
            log::warn!("listing temporary files in {}: {err}", dir.display());
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let result = match entry.file_type() {
            Ok(kind) if kind.is_dir() && !kind.is_symlink() => std::fs::remove_dir_all(&path),
            _ => std::fs::remove_file(&path),
        };
        if let Err(err) = result {
            log::warn!("temporary file {} not cleared: {err}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearing_temporary_files_removes_entries_and_keeps_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        std::fs::create_dir_all(path.join("remote").join("nested")).unwrap();
        std::fs::write(path.join("remote").join("nested").join("a.bin"), b"x").unwrap();
        std::fs::write(path.join("list-1.txt"), b"y").unwrap();
        clear_dir(path);
        assert!(path.is_dir(), "the folder stays");
        assert_eq!(std::fs::read_dir(path).unwrap().count(), 0);
        clear_dir(&path.join("missing"));
    }
}
