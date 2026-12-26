use std::collections::BTreeMap;

use steam_core::error_code::ErrorCode;
use steam_kit::folders::Folders;
use steam_kit::locale::Language;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};

use super::same_path;
use crate::retained_accounts::SavedAccountProfile;

pub const MAX_NOTE_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct Settings {
    pub language: Language,
    pub show_account_names: bool,
    pub show_steam_ids: bool,
    pub show_installation_selector: bool,
    pub tracking_enabled: bool,
    pub close_to_tray: bool,
    pub update_interval: UpdateInterval,
    pub search_scope: SearchScope,
    pub vault_lock_interval: VaultLockInterval,
    pub last_update_check_at: Option<u64>,
    pub hidden_installations: Vec<String>,
    pub custom_installations: Vec<String>,
    pub folders: Folders,
    pub account_notes: BTreeMap<String, String>,
    // ! Could be neither parsed nor exported to a
    // recovery file yet: written back as they were found.
    pub unreadable_account_notes: Vec<String>,
    pub guard_account_profiles: BTreeMap<String, SavedAccountProfile>,
    pub vault_offer_dismissed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Auto,
            show_account_names: false,
            show_steam_ids: false,
            show_installation_selector: true,
            tracking_enabled: true,
            close_to_tray: true,
            update_interval: UpdateInterval::SixHours,
            search_scope: SearchScope::Both,
            vault_lock_interval: VaultLockInterval::Startup,
            last_update_check_at: None,
            hidden_installations: Vec::new(),
            custom_installations: Vec::new(),
            folders: Folders::default(),
            account_notes: BTreeMap::new(),
            unreadable_account_notes: Vec::new(),
            guard_account_profiles: BTreeMap::new(),
            vault_offer_dismissed: false,
        }
    }
}

impl Settings {
    pub fn masked(&self) -> bool {
        !self.show_account_names
    }

    pub fn is_hidden(&self, root: &str) -> bool {
        self.hidden_installations
            .iter()
            .any(|candidate| same_path(candidate, root))
    }

    pub fn is_custom(&self, root: &str) -> bool {
        self.custom_installations
            .iter()
            .any(|candidate| same_path(candidate, root))
    }

    pub fn hide(&mut self, root: &str) {
        if !self.is_hidden(root) {
            self.hidden_installations.push(root.to_string());
        }
    }

    pub fn show(&mut self, root: &str) {
        self.hidden_installations
            .retain(|candidate| !same_path(candidate, root));
    }

    pub fn add_custom(&mut self, root: &str) {
        if !self.is_custom(root) {
            self.custom_installations.push(root.to_string());
        }
        self.show(root);
    }

    pub fn remove_custom(&mut self, root: &str) {
        self.custom_installations
            .retain(|candidate| !same_path(candidate, root));
        self.show(root);
    }

    pub fn set_account_note(&mut self, steam_id: &str, note: &str) -> Result<(), ErrorCode> {
        if note.len() > MAX_NOTE_BYTES {
            return Err(ErrorCode::NoteTooLong);
        }
        if !is_note_markup(note) {
            return Err(ErrorCode::InvalidNote);
        }
        if note.trim().is_empty() {
            self.account_notes.remove(steam_id);
        } else {
            self.account_notes
                .insert(steam_id.to_string(), note.to_string());
        }
        Ok(())
    }

    pub fn account_note(&self, steam_id: &str) -> Option<&str> {
        self.account_notes.get(steam_id).map(String::as_str)
    }
}

// ! Notes reach `innerHTML`: anything but the sanitiser's own output is refused.
fn is_note_markup(note: &str) -> bool {
    let mut rest = note;
    while let Some(start) = rest.find(['<', '>']) {
        let tag = &rest[start..];
        let Some(end) = tag.find('>').filter(|_| tag.starts_with('<')) else {
            return false;
        };
        if !is_note_tag(&tag[1..end]) {
            return false;
        }
        rest = &tag[end + 1..];
    }
    true
}

fn is_note_tag(tag: &str) -> bool {
    const BLOCKS: [&str; 9] = ["b", "i", "u", "s", "div", "ul", "ol", "li", "span"];
    if tag == "br" || BLOCKS.contains(&tag.strip_prefix('/').unwrap_or("")) {
        return true;
    }
    if tag != "span" && BLOCKS.contains(&tag) {
        return true;
    }
    tag.strip_prefix("span style=\"color:#")
        .and_then(|rest| rest.strip_suffix('"'))
        .is_some_and(|hex| {
            hex.len() == 6
                && hex
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
}
