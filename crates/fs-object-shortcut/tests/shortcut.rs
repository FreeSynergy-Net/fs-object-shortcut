//! Rows of the shortcut notation: parser of the text (`aria-keyshortcuts` + `Primary`), round trip, `Primary` per platform.
//!
//! Pattern: Conformance rows.

use fs_object_shortcut::{LIST_MAX, Modifiers, Platform, Shortcut, ShortcutError};

fn s(text: &str) -> Shortcut {
    Shortcut::parse(text).unwrap()
}

#[test]
fn parses_modifiers_and_key_and_normalises_the_letter() {
    let sc = s("Control+Shift+p");
    assert!(sc.modifiers().control && sc.modifiers().shift);
    assert!(!sc.modifiers().alt && !sc.modifiers().meta && !sc.modifiers().primary);
    assert_eq!(sc.key(), "P");
    assert!(s("Primary+S").modifiers().primary);
    assert!(s("Alt+x").modifiers().alt);
    assert!(s("Meta+x").modifiers().meta);
}

#[test]
fn named_keys_and_function_keys() {
    assert_eq!(s("F1").key(), "F1");
    assert_eq!(s("f12").key(), "F12");
    assert_eq!(s("Alt+ArrowDown").key(), "ArrowDown");
    assert_eq!(s("delete").key(), "Delete");
    assert_eq!(
        Shortcut::parse("F25"),
        Err(ShortcutError::UnknownKey("F25".into()))
    );
    assert_eq!(
        Shortcut::parse("F0"),
        Err(ShortcutError::UnknownKey("F0".into()))
    );
    assert_eq!(s("F24").key(), "F24");
}

#[test]
fn the_plus_key() {
    let plus = s("Primary++");
    assert_eq!(plus.key(), "+");
    assert!(plus.modifiers().primary);
    assert_eq!(s("+").key(), "+");
    assert_eq!(s("Control+Shift++").aria(), "Control+Shift++");
    assert_eq!(Shortcut::parse("Control+"), Err(ShortcutError::NoKey));
}

#[test]
fn errors() {
    assert_eq!(Shortcut::parse(""), Err(ShortcutError::Empty));
    assert_eq!(Shortcut::parse("  "), Err(ShortcutError::Empty));
    assert_eq!(Shortcut::parse("Control+Shift"), Err(ShortcutError::NoKey));
    assert_eq!(
        Shortcut::parse("Control+Control+S"),
        Err(ShortcutError::DuplicateModifier("Control".into()))
    );
    assert_eq!(
        Shortcut::parse("Control+S+T"),
        Err(ShortcutError::TwoKeys("T".into()))
    );
    assert_eq!(
        Shortcut::parse("Control+Fnord"),
        Err(ShortcutError::UnknownKey("Fnord".into()))
    );
}

#[test]
fn round_trip_in_a_fixed_modifier_order() {
    for text in [
        "Primary+Shift+P",
        "Control+Alt+Delete",
        "Shift+Meta+ArrowLeft",
        "F5",
        "Control+Alt+Shift+Meta+Q",
        "Primary++",
    ] {
        assert_eq!(s(text).aria(), text);
        assert_eq!(s(&s(text).aria()), s(text));
    }
    assert_eq!(s("Shift+Control+s").aria(), "Control+Shift+S");
}

#[test]
fn a_list_is_separated_by_spaces() {
    let list = Shortcut::parse_list("Control+S  Meta+S").unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[1].aria(), "Meta+S");
    assert_eq!(Shortcut::parse_list("").unwrap().len(), 0);
    assert!(Shortcut::parse_list("Control+S Control").is_err());
}

#[test]
fn primary_is_control_off_the_mac_and_command_on_it() {
    let p = s("Primary+S");
    assert!(p.same_as(&s("Control+S"), Platform::Linux));
    assert!(p.same_as(&s("Control+S"), Platform::Windows));
    assert!(!p.same_as(&s("Control+S"), Platform::Apple));
    assert!(p.same_as(&s("Meta+S"), Platform::Apple));
    assert!(!p.same_as(&s("Meta+S"), Platform::Linux));
    assert!(!p.same_as(&s("Primary+T"), Platform::Linux));
    assert!(!p.same_as(&s("Primary+Shift+S"), Platform::Linux));
    assert!(!p.same_as(&s("Primary+Alt+S"), Platform::Linux));
}

