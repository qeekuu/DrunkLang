use std::{iter::Peekable, str::Chars};

use crate::{
    LexerError, LexerErrorKind, Position,
    token::{Token, TokenKind},
};

pub fn tokenize(source: &str) -> Result<Vec<Token>, LexerError> {
    let mut lexer = Lexer::new(source);
    lexer.scan_tokens()
}

struct Lexer<'a> {
    chars: Peekable<Chars<'a>>,
    position: Position,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars().peekable(),
            position: Position::new(1, 1),
        }
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.next()?;

        if ch == '\n' {
            self.position.line += 1;
            self.position.column = 1;
        } else {
            self.position.column += 1;
        }
        Some(ch)
    }

    fn advance_if(&mut self, predicate: impl Fn(char) -> bool) -> Option<char> {
        let &ch = self.chars.peek()?;
        if predicate(ch) { self.advance() } else { None }
    }

    fn scan_tokens(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = Vec::new();

        loop {
            let start = self.position;

            let Some(c) = self.advance() else {
                break;
            };

            match c {
                // Handle single-character tokens
                ',' => {
                    tokens.push(Token::new(TokenKind::Comma, start));
                }
                '{' => {
                    tokens.push(Token::new(TokenKind::LBrace, start));
                }
                '(' => {
                    tokens.push(Token::new(TokenKind::LParen, start));
                }
                '}' => {
                    tokens.push(Token::new(TokenKind::RBrace, start));
                }
                ')' => {
                    tokens.push(Token::new(TokenKind::RParen, start));
                }
                ';' => {
                    tokens.push(Token::new(TokenKind::Semicolon, start));
                }
                // Handle whitespace and newlines
                ' ' | '\r' | '\t' | '\n' => {}
                // Handle comments
                '/' if self.advance_if(|c| c == '/').is_some() => {
                    while self.advance_if(|c| c != '\n').is_some() {}
                }
                '0'..='9' => {
                    let kind = self.scan_number(c, start)?;
                    tokens.push(Token::new(kind, start));
                }
                '-' if self.chars.peek().is_some_and(|d| d.is_ascii_digit()) => {
                    let kind = self.scan_number(c, start)?;
                    tokens.push(Token::new(kind, start));
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let kind = self.scan_word(c);
                    tokens.push(Token::new(kind, start));
                }
                '"' => {
                    let kind = self.scan_string(start)?;
                    tokens.push(Token::new(kind, start));
                }
                _ => {
                    return Err(LexerError::new(LexerErrorKind::UnknownCharacter(c), start));
                }
            }
        }
        tokens.push(Token::new(TokenKind::Eof, self.position));
        Ok(tokens)
    }

    fn scan_number(&mut self, first: char, start: Position) -> Result<TokenKind, LexerError> {
        let mut lexeme = String::new();
        lexeme.push(first);

        let first_digit = if first == '-' {
            let d = self
                .advance()
                .expect("match guard guarantees a digit after '-'");
            lexeme.push(d);
            d
        } else {
            first
        };

        if first_digit == '0' && self.chars.peek().is_some_and(|d| d.is_ascii_digit()) {
            return Err(LexerError::new(LexerErrorKind::LeadingZero, start));
        }

        while let Some(ch) = self.advance_if(|c| c.is_ascii_digit()) {
            lexeme.push(ch);
        }

        if self.advance_if(|c| c == '.').is_some() {
            lexeme.push('.');
            if !self.chars.peek().is_some_and(|d| d.is_ascii_digit()) {
                return Err(LexerError::new(
                    LexerErrorKind::MissingDigitAfterDecimalPoint,
                    self.position,
                ));
            }
            while let Some(ch) = self.advance_if(|c| c.is_ascii_digit()) {
                lexeme.push(ch);
            }

            self.ensure_no_number_suffix()?;

            let f: f64 = lexeme
                .parse()
                .expect("lexeme contains only digits, an optional '-' and one '.'");
            return Ok(TokenKind::Float(f));
        }

        self.ensure_no_number_suffix()?;

        let n: i64 = lexeme
            .parse()
            .map_err(|_| LexerError::new(LexerErrorKind::NumberTooLarge(lexeme.clone()), start))?;
        Ok(TokenKind::Int(n))
    }

    fn ensure_no_number_suffix(&mut self) -> Result<(), LexerError> {
        if let Some(&ch) = self.chars.peek()
            && (ch.is_ascii_alphabetic() || ch == '_')
        {
            return Err(LexerError::new(
                LexerErrorKind::InvalidNumberSuffix(ch),
                self.position,
            ));
        }
        Ok(())
    }

    fn scan_word(&mut self, first: char) -> TokenKind {
        let mut lexeme = String::new();
        lexeme.push(first);

        while let Some(ch) = self.advance_if(|c| c.is_ascii_alphanumeric() || c == '_') {
            lexeme.push(ch);
        }

        match lexeme.as_str() {
            "breathalyzer" => TokenKind::Breathalyzer,
            "buy_round" => TokenKind::BuyRound,
            "cheers" => TokenKind::Cheers,
            "cut_off" => TokenKind::CutOff,
            "double" => TokenKind::Double,
            "drink" => TokenKind::Drink,
            "else" => TokenKind::Else,
            "go_home" => TokenKind::GoHome,
            "hangover" => TokenKind::Hangover,
            "if_sober" => TokenKind::IfSober,
            "last_call" => TokenKind::LastCall,
            "listen" => TokenKind::Listen,
            "mix" => TokenKind::Mix,
            "nah" => TokenKind::Nah,
            "next_round" => TokenKind::NextRound,
            "pass_out" => TokenKind::PassOut,
            "pour" => TokenKind::Pour,
            "puke" => TokenKind::Puke,
            "raise" => TokenKind::Raise,
            "refill" => TokenKind::Refill,
            "round" => TokenKind::Round,
            "same" => TokenKind::Same,
            "shout" => TokenKind::Shout,
            "sip" => TokenKind::Sip,
            "spill" => TokenKind::Spill,
            "split_bill" => TokenKind::SplitBill,
            "stronger" => TokenKind::Stronger,
            "tab" => TokenKind::Tab,
            "tip" => TokenKind::Tip,
            "toast" => TokenKind::Toast,
            "weaker" => TokenKind::Weaker,
            _ => TokenKind::Identifier(lexeme),
        }
    }

    fn scan_string(&mut self, start: Position) -> Result<TokenKind, LexerError> {
        let mut lexeme = String::new();

        loop {
            let char_position = self.position;

            match self.advance() {
                Some('"') => return Ok(TokenKind::String(lexeme)),
                Some('\\') => match self.advance() {
                    Some('n') => lexeme.push('\n'),
                    Some('t') => lexeme.push('\t'),
                    Some('"') => lexeme.push('"'),
                    Some('\\') => lexeme.push('\\'),
                    Some(esc) => {
                        return Err(LexerError::new(
                            LexerErrorKind::UnknownEscapeSequence(esc),
                            char_position,
                        ));
                    }
                    None => {
                        return Err(LexerError::new(LexerErrorKind::UnterminatedString, start));
                    }
                },
                Some(ch) => lexeme.push(ch),
                None => return Err(LexerError::new(LexerErrorKind::UnterminatedString, start)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn token_kinds(source: &str) -> Vec<TokenKind> {
        tokenize(source)
            .unwrap()
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    fn lex_error(source: &str) -> LexerError {
        match tokenize(source) {
            Ok(tokens) => panic!("expected error for {source:?}, got {tokens:?}"),
            Err(err) => err,
        }
    }

    fn error_at(kind: LexerErrorKind, line: usize, column: usize) -> LexerError {
        LexerError::new(kind, Position::new(line, column))
    }

    fn positions(source: &str) -> Vec<(usize, usize)> {
        tokenize(source)
            .unwrap()
            .into_iter()
            .map(|token| (token.position.line, token.position.column))
            .collect()
    }

    #[test]
    fn test_tokenize_single_character_tokens() {
        let source = ",{}();";
        let expected_kinds = vec![
            TokenKind::Comma,
            TokenKind::LBrace,
            TokenKind::RBrace,
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_tokenize_whitespace_and_crlf() {
        let source = "; { }\t\r\n;";
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Semicolon,
                TokenKind::LBrace,
                TokenKind::RBrace,
                TokenKind::Semicolon,
                TokenKind::Eof,
            ]
        );

        assert_eq!(tokens[0].position.line, 1);
        assert_eq!(tokens[1].position.line, 1);
        assert_eq!(tokens[2].position.line, 1);
        assert_eq!(tokens[3].position.line, 2);
        assert_eq!(tokens[4].position.line, 2);
    }

    #[test]
    fn test_tokenize_unexpected_character() {
        assert_eq!(
            lex_error("@"),
            error_at(LexerErrorKind::UnknownCharacter('@'), 1, 1)
        );
    }

    #[test]
    fn test_tokenize_unexpected_character_in_line_two() {
        assert_eq!(
            lex_error("\n@"),
            error_at(LexerErrorKind::UnknownCharacter('@'), 2, 1)
        );
    }

    #[test]
    fn test_empty_source() {
        let source = "";
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, TokenKind::Eof);
    }

    #[test]
    fn test_char_in_line_two() {
        let source = "\n,";
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Comma);
        assert_eq!(tokens[0].position.line, 2);
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].position.line, 2);
    }

    #[test]
    fn test_comment_between_tokens() {
        let source = ";\n // This is a comment\n;";
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![TokenKind::Semicolon, TokenKind::Semicolon, TokenKind::Eof]
        );
        assert_eq!(tokens[0].position.line, 1);
        assert_eq!(tokens[1].position.line, 3);
        assert_eq!(tokens[2].position.line, 3);
    }

    #[test]
    fn test_comment_at_eof_without_newline() {
        let source = ";\n // This is a comment";
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();
        assert_eq!(kinds, vec![TokenKind::Semicolon, TokenKind::Eof]);
        assert_eq!(tokens[0].position.line, 1);
        assert_eq!(tokens[1].position.line, 2);
    }

    #[test]
    fn test_token_line_number_after_multiline_comment() {
        let source = "// line 1\n// line2\n\n{";
        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::LBrace);
        assert_eq!(tokens[0].position.line, 4);
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].position.line, 4);
    }

    #[test]
    fn test_lone_slash_returns_error() {
        assert_eq!(
            lex_error("; /"),
            error_at(LexerErrorKind::UnknownCharacter('/'), 1, 3)
        );
    }

    #[test]
    fn test_double_digit() {
        let source = "42;";
        let expected_kinds = vec![TokenKind::Int(42), TokenKind::Semicolon, TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_double_digit_with_space_between() {
        let source = "4 2";
        let expected_kinds = vec![TokenKind::Int(4), TokenKind::Int(2), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_single_digit_at_end_of_text() {
        let source = "9";
        let expected_kinds = vec![TokenKind::Int(9), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_integer_overflow_returns_err() {
        assert_eq!(
            lex_error("drink 99999999999999999999"),
            error_at(
                LexerErrorKind::NumberTooLarge("99999999999999999999".to_string()),
                1,
                7
            )
        );
    }

    #[test]
    fn test_negative_number() {
        let source = "-7";
        let expected_kinds = vec![TokenKind::Int(-7), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_negative_zero_number() {
        let source = "-0";
        let expected_kinds = vec![TokenKind::Int(-0), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_lone_negative_char() {
        assert_eq!(
            lex_error("- 7"),
            error_at(LexerErrorKind::UnknownCharacter('-'), 1, 1)
        );
    }

    #[test]
    fn test_smallest_i64_value() {
        let source = "-9223372036854775808";
        let expected_kinds = vec![TokenKind::Int(-9223372036854775808), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_lone_zero_is_ok() {
        let source = "0";
        let expected_kinds = vec![TokenKind::Int(0), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_zero_after_digit_is_ok() {
        let source = "10";
        let expected_kinds = vec![TokenKind::Int(10), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_zero_infront_digit_is_err() {
        assert_eq!(lex_error("08"), error_at(LexerErrorKind::LeadingZero, 1, 1));
    }

    #[test]
    fn test_minus_with_zero_infornt_digit_is_err() {
        assert_eq!(
            lex_error("drink -008"),
            error_at(LexerErrorKind::LeadingZero, 1, 7)
        );
    }

    #[test]
    fn test_valid_floating_point_numbers() {
        let source = "
            3.57;
            -2.5;
            0.5;
            ";
        let expected_kinds = vec![
            TokenKind::Float(3.57),
            TokenKind::Semicolon,
            TokenKind::Float(-2.5),
            TokenKind::Semicolon,
            TokenKind::Float(0.5),
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_invalid_floating_point_numbers() {
        let cases = [
            (
                "3.;",
                error_at(LexerErrorKind::MissingDigitAfterDecimalPoint, 1, 3),
            ),
            (
                "3.",
                error_at(LexerErrorKind::MissingDigitAfterDecimalPoint, 1, 3),
            ),
            (".5;", error_at(LexerErrorKind::UnknownCharacter('.'), 1, 1)),
            ("00.5;", error_at(LexerErrorKind::LeadingZero, 1, 1)),
        ];

        for (source, expected) in cases {
            assert_eq!(lex_error(source), expected, "wrong error for {source:?}");
        }
    }

    #[test]
    fn test_number_with_letter_suffix_is_err() {
        let cases = [
            ("5drink", 'd', 2),
            ("5x", 'x', 2),
            ("5.5x", 'x', 4),
            ("-5_", '_', 3),
            ("0a", 'a', 2),
        ];

        for (source, ch, column) in cases {
            assert_eq!(
                lex_error(source),
                error_at(LexerErrorKind::InvalidNumberSuffix(ch), 1, column),
                "wrong error for {source:?}"
            );
        }
    }

    #[test]
    fn test_identifiers() {
        let cases = ["x", "acc", "_tmp", "drink2", "a_b_c", "Kasia"];

        for source in cases {
            assert_eq!(
                token_kinds(source),
                vec![TokenKind::Identifier(source.to_string()), TokenKind::Eof],
                "wrong tokens for {source:?}"
            );
        }
    }

    #[test]
    fn test_identifier_followed_by_punctuation() {
        let source = "x;";
        let expected_kinds = vec![
            TokenKind::Identifier("x".to_string()),
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_identifiers_separated_by_whitespace() {
        let source = "a b\nc";
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Identifier("a".to_string()),
                TokenKind::Identifier("b".to_string()),
                TokenKind::Identifier("c".to_string()),
                TokenKind::Eof,
            ]
        );
        assert_eq!(tokens[2].position.line, 2);
    }

    #[test]
    fn test_keywords() {
        let cases = [
            // The stack
            ("drink", TokenKind::Drink),
            ("puke", TokenKind::Puke),
            ("sip", TokenKind::Sip),
            ("double", TokenKind::Double),
            ("cheers", TokenKind::Cheers),
            ("hangover", TokenKind::Hangover),
            ("breathalyzer", TokenKind::Breathalyzer),
            // Arithmetic
            ("refill", TokenKind::Refill),
            ("spill", TokenKind::Spill),
            ("buy_round", TokenKind::BuyRound),
            ("split_bill", TokenKind::SplitBill),
            ("tip", TokenKind::Tip),
            // Strings
            ("mix", TokenKind::Mix),
            // Comparing
            ("same", TokenKind::Same),
            ("stronger", TokenKind::Stronger),
            ("weaker", TokenKind::Weaker),
            ("nah", TokenKind::Nah),
            // Variables
            ("pour", TokenKind::Pour),
            // Rounds (loops)
            ("round", TokenKind::Round),
            ("tab", TokenKind::Tab),
            ("cut_off", TokenKind::CutOff),
            ("next_round", TokenKind::NextRound),
            // Decisions
            ("if_sober", TokenKind::IfSober),
            ("else", TokenKind::Else),
            // Toasts (functions)
            ("toast", TokenKind::Toast),
            ("raise", TokenKind::Raise),
            ("go_home", TokenKind::GoHome),
            // Input and output
            ("shout", TokenKind::Shout),
            ("listen", TokenKind::Listen),
            // Ending the night
            ("pass_out", TokenKind::PassOut),
            ("last_call", TokenKind::LastCall),
        ];

        assert_eq!(cases.len(), 31, "README lists 31 keywords");

        for (source, expected_kind) in cases {
            assert_eq!(
                token_kinds(source),
                vec![expected_kind, TokenKind::Eof],
                "wrong tokens for keyword {source:?}"
            );
        }
    }

    #[test]
    fn test_words_that_only_look_like_keywords_are_identifiers() {
        let cases = [
            "drinker",
            "_drink",
            "drink_more",
            "drink2",
            "Drink",
            "DRINK",
            "if_sobe",
        ];

        for source in cases {
            assert_eq!(
                token_kinds(source),
                vec![TokenKind::Identifier(source.to_string()), TokenKind::Eof],
                "{source:?} should be an identifier, not a keyword"
            );
        }
    }

    #[test]
    fn test_non_ascii_letter_is_err() {
        let cases = [("ż", 'ż', 1), ("piwo_ż", 'ż', 6), ("łyk", 'ł', 1)];

        for (source, ch, column) in cases {
            assert_eq!(
                lex_error(source),
                error_at(LexerErrorKind::UnknownCharacter(ch), 1, column),
                "wrong error for {source:?}"
            );
        }
    }

    #[test]
    fn test_keyword_with_identifier() {
        let source = "drink x;";
        let expected_kinds = vec![
            TokenKind::Drink,
            TokenKind::Identifier("x".to_string()),
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_number_followed_by_keyword_after_space() {
        let source = "5 drink";
        let expected_kinds = vec![TokenKind::Int(5), TokenKind::Drink, TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_line_from_readme() {
        let source = "drink 2; drink 3; refill; shout;    // 5";
        let expected_kinds = vec![
            TokenKind::Drink,
            TokenKind::Int(2),
            TokenKind::Semicolon,
            TokenKind::Drink,
            TokenKind::Int(3),
            TokenKind::Semicolon,
            TokenKind::Refill,
            TokenKind::Semicolon,
            TokenKind::Shout,
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_valid_string_literal() {
        let source = "\"cheers\"";
        let expected_kinds = vec![TokenKind::String("cheers".to_string()), TokenKind::Eof];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_string_contents() {
        // (DrunkLang source, expected string contents)
        let cases = [
            (r#""""#, ""),
            (r#""a b""#, "a b"),
            (r#""Hello, World! 🍺""#, "Hello, World! 🍺"),
            (
                r#""drink 5; // not a comment""#,
                "drink 5; // not a comment",
            ),
        ];

        for (source, expected) in cases {
            assert_eq!(
                token_kinds(source),
                vec![TokenKind::String(expected.to_string()), TokenKind::Eof],
                "wrong tokens for {source:?}"
            );
        }
    }

    #[test]
    fn test_string_followed_by_semicolon() {
        let source = r#"drink "x";"#;
        let expected_kinds = vec![
            TokenKind::Drink,
            TokenKind::String("x".to_string()),
            TokenKind::Semicolon,
            TokenKind::Eof,
        ];

        assert_eq!(token_kinds(source), expected_kinds);
    }

    #[test]
    fn test_multiline_string_keeps_start_line() {
        let source = "\"a\nb\";";
        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens[0].kind, TokenKind::String("a\nb".to_string()));
        assert_eq!(
            tokens[0].position.line, 1,
            "string token should have the line it starts on"
        );
        assert_eq!(tokens[1].kind, TokenKind::Semicolon);
        assert_eq!(tokens[1].position.line, 2);
    }

    #[test]
    fn test_unterminated_string_reports_start_line() {
        let cases = [
            ("\"abc", 1, 1),
            ("\"\n\nabc", 1, 1),
            ("drink;\n\"abc\n\n", 2, 1),
            ("drink \"abc", 1, 7),
        ];

        for (source, line, column) in cases {
            assert_eq!(
                lex_error(source),
                error_at(LexerErrorKind::UnterminatedString, line, column),
                "wrong error for {source:?}"
            );
        }
    }

    #[test]
    fn test_string_escape_sequences() {
        // Left: DrunkLang source (raw string, so backslashes are literal).
        // Right: string contents after the lexer translates the escapes.
        let cases = [
            (r#""a\nb""#, "a\nb"),
            (r#""tab\there""#, "tab\there"),
            (r#""say \"hi\"""#, "say \"hi\""),
            (r#""back\\slash""#, "back\\slash"),
            (r#""\\n""#, "\\n"),
            (r#""\n\t\"\\""#, "\n\t\"\\"),
        ];

        for (source, expected) in cases {
            assert_eq!(
                token_kinds(source),
                vec![TokenKind::String(expected.to_string()), TokenKind::Eof],
                "wrong tokens for {source:?}"
            );
        }
    }

    #[test]
    fn test_escaped_newline_does_not_change_line() {
        let source = r#""a\nb";"#;
        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens[1].kind, TokenKind::Semicolon);
        assert_eq!(
            tokens[1].position.line, 1,
            "'\\n' escape is not a real line break"
        );
    }

    #[test]
    fn test_unknown_escape_sequence_is_err() {
        let cases = [
            (r#""\q""#, 1, 2),
            (r#""a\q""#, 1, 3),
            ("drink\n\"ab\\q\"", 2, 4),
        ];

        for (source, line, column) in cases {
            assert_eq!(
                lex_error(source),
                error_at(LexerErrorKind::UnknownEscapeSequence('q'), line, column),
                "wrong error for {source:?}"
            );
        }
    }

    #[test]
    fn test_backslash_at_end_of_file_is_unterminated() {
        assert_eq!(
            lex_error(r#"drink "abc\"#),
            error_at(LexerErrorKind::UnterminatedString, 1, 7)
        );
    }

    #[test]
    fn test_token_columns() {
        let cases = [
            ("drink x;", vec![(1, 1), (1, 7), (1, 8), (1, 9)]),
            ("42;", vec![(1, 1), (1, 3), (1, 4)]),
            ("3.5 -7;", vec![(1, 1), (1, 5), (1, 7), (1, 8)]),
            ("\"ab\" x", vec![(1, 1), (1, 6), (1, 7)]),
            ("// hi\n  x", vec![(2, 3), (2, 4)]),
            (
                "drink;\n  shout;",
                vec![(1, 1), (1, 6), (2, 3), (2, 8), (2, 9)],
            ),
            ("\"a\nb\" x", vec![(1, 1), (2, 4), (2, 5)]),
        ];

        for (source, expected) in cases {
            assert_eq!(
                positions(source),
                expected,
                "wrong positions for {source:?}"
            );
        }
    }

    #[test]
    fn test_error_display_starts_with_position() {
        let err = error_at(LexerErrorKind::UnknownCharacter('@'), 3, 7);
        let message = err.to_string();

        assert!(
            message.starts_with("💥 line 3, column 7: "),
            "got {message:?}"
        );
        assert!(message.contains("'@'"), "got {message:?}");
    }

    #[test]
    fn test_error_display_number_too_large() {
        let err = error_at(LexerErrorKind::NumberTooLarge("123".to_string()), 1, 1);

        assert!(err.to_string().contains("123"));
    }

    #[test]
    fn test_render_points_at_error_column() {
        let source = "drink 1;\ndrink @;";
        let err = lex_error(source);

        let expected = format!("{err}\n   2 | drink @;\n     |       ^-- Drinks here.");
        assert_eq!(err.render(source), expected);
    }

    #[test]
    fn test_render_error_in_first_column() {
        let source = "@";
        let err = lex_error(source);

        let expected = format!("{err}\n   1 | @\n     | ^-- Drinks here.");
        assert_eq!(err.render(source), expected);
    }

    #[test]
    fn test_render_without_source_line_is_only_header() {
        let err = error_at(LexerErrorKind::UnterminatedString, 5, 1);

        assert_eq!(err.render("drink 1;"), err.to_string());
    }
}
