mod eval;
mod format;
mod lexer;
mod parser;
#[cfg(test)]
mod tests;

pub use eval::evaluate;
pub use format::format_number;

#[derive(Debug, Clone, PartialEq)]
pub struct CalcResult {
    pub expression: String,
    pub value: f64,
    pub formatted: String,
    pub detail: String,
}
