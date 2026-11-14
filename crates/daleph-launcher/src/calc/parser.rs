use super::eval::eval_func;
use super::lexer::Token;
use std::f64::consts::{E, PI, TAU};

pub(super) struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    pub(super) fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    pub(super) fn is_at_end(&self) -> bool {
        self.pos == self.tokens.len()
    }

    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&'a Token> {
        let tok = self.tokens.get(self.pos)?;
        self.pos += 1;
        Some(tok)
    }

    pub(super) fn parse_expr(&mut self) -> Option<f64> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    lhs += self.parse_term()?;
                }
                Token::Minus => {
                    self.next();
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(lhs)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.next();
                    lhs *= self.parse_power()?;
                }
                Token::Slash => lhs = self.parse_div(lhs)?,
                Token::Percent => lhs = self.parse_percent_op(lhs)?,
                Token::LParen | Token::Ident(_) => lhs *= self.parse_power()?,
                _ => break,
            }
        }
        Some(lhs)
    }

    fn parse_div(&mut self, lhs: f64) -> Option<f64> {
        self.next();
        let rhs = self.parse_power()?;
        (rhs != 0.0).then_some(lhs / rhs)
    }

    fn parse_percent_op(&mut self, lhs: f64) -> Option<f64> {
        self.next();
        if is_operand_start(self.peek()) {
            let rhs = self.parse_power()?;
            (rhs != 0.0).then_some(lhs % rhs)
        } else {
            Some(lhs / 100.0)
        }
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_power()?; // right-associative
            Some(base.powf(exp))
        } else {
            Some(base)
        }
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Some(-self.parse_unary()?)
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Option<f64> {
        let mut val = self.parse_primary()?;
        while matches!(self.peek(), Some(Token::Percent)) {
            if is_operand_start(self.tokens.get(self.pos + 1)) {
                break;
            }
            self.next();
            val /= 100.0;
        }
        Some(val)
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.next()? {
            Token::Number(n) => Some(*n),
            Token::LParen => {
                let inner = self.parse_expr()?;
                matches!(self.next(), Some(Token::RParen)).then_some(inner)
            }
            Token::Ident(name) => self.parse_ident(name),
            _ => None,
        }
    }

    fn parse_ident(&mut self, name: &str) -> Option<f64> {
        if matches!(self.peek(), Some(Token::LParen)) {
            let args = self.parse_call_args()?;
            eval_func(name, &args)
        } else {
            eval_constant(name)
        }
    }

    fn parse_call_args(&mut self) -> Option<Vec<f64>> {
        self.next(); // consume `(`
        let mut args = Vec::new();
        if !matches!(self.peek(), Some(Token::RParen)) {
            args.push(self.parse_expr()?);
            while matches!(self.peek(), Some(Token::Comma)) {
                self.next();
                args.push(self.parse_expr()?);
            }
        }
        matches!(self.next(), Some(Token::RParen)).then_some(args)
    }
}

fn is_operand_start(tok: Option<&Token>) -> bool {
    matches!(
        tok,
        Some(Token::Number(_) | Token::Ident(_) | Token::LParen)
    )
}

fn eval_constant(name: &str) -> Option<f64> {
    match name {
        "pi" => Some(PI),
        "e" => Some(E),
        "tau" => Some(TAU),
        _ => None,
    }
}
