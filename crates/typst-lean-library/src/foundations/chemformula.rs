//! Regex-free chemformula parser and string helpers.
//!
//! These functions are exposed to Typst only when the `chemformula` feature is
//! enabled. They replace the regular-expression based parser from the upstream
//! package with a small hand-written scanner. The package's rendering logic
//! stays in Typst.

use crate::foundations::{Array, Dict, IntoValue, Str, Value, func};

#[derive(Clone, Debug)]
struct Token {
    kind: &'static str,
    text: String,
}

impl Token {
    fn new(kind: &'static str, text: String) -> Self {
        Self { kind, text }
    }
}

fn is_space(c: char) -> bool {
    c.is_whitespace()
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_lower(c: char) -> bool {
    c.is_ascii_lowercase()
}

fn is_upper(c: char) -> bool {
    c.is_ascii_uppercase()
}

fn is_alpha(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn slice(chars: &[char], start: usize, end: usize) -> String {
    let end = end.min(chars.len());
    let start = start.min(end);
    chars[start..end].iter().collect()
}

fn starts_with(chars: &[char], at: usize, needle: &str) -> bool {
    let mut index = at;
    for expected in needle.chars() {
        if chars.get(index) != Some(&expected) {
            return false;
        }
        index += 1;
    }
    true
}

/// Returns the index after the matching closing bracket, or `None`.
fn bracket_end(chars: &[char], start: usize) -> Option<usize> {
    let open = *chars.get(start)?;
    let close = match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => return None,
    };

    let mut depth = 1usize;
    let mut index = start + 1;
    while index < chars.len() {
        let c = chars[index];
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(index + 1);
            }
        }
        index += 1;
    }
    None
}

fn script_end(chars: &[char], start: usize, extra: &[char]) -> usize {
    if start >= chars.len() {
        return start;
    }

    if matches!(chars[start], '(' | '[' | '{') {
        if let Some(end) = bracket_end(chars, start) {
            return end;
        }
    }

    let mut index = start;
    while index < chars.len() {
        let c = chars[index];
        if is_space(c) || c == ';' || c == '@' || extra.contains(&c) {
            break;
        }
        index += 1;
    }
    index
}

fn arrow_len_at(chars: &[char], at: usize) -> usize {
    for arrow in ["<=>", "<->"] {
        if starts_with(chars, at, arrow) {
            return arrow.len();
        }
    }
    for arrow in ["<-", "->", "<=", "=>"] {
        if starts_with(chars, at, arrow) {
            return arrow.len();
        }
    }
    0
}

fn parse_chem(chem: &str) -> Vec<Token> {
    let chars: Vec<char> = chem.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        let c = chars[index];

        if c == '@' {
            tokens.push(Token::new("None", "@".into()));
            break;
        } else if c == '^' {
            if chars.get(index + 1) == Some(&'^') {
                let end = script_end(&chars, index + 2, &['_']);
                tokens.push(Token::new("Above", slice(&chars, index, end)));
                index = end;
            } else {
                let end = script_end(&chars, index + 1, &['_']);
                tokens.push(Token::new("Superscript", slice(&chars, index, end)));
                index = end;
            }
        } else if c == '_' {
            if chars.get(index + 1) == Some(&'_') {
                let end = script_end(&chars, index + 2, &['^']);
                tokens.push(Token::new("Below", slice(&chars, index, end)));
                index = end;
            } else {
                let end = script_end(&chars, index + 1, &['^']);
                tokens.push(Token::new("Subscript", slice(&chars, index, end)));
                index = end;
            }
        } else if c == '-' && chars.get(index + 1) == Some(&'-') {
            tokens.push(Token::new("SingleBond", "--".into()));
            index += 2;
        } else if c == '=' && chars.get(index + 1) == Some(&'=') {
            tokens.push(Token::new("DoubleBond", "==".into()));
            index += 2;
        } else if c == '~' && chars.get(index + 1) == Some(&'~') {
            tokens.push(Token::new("TripleBond", "~~".into()));
            index += 2;
        } else if c == '-' || c == '+' {
            tokens.push(Token::new("Charges", c.to_string()));
            index += 1;
        } else if is_digit(c) {
            let mut end = index + 1;
            while end < chars.len() && is_digit(chars[end]) {
                end += 1;
            }
            tokens.push(Token::new("Digits", slice(&chars, index, end)));
            index = end;
        } else if is_alpha(c) {
            let mut end = index + 1;
            while end < chars.len() && is_alpha(chars[end]) {
                end += 1;
            }
            tokens.push(Token::new("Nucleus", slice(&chars, index, end)));
            index = end;
        } else if matches!(c, '(' | '[' | '{') {
            if let Some(end) = bracket_end(&chars, index) {
                tokens.push(Token::new("Nucleus", slice(&chars, index, end)));
                index = end;
            } else {
                tokens.push(Token::new("Parens", c.to_string()));
                index += 1;
            }
        } else if matches!(c, '\\' | ')' | ']' | '}') {
            tokens.push(Token::new("Parens", c.to_string()));
            index += 1;
        } else {
            tokens.push(Token::new("None", c.to_string()));
            index += 1;
        }
    }

    tokens
}

