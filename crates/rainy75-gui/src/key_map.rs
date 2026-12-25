//! Shared mapping between iced keyboard events (`Physical::Code` / `Key` + `Location`)
//! and WOB Rainy75 V2 physical key indices (`0..=80`) + firmware basic keycodes.

use iced::keyboard::{key, Key, Location};

/// Resolve a W3C physical scancode (`iced::keyboard::key::Code`) to
/// `(Rainy75 physical key index 0..=80, Rainy75 basic keycode)`.
pub fn physical_code_to_rainy(code: key::Code) -> (Option<usize>, Option<i16>) {
    use key::Code;
    match code {
        // Row 0
        Code::Escape => (Some(0), Some(41)),
        Code::F1 => (Some(1), Some(58)),
        Code::F2 => (Some(2), Some(59)),
        Code::F3 => (Some(3), Some(60)),
        Code::F4 => (Some(4), Some(61)),
        Code::F5 => (Some(5), Some(62)),
        Code::F6 => (Some(6), Some(63)),
        Code::F7 => (Some(7), Some(64)),
        Code::F8 => (Some(8), Some(65)),
        Code::F9 => (Some(9), Some(66)),
        Code::F10 => (Some(10), Some(67)),
        Code::F11 => (Some(11), Some(68)),
        Code::F12 => (Some(12), Some(69)),
        Code::Home => (Some(13), Some(74)),
        Code::End => (Some(14), Some(77)),

        // Row 1
        Code::Backquote => (Some(15), Some(53)),
        Code::Digit1 => (Some(16), Some(30)),
        Code::Digit2 => (Some(17), Some(31)),
        Code::Digit3 => (Some(18), Some(32)),
        Code::Digit4 => (Some(19), Some(33)),
        Code::Digit5 => (Some(20), Some(34)),
        Code::Digit6 => (Some(21), Some(35)),
        Code::Digit7 => (Some(22), Some(36)),
        Code::Digit8 => (Some(23), Some(37)),
        Code::Digit9 => (Some(24), Some(38)),
        Code::Digit0 => (Some(25), Some(39)),
        Code::Minus => (Some(26), Some(45)),
        Code::Equal => (Some(27), Some(46)),
        Code::Backspace => (Some(28), Some(42)),
        Code::Delete => (Some(29), Some(76)),

        // Row 2
        Code::Tab => (Some(30), Some(43)),
        Code::KeyQ => (Some(31), Some(20)),
        Code::KeyW => (Some(32), Some(26)),
        Code::KeyE => (Some(33), Some(8)),
        Code::KeyR => (Some(34), Some(21)),
        Code::KeyT => (Some(35), Some(23)),
        Code::KeyY => (Some(36), Some(28)),
        Code::KeyU => (Some(37), Some(24)),
        Code::KeyI => (Some(38), Some(12)),
        Code::KeyO => (Some(39), Some(18)),
        Code::KeyP => (Some(40), Some(19)),
        Code::BracketLeft => (Some(41), Some(47)),
        Code::BracketRight => (Some(42), Some(48)),
        Code::Backslash => (Some(43), Some(49)),
        Code::PageUp => (Some(44), Some(75)),

        // Row 3
        Code::CapsLock => (Some(45), Some(57)),
        Code::KeyA => (Some(46), Some(4)),
        Code::KeyS => (Some(47), Some(22)),
        Code::KeyD => (Some(48), Some(7)),
        Code::KeyF => (Some(49), Some(9)),
        Code::KeyG => (Some(50), Some(10)),
        Code::KeyH => (Some(51), Some(11)),
        Code::KeyJ => (Some(52), Some(13)),
        Code::KeyK => (Some(53), Some(14)),
        Code::KeyL => (Some(54), Some(15)),
        Code::Semicolon => (Some(55), Some(51)),
        Code::Quote => (Some(56), Some(52)),
        Code::Enter => (Some(57), Some(40)),
        Code::PageDown => (Some(58), Some(78)),

        // Row 4
        Code::ShiftLeft => (Some(59), Some(-7)),
        Code::KeyZ => (Some(60), Some(29)),
        Code::KeyX => (Some(61), Some(27)),
        Code::KeyC => (Some(62), Some(6)),
        Code::KeyV => (Some(63), Some(25)),
        Code::KeyB => (Some(64), Some(5)),
        Code::KeyN => (Some(65), Some(17)),
        Code::KeyM => (Some(66), Some(16)),
        Code::Comma => (Some(67), Some(54)),
        Code::Period => (Some(68), Some(55)),
        Code::Slash => (Some(69), Some(56)),
        Code::ShiftRight => (Some(70), Some(-3)),
        Code::ArrowUp => (Some(71), Some(82)),

        // Row 5
        Code::ControlLeft => (Some(72), Some(-8)),
        Code::SuperLeft | Code::Meta => (Some(73), Some(-5)),
        Code::AltLeft => (Some(74), Some(-6)),
        Code::Space => (Some(75), Some(44)),
        Code::Fn => (Some(76), None),
        Code::ControlRight => (Some(77), Some(-4)),
        Code::ArrowLeft => (Some(78), Some(80)),
        Code::ArrowDown => (Some(79), Some(81)),
        Code::ArrowRight => (Some(80), Some(79)),

        // Extra non-75% basic keys valid in macro recordings (no physical slot on 75%)
        Code::AltRight => (None, Some(-2)),
        Code::SuperRight => (None, Some(-1)),
        Code::Insert => (None, Some(73)),
        Code::PrintScreen => (None, Some(70)),
        Code::ScrollLock => (None, Some(71)),
        Code::Pause => (None, Some(72)),
        Code::Numpad0 => (None, Some(98)),
        Code::Numpad1 => (None, Some(89)),
        Code::Numpad2 => (None, Some(90)),
        Code::Numpad3 => (None, Some(91)),
        Code::Numpad4 => (None, Some(92)),
        Code::Numpad5 => (None, Some(93)),
        Code::Numpad6 => (None, Some(94)),
        Code::Numpad7 => (None, Some(95)),
        Code::Numpad8 => (None, Some(96)),
        Code::Numpad9 => (None, Some(97)),
        Code::NumpadDecimal => (None, Some(99)),
        Code::NumpadDivide => (None, Some(84)),
        Code::NumpadMultiply => (None, Some(85)),
        Code::NumpadSubtract => (None, Some(86)),
        Code::NumpadAdd => (None, Some(87)),
        Code::NumpadEnter => (None, Some(88)),
        _ => (None, None),
    }
}