#[test]
fn the_form_for_assistive_technology_has_no_primary() {
    let save = s("Primary+Shift+S");
    assert_eq!(
        save.aria(),
        "Primary+Shift+S",
        "the stored form keeps Primary"
    );
    assert_eq!(save.aria_resolved(Platform::Linux), "Control+Shift+S");
    assert_eq!(save.aria_resolved(Platform::Windows), "Control+Shift+S");
    assert_eq!(save.aria_resolved(Platform::Apple), "Shift+Meta+S");
    assert_eq!(s("Alt+F1").aria_resolved(Platform::Apple), "Alt+F1");
}

#[test]
fn a_modifier_after_the_key_is_refused_so_one_combination_has_one_spelling() {
    for text in ["S+Ctrl", "A+Shift+B", "Primary+S+Alt", "F1+Control"] {
        assert!(
            matches!(
                Shortcut::parse(text),
                Err(ShortcutError::ModifierAfterKey(_))
            ),
            "{text}"
        );
    }
    assert!(Shortcut::parse("Ctrl+Shift+S").is_ok());
    assert_eq!(Shortcut::parse("Primary++").unwrap().key(), "+");
}

#[test]
fn a_key_whose_upper_case_is_several_characters_stays_as_it_is_and_round_trips() {
    for key in ["ß", "a", "ä", "Z", "+", "ǆ"] {
        let shortcut = Shortcut::new(Modifiers::default(), key).expect(key);
        assert_eq!(
            Shortcut::parse(&shortcut.aria()).expect(key),
            shortcut,
            "{key}"
        );
    }
    assert_eq!(s("ß").aria(), "ß");
    assert_eq!(s("a").aria(), "A");
}

#[test]
fn a_control_or_white_space_character_is_no_key() {
    assert!(matches!(
        Shortcut::new(Modifiers::default(), "\u{7}"),
        Err(ShortcutError::UnknownKey(_))
    ));
    assert!(matches!(
        Shortcut::new(Modifiers::default(), "\u{a0}"),
        Err(ShortcutError::UnknownKey(_))
    ));
}

#[test]
fn primary_with_the_modifier_it_is_on_a_platform_is_refused() {
    assert_eq!(
        Shortcut::parse("Primary+Control+S"),
        Err(ShortcutError::PrimaryAndItsKey("Control".to_owned()))
    );
    assert_eq!(
        Shortcut::parse("Meta+Primary+S"),
        Err(ShortcutError::PrimaryAndItsKey("Meta".to_owned()))
    );
    assert!(Shortcut::parse("Primary+Shift+S").is_ok());
}

#[test]
fn a_list_is_capped() {
    let many = vec!["Control+S"; LIST_MAX + 1].join(" ");
    assert_eq!(Shortcut::parse_list(&many), Err(ShortcutError::TooMany));
    assert_eq!(
        Shortcut::parse_list(&vec!["Control+S"; LIST_MAX].join(" "))
            .unwrap()
            .len(),
        LIST_MAX
    );
}

#[test]
fn new_refuses_primary_with_its_key_like_parse() {
    let both = Modifiers {
        primary: true,
        control: true,
        ..Modifiers::default()
    };
    assert_eq!(
        Shortcut::new(both, "S"),
        Err(ShortcutError::PrimaryAndItsKey("Control".to_owned()))
    );
    let meta = Modifiers {
        primary: true,
        meta: true,
        ..Modifiers::default()
    };
    assert_eq!(
        Shortcut::new(meta, "S"),
        Err(ShortcutError::PrimaryAndItsKey("Meta".to_owned()))
    );
}

#[test]
fn a_platform_is_read_from_its_word_and_written_back() {
    for platform in [Platform::Linux, Platform::Windows, Platform::Apple] {
        assert_eq!(Platform::parse(platform.name()), Some(platform));
    }
    assert_eq!(Platform::parse("linux"), Some(Platform::Linux));
    assert_eq!(Platform::parse("windows"), Some(Platform::Windows));
    assert_eq!(Platform::parse("apple"), Some(Platform::Apple));
    for word in [
        "", "Linux", "MAC", "mac", "macos", "win", " linux", "linux ",
    ] {
        assert_eq!(Platform::parse(word), None, "{word:?}");
    }
}
