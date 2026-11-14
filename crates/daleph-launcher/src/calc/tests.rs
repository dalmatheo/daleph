use super::*;

#[test]
fn evaluates_precedence_power_functions_and_implicit_mul() {
    assert_eq!(evaluate("2 + 3 * 4", false).unwrap().formatted, "14");
    assert_eq!(evaluate("(2 + 3) * 4", false).unwrap().formatted, "20");
    assert_eq!(evaluate("2^3^2", false).unwrap().formatted, "512");
    assert_eq!(evaluate("2(3 + 4)", false).unwrap().formatted, "14");
    assert_eq!(evaluate("sqrt(144) + 8", false).unwrap().formatted, "20");
    assert_eq!(evaluate("200 * 15%", false).unwrap().formatted, "30");
    assert_eq!(evaluate("0xff + 1", false).unwrap().formatted, "256");
    assert_eq!(evaluate("sin(pi / 2)", false).unwrap().formatted, "1");
}

#[test]
fn inline_mode_ignores_plain_words_and_single_numbers() {
    assert!(evaluate("firefox", false).is_none());
    assert!(evaluate("e", false).is_none());
    assert!(evaluate("42", false).is_none());
    assert_eq!(evaluate("42", true).unwrap().formatted, "42");
    assert_eq!(evaluate("0xff", false).unwrap().formatted, "255");
}