/// Resolve a logical `Key` + `Location` (used by `KeyReleased` and as fallback for `KeyPressed`).
pub fn logical_key_to_rainy(key: &Key, location: Location) -> (Option<usize>, Option<i16>) {
    use key::Named;
    match key.as_ref() {
        Key::Named(named) => match named {
            Named::Escape => (Some(0), Some(41)),
            Named::F1 => (Some(1), Some(58)),
            Named::F2 => (Some(2), Some(59)),
            Named::F3 => (Some(3), Some(60)),
            Named::F4 => (Some(4), Some(61)),
            Named::F5 => (Some(5), Some(62)),
            Named::F6 => (Some(6), Some(63)),
            Named::F7 => (Some(7), Some(64)),
            Named::F8 => (Some(8), Some(65)),
            Named::F9 => (Some(9), Some(66)),
            Named::F10 => (Some(10), Some(67)),
            Named::F11 => (Some(11), Some(68)),
            Named::F12 => (Some(12), Some(69)),
            Named::Home => (Some(13), Some(74)),
            Named::End => (Some(14), Some(77)),
            Named::Backspace => (Some(28), Some(42)),
            Named::Delete => (Some(29), Some(76)),
            Named::Tab => (Some(30), Some(43)),
            Named::PageUp => (Some(44), Some(75)),
            Named::CapsLock => (Some(45), Some(57)),
            Named::Enter => {
                if location == Location::Numpad {
                    (None, Some(88))
                } else {
                    (Some(57), Some(40))
                }
            }
            Named::PageDown => (Some(58), Some(78)),
            Named::Shift => {
                if location == Location::Right {
                    (Some(70), Some(-3))
                } else {
                    (Some(59), Some(-7))
                }
            }
            Named::ArrowUp => (Some(71), Some(82)),
            Named::Control => {
                if location == Location::Right {
                    (Some(77), Some(-4))
                } else {
                    (Some(72), Some(-8))
                }
            }
            Named::Super | Named::Meta => {
                if location == Location::Right {
                    (None, Some(-1))
                } else {
                    (Some(73), Some(-5))
                }
            }
            Named::Alt => {
                if location == Location::Right {
                    (None, Some(-2))
                } else {
                    (Some(74), Some(-6))
                }
            }
            Named::Space => (Some(75), Some(44)),
            Named::Fn => (Some(76), None),
            Named::ArrowLeft => (Some(78), Some(80)),
            Named::ArrowDown => (Some(79), Some(81)),
            Named::ArrowRight => (Some(80), Some(79)),
            Named::Insert => (None, Some(73)),
            Named::PrintScreen => (None, Some(70)),
            Named::ScrollLock => (None, Some(71)),
            Named::Pause => (None, Some(72)),
            _ => (None, None),
        },
        Key::Character(ch) => {
            if location == Location::Numpad {
                return match ch {
                    "0" => (None, Some(98)),
                    "1" => (None, Some(89)),
                    "2" => (None, Some(90)),
                    "3" => (None, Some(91)),
                    "4" => (None, Some(92)),
                    "5" => (None, Some(93)),
                    "6" => (None, Some(94)),
                    "7" => (None, Some(95)),
                    "8" => (None, Some(96)),
                    "9" => (None, Some(97)),
                    "." => (None, Some(99)),
                    "/" => (None, Some(84)),
                    "*" => (None, Some(85)),
                    "-" => (None, Some(86)),
                    "+" => (None, Some(87)),
                    _ => (None, None),
                };
            }
            match ch.to_ascii_lowercase().as_str() {
                "`" | "~" => (Some(15), Some(53)),
                "1" | "!" => (Some(16), Some(30)),
                "2" | "@" => (Some(17), Some(31)),
                "3" | "#" => (Some(18), Some(32)),
                "4" | "$" => (Some(19), Some(33)),
                "5" | "%" => (Some(20), Some(34)),
                "6" | "^" => (Some(21), Some(35)),
                "7" | "&" => (Some(22), Some(36)),
                "8" | "*" => (Some(23), Some(37)),
                "9" | "(" => (Some(24), Some(38)),
                "0" | ")" => (Some(25), Some(39)),
                "-" | "_" => (Some(26), Some(45)),
                "=" | "+" => (Some(27), Some(46)),
                "q" => (Some(31), Some(20)),
                "w" => (Some(32), Some(26)),
                "e" => (Some(33), Some(8)),
                "r" => (Some(34), Some(21)),
                "t" => (Some(35), Some(23)),
                "y" => (Some(36), Some(28)),
                "u" => (Some(37), Some(24)),
                "i" => (Some(38), Some(12)),
                "o" => (Some(39), Some(18)),
                "p" => (Some(40), Some(19)),
                "[" | "{" => (Some(41), Some(47)),
                "]" | "}" => (Some(42), Some(48)),
                "\\" | "|" => (Some(43), Some(49)),
                "a" => (Some(46), Some(4)),
                "s" => (Some(47), Some(22)),
                "d" => (Some(48), Some(7)),
                "f" => (Some(49), Some(9)),
                "g" => (Some(50), Some(10)),
                "h" => (Some(51), Some(11)),
                "j" => (Some(52), Some(13)),
                "k" => (Some(53), Some(14)),
                "l" => (Some(54), Some(15)),
                ";" | ":" => (Some(55), Some(51)),
                "'" | "\"" => (Some(56), Some(52)),
                "z" => (Some(60), Some(29)),
                "x" => (Some(61), Some(27)),
                "c" => (Some(62), Some(6)),
                "v" => (Some(63), Some(25)),
                "b" => (Some(64), Some(5)),
                "n" => (Some(65), Some(17)),
                "m" => (Some(66), Some(16)),
                "," | "<" => (Some(67), Some(54)),
                "." | ">" => (Some(68), Some(55)),
                "/" | "?" => (Some(69), Some(56)),
                " " => (Some(75), Some(44)),
                _ => (None, None),
            }
        }
        Key::Unidentified => (None, None),
    }
}

/// Resolve a `KeyPressed` event preferring `Physical::Code`, falling back to logical key.
pub fn resolve_key_pressed(
    physical: key::Physical,
    key: &Key,
    location: Location,
) -> (Option<usize>, Option<i16>) {
    if let key::Physical::Code(code) = physical {
        let mapped = physical_code_to_rainy(code);
        if mapped.0.is_some() || mapped.1.is_some() {
            return mapped;
        }
    }
    logical_key_to_rainy(key, location)
}
