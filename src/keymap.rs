use rdev::Key as RdevKey;

/// Проверяет, относится ли клавиша к вводимым символам.
pub fn is_typing_key(key: &RdevKey) -> bool {
    matches!(
        key,
        RdevKey::KeyA
            | RdevKey::KeyB
            | RdevKey::KeyC
            | RdevKey::KeyD
            | RdevKey::KeyE
            | RdevKey::KeyF
            | RdevKey::KeyG
            | RdevKey::KeyH
            | RdevKey::KeyI
            | RdevKey::KeyJ
            | RdevKey::KeyK
            | RdevKey::KeyL
            | RdevKey::KeyM
            | RdevKey::KeyN
            | RdevKey::KeyO
            | RdevKey::KeyP
            | RdevKey::KeyQ
            | RdevKey::KeyR
            | RdevKey::KeyS
            | RdevKey::KeyT
            | RdevKey::KeyU
            | RdevKey::KeyV
            | RdevKey::KeyW
            | RdevKey::KeyX
            | RdevKey::KeyY
            | RdevKey::KeyZ
            | RdevKey::Num0
            | RdevKey::Num1
            | RdevKey::Num2
            | RdevKey::Num3
            | RdevKey::Num4
            | RdevKey::Num5
            | RdevKey::Num6
            | RdevKey::Num7
            | RdevKey::Num8
            | RdevKey::Num9
            | RdevKey::Minus
            | RdevKey::Equal
            | RdevKey::LeftBracket
            | RdevKey::RightBracket
            | RdevKey::SemiColon
            | RdevKey::Quote
            | RdevKey::Comma
            | RdevKey::Dot
            | RdevKey::Slash
            | RdevKey::BackSlash
    )
}

/// Проверяет, является ли клавиша "границей" слова/ввода.
pub fn is_boundary(key: &RdevKey) -> bool {
    matches!(
        key,
        RdevKey::Return
            | RdevKey::Tab
            | RdevKey::Escape
            | RdevKey::UpArrow
            | RdevKey::DownArrow
            | RdevKey::LeftArrow
            | RdevKey::RightArrow
            | RdevKey::Home
            | RdevKey::End
            | RdevKey::PageUp
            | RdevKey::PageDown
            | RdevKey::Delete
    )
}

/// Преобразует строковое представление клавиши в `RdevKey`.
pub fn str_to_key(key_str: &str) -> Option<RdevKey> {
    match key_str.to_lowercase().as_str() {
        "a" => Some(RdevKey::KeyA),
        "b" => Some(RdevKey::KeyB),
        "c" => Some(RdevKey::KeyC),
        "d" => Some(RdevKey::KeyD),
        "e" => Some(RdevKey::KeyE),
        "f" => Some(RdevKey::KeyF),
        "g" => Some(RdevKey::KeyG),
        "h" => Some(RdevKey::KeyH),
        "i" => Some(RdevKey::KeyI),
        "j" => Some(RdevKey::KeyJ),
        "k" => Some(RdevKey::KeyK),
        "l" => Some(RdevKey::KeyL),
        "m" => Some(RdevKey::KeyM),
        "n" => Some(RdevKey::KeyN),
        "o" => Some(RdevKey::KeyO),
        "p" => Some(RdevKey::KeyP),
        "q" => Some(RdevKey::KeyQ),
        "r" => Some(RdevKey::KeyR),
        "s" => Some(RdevKey::KeyS),
        "t" => Some(RdevKey::KeyT),
        "u" => Some(RdevKey::KeyU),
        "v" => Some(RdevKey::KeyV),
        "w" => Some(RdevKey::KeyW),
        "x" => Some(RdevKey::KeyX),
        "y" => Some(RdevKey::KeyY),
        "z" => Some(RdevKey::KeyZ),
        "0" => Some(RdevKey::Num0),
        "1" => Some(RdevKey::Num1),
        "2" => Some(RdevKey::Num2),
        "3" => Some(RdevKey::Num3),
        "4" => Some(RdevKey::Num4),
        "5" => Some(RdevKey::Num5),
        "6" => Some(RdevKey::Num6),
        "7" => Some(RdevKey::Num7),
        "8" => Some(RdevKey::Num8),
        "9" => Some(RdevKey::Num9),
        "f1" => Some(RdevKey::F1),
        "f2" => Some(RdevKey::F2),
        "f3" => Some(RdevKey::F3),
        "f4" => Some(RdevKey::F4),
        "f5" => Some(RdevKey::F5),
        "f6" => Some(RdevKey::F6),
        "f7" => Some(RdevKey::F7),
        "f8" => Some(RdevKey::F8),
        "f9" => Some(RdevKey::F9),
        "f10" => Some(RdevKey::F10),
        "f11" => Some(RdevKey::F11),
        "f12" => Some(RdevKey::F12),
        "space" => Some(RdevKey::Space),
        "enter" => Some(RdevKey::Return),
        "tab" => Some(RdevKey::Tab),
        "backspace" => Some(RdevKey::Backspace),
        "escape" => Some(RdevKey::Escape),
        "insert" => Some(RdevKey::Insert),
        "delete" => Some(RdevKey::Delete),
        "home" => Some(RdevKey::Home),
        "end" => Some(RdevKey::End),
        "pageup" => Some(RdevKey::PageUp),
        "pagedown" => Some(RdevKey::PageDown),
        "up" => Some(RdevKey::UpArrow),
        "down" => Some(RdevKey::DownArrow),
        "left" => Some(RdevKey::LeftArrow),
        "right" => Some(RdevKey::RightArrow),
        _ => None,
    }
}

