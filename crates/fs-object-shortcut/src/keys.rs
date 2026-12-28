//! The key names and the one normal form of a key.
//!
//! Pattern: Specification - a part of a text is a key or it is not; a key has one spelling.

use crate::ShortcutError;

/// The key names besides a single character (the values of `KeyboardEvent.key`).
pub(crate) const NAMED_KEYS: &[&str] = &[
    "Enter",
    "Escape",
    "Tab",
    "Space",
    "Backspace",
    "Delete",
    "Insert",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "ContextMenu",
];

pub(crate) fn normal_key(part: &str) -> Result<String, ShortcutError> {
    let mut chars = part.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_control() || c.is_whitespace() {
            return Err(ShortcutError::UnknownKey(part.to_owned()));
        }
        // The upper case of one character, unless it becomes several (`ß` -> `SS`): then the character stays as it is, so
        // `parse` of what `aria` wrote is the same shortcut.
        let mut upper = c.to_uppercase();
        return Ok(match (upper.next(), upper.next()) {
            (Some(one), None) => one.to_string(),
            _ => c.to_string(),
        });
    }
    if let Some(name) = NAMED_KEYS.iter().find(|n| n.eq_ignore_ascii_case(part)) {
        return Ok((*name).to_owned());
    }
    if let Some(number) = part
        .strip_prefix(['F', 'f'])
        .and_then(|n| n.parse::<u8>().ok())
        && (1..=24).contains(&number)
    {
        return Ok(format!("F{number}"));
    }
    Err(ShortcutError::UnknownKey(part.to_owned()))
}
