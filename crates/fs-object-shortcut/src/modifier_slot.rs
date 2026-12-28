//! The modifier named by a word of a shortcut text.
//!
//! Pattern: Specification - a word is a modifier or it is not.

use crate::Modifiers;

pub(crate) fn modifier_slot<'a>(m: &'a mut Modifiers, name: &str) -> Option<&'a mut bool> {
    match name.to_ascii_lowercase().as_str() {
        "primary" => Some(&mut m.primary),
        "control" | "ctrl" => Some(&mut m.control),
        "alt" => Some(&mut m.alt),
        "shift" => Some(&mut m.shift),
        "meta" => Some(&mut m.meta),
        _ => None,
    }
}
