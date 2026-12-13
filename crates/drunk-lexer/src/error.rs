use core::fmt;
use std::fmt::Display;

use crate::Position;

#[derive(Debug, Clone, PartialEq)]
pub enum LexerErrorKind {
    UnknownCharacter(char),
    UnterminatedString,
    UnknownEscapeSequence(char),
    LeadingZero,
    MissingDigitAfterDecimalPoint,
    InvalidNumberSuffix(char),
    NumberTooLarge(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexerError {
    pub kind: LexerErrorKind,
    pub position: Position,
}

impl LexerError {
    pub fn new(kind: LexerErrorKind, position: Position) -> Self {
        Self { kind, position }
    }

    pub fn render(&self, source: &str) -> String {
        let header = self.to_string();

        let Some(line_idx) = self.position.line.checked_sub(1) else {
            return header;
        };

        let Some(line_text) = source.lines().nth(line_idx) else {
            return header;
        };

        let col_offset = self.position.column.saturating_sub(1);
        let prefix = format!("{:>4}", self.position.line);
        let gutter = format!("{:>4}", "");

        let mut report = header;
        report.push('\n');
        report.push_str(&format!("{prefix} | {line_text}\n"));
        report.push_str(&format!(
            "{gutter} | {}^-- Drinks here.",
            " ".repeat(col_offset)
        ));
        report
    }
}

impl Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let line = self.position.line;
        let column = self.position.column;

        write!(f, "💥 line {line}, column {column}: ")?;

        match &self.kind {
            LexerErrorKind::UnknownCharacter(ch) => write!(
                f,
                "Who let '{ch}' in? It's not on the guest list (unknown character)"
            ),
            LexerErrorKind::UnterminatedString => write!(
                f,
                "You opened a string and never closed it, like a tab at the bar (unterminated string)"
            ),
            LexerErrorKind::UnknownEscapeSequence(ch) => write!(
                f,
                r#"'\{ch}' isn't on the menu, try \n, \t, \" or \\ (unknown escape sequence)"#
            ),
            LexerErrorKind::LeadingZero => write!(
                f,
                "Lose the leading zero, you're not James Bond (leading zero in number)"
            ),
            LexerErrorKind::MissingDigitAfterDecimalPoint => write!(
                f,
                "A dot and then nothing? Finish your drink, I mean your number (missing digit after '.')"
            ),
            LexerErrorKind::InvalidNumberSuffix(ch) => write!(
                f,
                "'{ch}' is all over that number, give it some personal space (letter right after a number)"
            ),
            LexerErrorKind::NumberTooLarge(number) => write!(
                f,
                "{number} is way too much to drink, even for you (number too large)"
            ),
        }
    }
}

impl std::error::Error for LexerError {}
