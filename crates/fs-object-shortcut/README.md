# fs-object-shortcut

The one notation of a keyboard shortcut: the text of W3C `aria-keyshortcuts` plus `Primary` (Ctrl on Linux and Windows, Cmd on macOS, so one stored shortcut fits every platform). `Shortcut::parse("Primary+Shift+Z")` reads one shortcut, `parse_list` several separated by spaces, `aria()` writes the stored form back in a fixed modifier order (`parse` of it is the same shortcut), `aria_resolved(platform)` writes the form for assistive technology, and `same_as(other, platform)` compares two shortcuts after `Primary` is resolved. The format knows no program, no command and no key map: a host checks duplicates and reserved combinations itself.

Moved here from the old components line, so the compositor, the engine and the descriptions read the grammar from ONE place.

Developed with AI participation (Claude Code, Anthropic).