/// Маппинг физической клавиши + модификаторов и текущей раскладки в символ.
pub fn char_from_key(key: &RdevKey, shift: bool, layout_is_ru: bool) -> Option<char> {
    if layout_is_ru {
        match key {
            RdevKey::KeyA => Some(if shift { 'Ф' } else { 'ф' }),
            RdevKey::KeyB => Some(if shift { 'И' } else { 'и' }),
            RdevKey::KeyC => Some(if shift { 'С' } else { 'с' }),
            RdevKey::KeyD => Some(if shift { 'В' } else { 'в' }),
            RdevKey::KeyE => Some(if shift { 'У' } else { 'у' }),
            RdevKey::KeyF => Some(if shift { 'А' } else { 'а' }),
            RdevKey::KeyG => Some(if shift { 'П' } else { 'п' }),
            RdevKey::KeyH => Some(if shift { 'Р' } else { 'р' }),
            RdevKey::KeyI => Some(if shift { 'Ш' } else { 'ш' }),
            RdevKey::KeyJ => Some(if shift { 'О' } else { 'о' }),
            RdevKey::KeyK => Some(if shift { 'Л' } else { 'л' }),
            RdevKey::KeyL => Some(if shift { 'Д' } else { 'д' }),
            RdevKey::KeyM => Some(if shift { 'Ь' } else { 'ь' }),
            RdevKey::KeyN => Some(if shift { 'Т' } else { 'т' }),
            RdevKey::KeyO => Some(if shift { 'Щ' } else { 'щ' }),
            RdevKey::KeyP => Some(if shift { 'З' } else { 'з' }),
            RdevKey::KeyQ => Some(if shift { 'Й' } else { 'й' }),
            RdevKey::KeyR => Some(if shift { 'К' } else { 'к' }),
            RdevKey::KeyS => Some(if shift { 'Ы' } else { 'ы' }),
            RdevKey::KeyT => Some(if shift { 'Е' } else { 'е' }),
            RdevKey::KeyU => Some(if shift { 'Г' } else { 'г' }),
            RdevKey::KeyV => Some(if shift { 'М' } else { 'м' }),
            RdevKey::KeyW => Some(if shift { 'Ц' } else { 'ц' }),
            RdevKey::KeyX => Some(if shift { 'Ч' } else { 'ч' }),
            RdevKey::KeyY => Some(if shift { 'Н' } else { 'н' }),
            RdevKey::KeyZ => Some(if shift { 'Я' } else { 'я' }),
            RdevKey::Num0 => Some(if shift { ')' } else { '0' }),
            RdevKey::Num1 => Some(if shift { '!' } else { '1' }),
            RdevKey::Num2 => Some(if shift { '"' } else { '2' }),
            RdevKey::Num3 => Some(if shift { '№' } else { '3' }),
            RdevKey::Num4 => Some(if shift { ';' } else { '4' }),
            RdevKey::Num5 => Some(if shift { '%' } else { '5' }),
            RdevKey::Num6 => Some(if shift { ':' } else { '6' }),
            RdevKey::Num7 => Some(if shift { '?' } else { '7' }),
            RdevKey::Num8 => Some(if shift { '*' } else { '8' }),
            RdevKey::Num9 => Some(if shift { '(' } else { '9' }),
            RdevKey::Minus => Some(if shift { '_' } else { '-' }),
            RdevKey::Equal => Some(if shift { '+' } else { '=' }),
            RdevKey::LeftBracket => Some(if shift { 'Х' } else { 'х' }),
            RdevKey::RightBracket => Some(if shift { 'Ъ' } else { 'ъ' }),
            RdevKey::SemiColon => Some(if shift { 'Ж' } else { 'ж' }),
            RdevKey::Quote => Some(if shift { 'Э' } else { 'э' }),
            RdevKey::Comma => Some(if shift { 'Б' } else { 'б' }),
            RdevKey::Dot => Some(if shift { 'Ю' } else { 'ю' }),
            RdevKey::Slash => Some(if shift { ',' } else { '.' }),
            RdevKey::BackSlash => Some(if shift { '/' } else { '\\' }),
            RdevKey::Space => Some(' '),
            _ => None,
        }
    } else {
        match key {
            RdevKey::KeyA => Some(if shift { 'A' } else { 'a' }),
            RdevKey::KeyB => Some(if shift { 'B' } else { 'b' }),
            RdevKey::KeyC => Some(if shift { 'C' } else { 'c' }),
            RdevKey::KeyD => Some(if shift { 'D' } else { 'd' }),
            RdevKey::KeyE => Some(if shift { 'E' } else { 'e' }),
            RdevKey::KeyF => Some(if shift { 'F' } else { 'f' }),
            RdevKey::KeyG => Some(if shift { 'G' } else { 'g' }),
            RdevKey::KeyH => Some(if shift { 'H' } else { 'h' }),
            RdevKey::KeyI => Some(if shift { 'I' } else { 'i' }),
            RdevKey::KeyJ => Some(if shift { 'J' } else { 'j' }),
            RdevKey::KeyK => Some(if shift { 'K' } else { 'k' }),
            RdevKey::KeyL => Some(if shift { 'L' } else { 'l' }),
            RdevKey::KeyM => Some(if shift { 'M' } else { 'm' }),
            RdevKey::KeyN => Some(if shift { 'N' } else { 'n' }),
            RdevKey::KeyO => Some(if shift { 'O' } else { 'o' }),
            RdevKey::KeyP => Some(if shift { 'P' } else { 'p' }),
            RdevKey::KeyQ => Some(if shift { 'Q' } else { 'q' }),
            RdevKey::KeyR => Some(if shift { 'R' } else { 'r' }),
            RdevKey::KeyS => Some(if shift { 'S' } else { 's' }),
            RdevKey::KeyT => Some(if shift { 'T' } else { 't' }),
            RdevKey::KeyU => Some(if shift { 'U' } else { 'u' }),
            RdevKey::KeyV => Some(if shift { 'V' } else { 'v' }),
            RdevKey::KeyW => Some(if shift { 'W' } else { 'w' }),
            RdevKey::KeyX => Some(if shift { 'X' } else { 'x' }),
            RdevKey::KeyY => Some(if shift { 'Y' } else { 'y' }),
            RdevKey::KeyZ => Some(if shift { 'Z' } else { 'z' }),
            RdevKey::Num0 => Some(if shift { ')' } else { '0' }),
            RdevKey::Num1 => Some(if shift { '!' } else { '1' }),
            RdevKey::Num2 => Some(if shift { '@' } else { '2' }),
            RdevKey::Num3 => Some(if shift { '#' } else { '3' }),
            RdevKey::Num4 => Some(if shift { '$' } else { '4' }),
            RdevKey::Num5 => Some(if shift { '%' } else { '5' }),
            RdevKey::Num6 => Some(if shift { '^' } else { '6' }),
            RdevKey::Num7 => Some(if shift { '&' } else { '7' }),
            RdevKey::Num8 => Some(if shift { '*' } else { '8' }),
            RdevKey::Num9 => Some(if shift { '(' } else { '9' }),
            RdevKey::Minus => Some(if shift { '_' } else { '-' }),
            RdevKey::Equal => Some(if shift { '+' } else { '=' }),
            RdevKey::LeftBracket => Some(if shift { '{' } else { '[' }),
            RdevKey::RightBracket => Some(if shift { '}' } else { ']' }),
            RdevKey::SemiColon => Some(if shift { ':' } else { ';' }),
            RdevKey::Quote => Some(if shift { '"' } else { '\'' }),
            RdevKey::Comma => Some(if shift { '<' } else { ',' }),
            RdevKey::Dot => Some(if shift { '>' } else { '.' }),
            RdevKey::Slash => Some(if shift { '?' } else { '/' }),
            RdevKey::BackSlash => Some(if shift { '|' } else { '\\' }),
            RdevKey::Space => Some(' '),
            _ => None,
        }
    }
}

