#[derive(Debug, Clone, PartialEq)]
pub(super) enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
}

pub(super) fn tokenize(input: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut pos = 0;

    while pos < bytes.len() {
        let ch = bytes[pos] as char;
        if ch.is_ascii_whitespace() {
            pos += 1;
            continue;
        }
        let token = if let Some(tok) = lex_single_char(ch) {
            pos += 1;
            tok
        } else if ch.is_ascii_digit() || ch == '.' {
            lex_number(input, &mut pos)?
        } else if ch.is_ascii_alphabetic() {
            lex_ident(input, &mut pos)
        } else {
            lex_utf8_operator(input, &mut pos)?
        };
        tokens.push(token);
    }

    Some(tokens)
}

fn lex_single_char(ch: char) -> Option<Token> {
    match ch {
        '+' => Some(Token::Plus),
        '-' => Some(Token::Minus),
        '*' => Some(Token::Star),
        '/' => Some(Token::Slash),
        '%' => Some(Token::Percent),
        '^' => Some(Token::Caret),
        '(' => Some(Token::LParen),
        ')' => Some(Token::RParen),
        ',' => Some(Token::Comma),
        _ => None,
    }
}

fn lex_number(input: &str, pos: &mut usize) -> Option<Token> {
    let bytes = input.as_bytes();
    if let Some(radix) = radix_prefix(bytes, *pos) {
        return lex_radix_digits(input, pos, radix);
    }
    let start = *pos;
    let starts_with_dot = bytes[*pos] == b'.';
    *pos += 1;
    scan_decimal_mantissa(bytes, pos, starts_with_dot);
    scan_exponent(bytes, pos);
    let raw = input[start..*pos].replace('_', "");
    let val = raw.parse::<f64>().ok()?;
    Some(Token::Number(val))
}

fn radix_prefix(bytes: &[u8], pos: usize) -> Option<u32> {
    if bytes[pos] != b'0' || pos + 2 >= bytes.len() {
        return None;
    }
    match bytes[pos + 1] {
        b'x' | b'X' => Some(16),
        b'b' | b'B' => Some(2),
        b'o' | b'O' => Some(8),
        _ => None,
    }
}

fn lex_radix_digits(input: &str, pos: &mut usize, radix: u32) -> Option<Token> {
    let bytes = input.as_bytes();
    *pos += 2;
    let digits_start = *pos;
    while *pos < bytes.len() && ((bytes[*pos] as char).is_digit(radix) || bytes[*pos] == b'_') {
        *pos += 1;
    }
    let raw = input[digits_start..*pos].replace('_', "");
    let val = u64::from_str_radix(&raw, radix).ok()?;
    Some(Token::Number(val as f64))
}

fn scan_decimal_mantissa(bytes: &[u8], pos: &mut usize, mut seen_dot: bool) {
    while *pos < bytes.len() {
        let c = bytes[*pos] as char;
        if c.is_ascii_digit() || c == '_' {
            *pos += 1;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
            *pos += 1;
        } else {
            break;
        }
    }
}

fn scan_exponent(bytes: &[u8], pos: &mut usize) {
    if *pos >= bytes.len() || !matches!(bytes[*pos], b'e' | b'E') {
        return;
    }
    let save = *pos;
    *pos += 1;
    if *pos < bytes.len() && matches!(bytes[*pos], b'+' | b'-') {
        *pos += 1;
    }
    let exp_start = *pos;
    while *pos < bytes.len() && (bytes[*pos] as char).is_ascii_digit() {
        *pos += 1;
    }
    if *pos == exp_start {
        *pos = save;
    }
}

fn lex_ident(input: &str, pos: &mut usize) -> Token {
    let bytes = input.as_bytes();
    let start = *pos;
    *pos += 1;
    while *pos < bytes.len() && (bytes[*pos] as char).is_ascii_alphanumeric() {
        *pos += 1;
    }
    Token::Ident(input[start..*pos].to_ascii_lowercase())
}

fn lex_utf8_operator(input: &str, pos: &mut usize) -> Option<Token> {
    let rest = &input[*pos..];
    if let Some(stripped) = rest.strip_prefix('×') {
        *pos = input.len() - stripped.len();
        Some(Token::Star)
    } else {
        let stripped = rest.strip_prefix('÷')?;
        *pos = input.len() - stripped.len();
        Some(Token::Slash)
    }
}