fn position_chem(chem: &str, mode: &str) -> Vec<Token> {
    let tokens = parse_chem(chem);
    let mut positioned = Vec::with_capacity(tokens.len());

    for (index, token) in tokens.iter().enumerate() {
        let previous = index
            .checked_sub(1)
            .and_then(|prev| tokens.get(prev))
            .map_or("None", |token| token.kind);

        let out = match token.kind {
            "Digits" if previous == "Nucleus" || previous == "Parens" => {
                Token::new("Subscript", token.text.clone())
            }
            "Charges" => {
                let mut text = token.text.replace('-', "\u{2212}");
                text = text.replace(['*', '.'], "\u{2022}");
                if previous == "None" || mode == "Scripts" {
                    Token::new("Elem", text)
                } else {
                    Token::new("Superscript", text)
                }
            }
            "Nucleus" => Token::new("Elem", token.text.clone()),
            _ => token.clone(),
        };
        positioned.push(out);
    }

    positioned
}

fn parse_reaction(chem: &str, mode: &str) -> Vec<Token> {
    let chars: Vec<char> = chem.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        let c = chars[index];

        if c == '@' {
            tokens.push(Token::new("None", "@".into()));
            break;
        }

        if c == '$' {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != '$' {
                end += 1;
            }
            let end = if end < chars.len() {
                end + 1
            } else {
                chars.len()
            };
            tokens.push(Token::new("Math", slice(&chars, index, end)));
            index = end;
            continue;
        }

        if c == '"' {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != '"' {
                end += 1;
            }
            let end = if end < chars.len() {
                end + 1
            } else {
                chars.len()
            };
            tokens.push(Token::new("Text", slice(&chars, index, end)));
            index = end;
            continue;
        }

        if is_space(c) {
            let mut end = index;
            while end < chars.len() && is_space(chars[end]) {
                end += 1;
            }

            if end < chars.len() && (chars[end] == '^' || chars[end] == 'v') {
                let kind = if chars[end] == '^' {
                    "Gaseous"
                } else {
                    "Precipitation"
                };
                let mut marker_end = end + 1;
                if marker_end < chars.len()
                    && (is_space(chars[marker_end])
                        || chars[marker_end] == '@'
                        || chars[marker_end] == ';')
                {
                    while marker_end < chars.len()
                        && (is_space(chars[marker_end])
                            || chars[marker_end] == '@'
                            || chars[marker_end] == ';')
                    {
                        marker_end += 1;
                    }
                    tokens.push(Token::new(kind, slice(&chars, index, marker_end)));
                    index = marker_end;
                    continue;
                }
            }

            tokens.push(Token::new("Space", slice(&chars, index, end)));
            index = end;
            continue;
        }

        let arrow_len = arrow_len_at(&chars, index);
        if arrow_len > 0 {
            let mut end = index + arrow_len;
            let mut args = 0;
            while args < 2 && end < chars.len() && chars[end] == '[' {
                let Some(close) = bracket_end(&chars, end) else {
                    break;
                };
                end = close;
                args += 1;
            }
            tokens.push(Token::new("Arrow", slice(&chars, index, end)));
            index = end;
            continue;
        }

        if c == '^' {
            if chars.get(index + 1) == Some(&'^') {
                let end = script_end(&chars, index + 2, &['_']);
                tokens.push(Token::new("Above", slice(&chars, index, end)));
                index = end;
            } else {
                let end = script_end(&chars, index + 1, &['_']);
                tokens.push(Token::new("Superscript", slice(&chars, index, end)));
                index = end;
            }
            continue;
        }

        if c == '_' {
            if chars.get(index + 1) == Some(&'_') {
                let end = script_end(&chars, index + 2, &['^']);
                tokens.push(Token::new("Below", slice(&chars, index, end)));
                index = end;
            } else {
                let end = script_end(&chars, index + 1, &['^']);
                tokens.push(Token::new("Subscript", slice(&chars, index, end)));
                index = end;
            }
            continue;
        }

        let mut end = index + 1;
        while end < chars.len() {
            let next = chars[end];
            if is_space(next)
                || matches!(next, '$' | '"' | '^' | '_' | '@')
                || (next == '<' && arrow_len_at(&chars, end) > 0)
            {
                break;
            }
            end += 1;
        }

        tokens.extend(position_chem(&slice(&chars, index, end), mode));
        index = end;
    }

    tokens
}