/// Маппинг символа в evdev keycode + признак шифта.
pub fn char_to_keycode(ch: char, layout_is_ru: bool) -> Option<(u16, bool)> {
    use evdev::Key;

    if layout_is_ru {
        match ch {
            'ф' | 'Ф' => Some((Key::KEY_A.code(), ch == 'Ф')),
            'и' | 'И' => Some((Key::KEY_B.code(), ch == 'И')),
            'с' | 'С' => Some((Key::KEY_C.code(), ch == 'С')),
            'в' | 'В' => Some((Key::KEY_D.code(), ch == 'В')),
            'у' | 'У' => Some((Key::KEY_E.code(), ch == 'У')),
            'а' | 'А' => Some((Key::KEY_F.code(), ch == 'А')),
            'п' | 'П' => Some((Key::KEY_G.code(), ch == 'П')),
            'р' | 'Р' => Some((Key::KEY_H.code(), ch == 'Р')),
            'ш' | 'Ш' => Some((Key::KEY_I.code(), ch == 'Ш')),
            'о' | 'О' => Some((Key::KEY_J.code(), ch == 'О')),
            'л' | 'Л' => Some((Key::KEY_K.code(), ch == 'Л')),
            'д' | 'Д' => Some((Key::KEY_L.code(), ch == 'Д')),
            'ь' | 'Ь' => Some((Key::KEY_M.code(), ch == 'Ь')),
            'т' | 'Т' => Some((Key::KEY_N.code(), ch == 'Т')),
            'щ' | 'Щ' => Some((Key::KEY_O.code(), ch == 'Щ')),
            'з' | 'З' => Some((Key::KEY_P.code(), ch == 'З')),
            'й' | 'Й' => Some((Key::KEY_Q.code(), ch == 'Й')),
            'к' | 'К' => Some((Key::KEY_R.code(), ch == 'К')),
            'ы' | 'Ы' => Some((Key::KEY_S.code(), ch == 'Ы')),
            'е' | 'Е' => Some((Key::KEY_T.code(), ch == 'Е')),
            'г' | 'Г' => Some((Key::KEY_U.code(), ch == 'Г')),
            'м' | 'М' => Some((Key::KEY_V.code(), ch == 'М')),
            'ц' | 'Ц' => Some((Key::KEY_W.code(), ch == 'Ц')),
            'ч' | 'Ч' => Some((Key::KEY_X.code(), ch == 'Ч')),
            'н' | 'Н' => Some((Key::KEY_Y.code(), ch == 'Н')),
            'я' | 'Я' => Some((Key::KEY_Z.code(), ch == 'Я')),
            ' ' => Some((Key::KEY_SPACE.code(), false)),
            '0' | ')' => Some((Key::KEY_0.code(), ch == ')')),
            '1' | '!' => Some((Key::KEY_1.code(), ch == '!')),
            '2' | '"' => Some((Key::KEY_2.code(), ch == '"')),
            '3' | '№' => Some((Key::KEY_3.code(), ch == '№')),
            '4' | ';' => Some((Key::KEY_4.code(), ch == ';')),
            '5' | '%' => Some((Key::KEY_5.code(), ch == '%')),
            '6' | ':' => Some((Key::KEY_6.code(), ch == ':')),
            '7' | '?' => Some((Key::KEY_7.code(), ch == '?')),
            '8' | '*' => Some((Key::KEY_8.code(), ch == '*')),
            '9' | '(' => Some((Key::KEY_9.code(), ch == '(')),
            '-' | '_' => Some((Key::KEY_MINUS.code(), ch == '_')),
            '=' | '+' => Some((Key::KEY_EQUAL.code(), ch == '+')),
            'х' | 'Х' => Some((Key::KEY_LEFTBRACE.code(), ch == 'Х')),
            'ъ' | 'Ъ' => Some((Key::KEY_RIGHTBRACE.code(), ch == 'Ъ')),
            'ж' | 'Ж' => Some((Key::KEY_SEMICOLON.code(), ch == 'Ж')),
            'э' | 'Э' => Some((Key::KEY_APOSTROPHE.code(), ch == 'Э')),
            'б' | 'Б' => Some((Key::KEY_COMMA.code(), ch == 'Б')),
            'ю' | 'Ю' => Some((Key::KEY_DOT.code(), ch == 'Ю')),
            '.' | ',' => Some((Key::KEY_SLASH.code(), ch == ',')),
            '/' | '\\' => Some((Key::KEY_BACKSLASH.code(), ch == '\\')),
            'ё' | 'Ё' => Some((Key::KEY_GRAVE.code(), ch == 'Ё')),
            _ => None,
        }
    } else {
        match ch {
            'a' | 'A' => Some((Key::KEY_A.code(), ch == 'A')),
            'b' | 'B' => Some((Key::KEY_B.code(), ch == 'B')),
            'c' | 'C' => Some((Key::KEY_C.code(), ch == 'C')),
            'd' | 'D' => Some((Key::KEY_D.code(), ch == 'D')),
            'e' | 'E' => Some((Key::KEY_E.code(), ch == 'E')),
            'f' | 'F' => Some((Key::KEY_F.code(), ch == 'F')),
            'g' | 'G' => Some((Key::KEY_G.code(), ch == 'G')),
            'h' | 'H' => Some((Key::KEY_H.code(), ch == 'H')),
            'i' | 'I' => Some((Key::KEY_I.code(), ch == 'I')),
            'j' | 'J' => Some((Key::KEY_J.code(), ch == 'J')),
            'k' | 'K' => Some((Key::KEY_K.code(), ch == 'K')),
            'l' | 'L' => Some((Key::KEY_L.code(), ch == 'L')),
            'm' | 'M' => Some((Key::KEY_M.code(), ch == 'M')),
            'n' | 'N' => Some((Key::KEY_N.code(), ch == 'N')),
            'o' | 'O' => Some((Key::KEY_O.code(), ch == 'O')),
            'p' | 'P' => Some((Key::KEY_P.code(), ch == 'P')),
            'q' | 'Q' => Some((Key::KEY_Q.code(), ch == 'Q')),
            'r' | 'R' => Some((Key::KEY_R.code(), ch == 'R')),
            's' | 'S' => Some((Key::KEY_S.code(), ch == 'S')),
            't' | 'T' => Some((Key::KEY_T.code(), ch == 'T')),
            'u' | 'U' => Some((Key::KEY_U.code(), ch == 'U')),
            'v' | 'V' => Some((Key::KEY_V.code(), ch == 'V')),
            'w' | 'W' => Some((Key::KEY_W.code(), ch == 'W')),
            'x' | 'X' => Some((Key::KEY_X.code(), ch == 'X')),
            'y' | 'Y' => Some((Key::KEY_Y.code(), ch == 'Y')),
            'z' | 'Z' => Some((Key::KEY_Z.code(), ch == 'Z')),
            ' ' => Some((Key::KEY_SPACE.code(), false)),
            '0' | ')' => Some((Key::KEY_0.code(), ch == ')')),
            '1' | '!' => Some((Key::KEY_1.code(), ch == '!')),
            '2' | '@' => Some((Key::KEY_2.code(), ch == '@')),
            '3' | '#' => Some((Key::KEY_3.code(), ch == '#')),
            '4' | '$' => Some((Key::KEY_4.code(), ch == '$')),
            '5' | '%' => Some((Key::KEY_5.code(), ch == '%')),
            '6' | '^' => Some((Key::KEY_6.code(), ch == '^')),
            '7' | '&' => Some((Key::KEY_7.code(), ch == '&')),
            '8' | '*' => Some((Key::KEY_8.code(), ch == '*')),
            '9' | '(' => Some((Key::KEY_9.code(), ch == '(')),
            '-' | '_' => Some((Key::KEY_MINUS.code(), ch == '_')),
            '=' | '+' => Some((Key::KEY_EQUAL.code(), ch == '+')),
            '[' | '{' => Some((Key::KEY_LEFTBRACE.code(), ch == '{')),
            ']' | '}' => Some((Key::KEY_RIGHTBRACE.code(), ch == '}')),
            ';' | ':' => Some((Key::KEY_SEMICOLON.code(), ch == ':')),
            '\'' | '"' => Some((Key::KEY_APOSTROPHE.code(), ch == '"')),
            ',' | '<' => Some((Key::KEY_COMMA.code(), ch == '<')),
            '.' | '>' => Some((Key::KEY_DOT.code(), ch == '>')),
            '/' | '?' => Some((Key::KEY_SLASH.code(), ch == '?')),
            '\\' | '|' => Some((Key::KEY_BACKSLASH.code(), ch == '|')),
            '`' | '~' => Some((Key::KEY_GRAVE.code(), ch == '~')),
            _ => None,
        }
    }
}