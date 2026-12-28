//! A shortcut: modifiers and one key, read from and written to the `aria-keyshortcuts` text plus `Primary`.
//!
//! Pattern: Value Object with a parser (text to value) and its inverse (`aria()`); the pair is a round trip.

use crate::keys::normal_key;
use crate::modifier_slot::modifier_slot;
use crate::{Modifiers, Platform, ShortcutError};

/// The most shortcuts one list holds.
pub const LIST_MAX: usize = 32;

/// `Primary` is Control or Meta on a platform, so naming it with either is naming one key twice there.
fn refuse_primary_with_its_key(modifiers: Modifiers) -> Result<(), ShortcutError> {
    if modifiers.primary {
        for (on, name) in [(modifiers.control, "Control"), (modifiers.meta, "Meta")] {
            if on {
                return Err(ShortcutError::PrimaryAndItsKey(name.to_owned()));
            }
        }
    }
    Ok(())
}

/// One shortcut: modifiers and one key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Shortcut {
    modifiers: Modifiers,
    key: String,
}

impl Shortcut {
    /// The modifiers.
    #[must_use]
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// The key: one upper-case character, or a name (`Enter`, `F5`, `ArrowUp`).
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The combination of `modifiers` and the key named `key` (a character or a name as in [`Shortcut::parse`]); a pressed key
    /// of a keyboard event becomes a value that [`Shortcut::same_as`] can compare.
    ///
    /// # Errors
    /// [`ShortcutError::NoKey`] for an empty key, [`ShortcutError::UnknownKey`] for a word that is no key name.
    pub fn new(modifiers: Modifiers, key: &str) -> Result<Self, ShortcutError> {
        if key.is_empty() {
            return Err(ShortcutError::NoKey);
        }
        refuse_primary_with_its_key(modifiers)?;
        Ok(Self {
            modifiers,
            key: normal_key(key)?,
        })
    }

    /// Parse one shortcut: `Control+Shift+P`, `Primary+S`, `F1`, `Alt+ArrowDown`, `Primary++` (the plus key).
    ///
    /// # Errors
    /// [`ShortcutError`] if the text is empty, has a modifier twice, no key, two keys or an unknown name.
    pub fn parse(text: &str) -> Result<Self, ShortcutError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(ShortcutError::Empty);
        }
        // A trailing `+` is the plus key: `Primary++`, or `+` alone. Before it stands nothing or modifiers ending in `+`.
        let (head, mut key) = match text.strip_suffix('+') {
            Some("") => ("", Some("+".to_owned())),
            Some(rest) => match rest.strip_suffix('+') {
                Some(mods) => (mods, Some("+".to_owned())),
                None => return Err(ShortcutError::NoKey),
            },
            None => (text, None),
        };
        let plus_key = key.is_some();
        let mut modifiers = Modifiers::default();
        for part in head.split('+').filter(|p| !p.is_empty() || !plus_key) {
            if let Some(slot) = modifier_slot(&mut modifiers, part) {
                if key.is_some() && !plus_key {
                    return Err(ShortcutError::ModifierAfterKey(part.to_owned()));
                }
                if *slot {
                    return Err(ShortcutError::DuplicateModifier(part.to_owned()));
                }
                *slot = true;
            } else if key.is_some() {
                return Err(ShortcutError::TwoKeys(part.to_owned()));
            } else {
                key = Some(normal_key(part)?);
            }
        }
        refuse_primary_with_its_key(modifiers)?;
        key.map(|key| Self { modifiers, key })
            .ok_or(ShortcutError::NoKey)
    }

    /// Parse several shortcuts separated by spaces (`Control+S Meta+S`), as `aria-keyshortcuts` writes them.
    ///
    /// # Errors
    /// The first error of [`Shortcut::parse`]; [`ShortcutError::TooMany`] for more than [`LIST_MAX`] shortcuts.
    pub fn parse_list(text: &str) -> Result<Vec<Self>, ShortcutError> {
        let mut out = Vec::new();
        for part in text.split_whitespace() {
            if out.len() == LIST_MAX {
                return Err(ShortcutError::TooMany);
            }
            out.push(Self::parse(part)?);
        }
        Ok(out)
    }

    /// The stored form, modifiers in a fixed order: `Primary+Control+Alt+Shift+Meta+Key`. `parse` of it is this shortcut.
    #[must_use]
    pub fn aria(&self) -> String {
        Self::spell(self.modifiers, &self.key)
    }

    /// The form for assistive technology (`aria-keyshortcuts` knows no `Primary`): `Primary` is replaced by what it is on
    /// `platform`, `Control` on Linux and Windows, `Meta` on macOS (`Control+N`, `Meta+N`).
    #[must_use]
    pub fn aria_resolved(&self, platform: Platform) -> String {
        Self::spell(self.modifiers.resolved(platform), &self.key)
    }

    fn spell(m: Modifiers, key: &str) -> String {
        let mut out = String::new();
        for (on, name) in [
            (m.primary, "Primary"),
            (m.control, "Control"),
            (m.alt, "Alt"),
            (m.shift, "Shift"),
            (m.meta, "Meta"),
        ] {
            if on {
                out.push_str(name);
                out.push('+');
            }
        }
        out.push_str(key);
        out
    }

    /// Is this the same key combination as `other` on `platform` (`Primary+S` and `Control+S` are on Linux)?
    #[must_use]
    pub fn same_as(&self, other: &Self, platform: Platform) -> bool {
        self.key == other.key
            && self.modifiers.resolved(platform) == other.modifiers.resolved(platform)
    }
}