fn parse_arrow(txt: &str) -> Vec<Token> {
    let chars: Vec<char> = txt.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        let arrow_len = arrow_len_at(&chars, index);
        if arrow_len > 0 {
            let text = slice(&chars, index, index + arrow_len);
            tokens.push(Token::new("Arrow", text));
            index += arrow_len;
        } else if chars[index] == '[' {
            if let Some(end) = bracket_end(&chars, index) {
                tokens.push(Token::new("Args", slice(&chars, index, end)));
                index = end;
            } else {
                index += 1;
            }
        } else {
            index += 1;
        }
    }

    tokens
}

fn token_array(tokens: Vec<Token>) -> Array {
    let mut array = Array::new();
    for token in tokens {
        let mut dict = Dict::new();
        dict.insert("type".into(), token.kind.into_value());
        dict.insert("expr".into(), token.text.into_value());
        array.push(Value::Dict(dict));
    }
    array
}

#[func]
pub fn chem_parse_reaction(chem: Str, mode: Option<Str>) -> Array {
    let mode = mode.as_ref().map_or("Inline", |mode| mode.as_str());
    token_array(parse_reaction(chem.as_str(), mode))
}

#[func]
pub fn chem_parse_chem(chem: Str) -> Array {
    token_array(parse_chem(chem.as_str()))
}

#[func]
pub fn chem_position_chem(chem: Str, mode: Option<Str>) -> Array {
    let mode = mode.as_ref().map_or("Inline", |mode| mode.as_str());
    token_array(position_chem(chem.as_str(), mode))
}

#[func]
pub fn chem_parse_arrow(txt: Str) -> Array {
    token_array(parse_arrow(txt.as_str()))
}

#[func]
pub fn chem_char_replace(value: Str, chars: Str, replacement: Str) -> Str {
    let set: Vec<char> = chars.as_str().chars().collect();
    let mut out = String::with_capacity(value.as_str().len());
    for c in value.as_str().chars() {
        if set.contains(&c) {
            out.push_str(replacement.as_str());
        } else {
            out.push(c);
        }
    }
    out.into()
}

#[func]
pub fn chem_trim_chars(value: Str, chars: Str, repeat: Option<bool>) -> Str {
    let set: Vec<char> = chars.as_str().chars().collect();
    let cps: Vec<char> = value.as_str().chars().collect();
    let repeat = repeat.unwrap_or(true);

    let mut start = 0;
    let mut end = cps.len();
    if repeat {
        while start < end && set.contains(&cps[start]) {
            start += 1;
        }
        while end > start && set.contains(&cps[end - 1]) {
            end -= 1;
        }
    } else {
        if start < end && set.contains(&cps[start]) {
            start += 1;
        }
        if end > start && set.contains(&cps[end - 1]) {
            end -= 1;
        }
    }

    Str::from(cps[start..end].iter().collect::<String>())
}

#[func]
pub fn chem_trim_substring(value: Str, needle: Str, repeat: Option<bool>) -> Str {
    let needle = needle.as_str();
    let repeat = repeat.unwrap_or(true);
    let mut out = value.as_str().to_string();

    if needle.is_empty() {
        return out.into();
    }

    loop {
        let changed = if let Some(rest) = out.strip_prefix(needle) {
            out = rest.to_string();
            true
        } else if let Some(rest) = out.strip_suffix(needle) {
            out = rest.to_string();
            true
        } else {
            false
        };

        if !changed || !repeat {
            break;
        }
    }

    out.into()
}

#[func]
pub fn chem_quote_elements(value: Str) -> Str {
    let chars: Vec<char> = value.as_str().chars().collect();
    let mut out = String::with_capacity(value.as_str().len() + 2);
    let mut index = 0;

    while index < chars.len() {
        let c = chars[index];
        if is_upper(c) {
            let mut end = index + 1;
            while end < chars.len() && is_lower(chars[end]) {
                end += 1;
            }
            out.push('"');
            out.extend(&chars[index..end]);
            out.push('"');
            index = end;
        } else {
            out.push(c);
            index += 1;
        }
    }

    out.into()
}

#[func]
pub fn chem_clean_digits(value: Str, mode: Option<Str>) -> Str {
    let mut value = value.as_str().to_string();
    if mode
        .as_ref()
        .map_or(false, |mode| mode.as_str() == "Scripts")
    {
        value = value
            .chars()
            .map(|c| if c == '*' || c == '.' { '\u{2022}' } else { c })
            .collect();
    }
    let value = trim_chars_text(&value, "@;");
    let value = value.replace('-', "\u{2212}");
    value
        .chars()
        .map(|c| if c == '*' || c == '.' { '\u{22C5}' } else { c })
        .collect::<String>()
        .into()
}

fn trim_chars_text(value: &str, chars: &str) -> String {
    let set: Vec<char> = chars.chars().collect();
    let cps: Vec<char> = value.chars().collect();
    let start = cps
        .iter()
        .position(|c| !set.contains(c))
        .unwrap_or(cps.len());
    let end = cps
        .iter()
        .rposition(|c| !set.contains(c))
        .map_or(start, |index| index + 1);
    cps[start..end].iter().collect()
}
