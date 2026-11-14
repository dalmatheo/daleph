use super::format::{format_detail, format_number};
use super::lexer::{tokenize, Token};
use super::parser::Parser;
use super::CalcResult;

pub(super) fn eval_func(name: &str, args: &[f64]) -> Option<f64> {
    match (name, args) {
        ("sin", [x]) => Some(x.sin()),
        ("cos", [x]) => Some(x.cos()),
        ("tan", [x]) => Some(x.tan()),
        ("asin", [x]) => Some(x.asin()),
        ("acos", [x]) => Some(x.acos()),
        ("atan", [x]) => Some(x.atan()),
        ("sqrt", [x]) if *x >= 0.0 => Some(x.sqrt()),
        ("cbrt", [x]) => Some(x.cbrt()),
        ("abs", [x]) => Some(x.abs()),
        ("ln", [x]) if *x > 0.0 => Some(x.ln()),
        ("log" | "log10", [x]) if *x > 0.0 => Some(x.log10()),
        ("log2", [x]) if *x > 0.0 => Some(x.log2()),
        ("exp", [x]) => Some(x.exp()),
        ("floor", [x]) => Some(x.floor()),
        ("ceil", [x]) => Some(x.ceil()),
        ("round", [x]) => Some(x.round()),
        ("min", [a, b]) => Some(a.min(*b)),
        ("max", [a, b]) => Some(a.max(*b)),
        ("pow", [a, b]) => Some(a.powf(*b)),
        _ => None,
    }
}

fn is_inline_math(expr: &str, tokens: &[Token]) -> bool {
    let has_op_or_call = tokens.iter().any(|t| {
        matches!(
            t,
            Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::Percent
                | Token::Caret
                | Token::LParen
        )
    });
    let is_radix = ["0x", "0X", "0b", "0B", "0o", "0O"]
        .iter()
        .any(|p| expr.starts_with(p));
    has_op_or_call || is_radix
}

pub fn evaluate(raw: &str, explicit: bool) -> Option<CalcResult> {
    let expr = raw.trim();
    if expr.is_empty() {
        return None;
    }
    let tokens = tokenize(expr)?;
    if tokens.is_empty() || (!explicit && !is_inline_math(expr, &tokens)) {
        return None;
    }

    let mut parser = Parser::new(&tokens);
    let value = parser.parse_expr()?;
    if !parser.is_at_end() || !value.is_finite() {
        return None;
    }

    let formatted = format_number(value);
    let detail = format_detail(expr, value, &formatted);
    Some(CalcResult {
        expression: expr.to_string(),
        value,
        formatted,
        detail,
    })
}
