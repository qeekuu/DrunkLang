use std::{iter::Peekable, str::Chars};

use crate::token::{Token, TokenKind};

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let mut lexer = Lexer::new(source);
    lexer.scan_tokens()
}

struct Lexer<'a> {
    chars: Peekable<Chars<'a>>,
    line: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars().peekable(),
            line: 1,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.next()?;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn scan_tokens(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(c) = self.advance() {
            let line = self.line;

            match c {
                // Handle single-character tokens
                ',' => {
                    tokens.push(Token::new(TokenKind::Comma, line));
                }
                '{' => {
                    tokens.push(Token::new(TokenKind::LBrace, line));
                }
                '(' => {
                    tokens.push(Token::new(TokenKind::LParen, line));
                }
                '}' => {
                    tokens.push(Token::new(TokenKind::RBrace, line));
                }
                ')' => {
                    tokens.push(Token::new(TokenKind::RParen, line));
                }
                ';' => {
                    tokens.push(Token::new(TokenKind::Semicolon, line));
                }
                // Handle whitespace and newlines
                ' ' | '\r' | '\t' | '\n' => {}
                // Handle comments
                '/' if self.chars.next_if_eq(&'/').is_some() => {
                    while self.chars.next_if(|&c| c != '\n').is_some() {}
                }
                '0'..='9' => {
                    let kind = self.scan_number(c)?;
                    tokens.push(Token::new(kind, line));
                }
                '-' if self.chars.peek().is_some_and(|d| d.is_ascii_digit()) => {
                    let kind = self.scan_number(c)?;
                    tokens.push(Token::new(kind, line));
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let kind = self.scan_word(c);
                    tokens.push(Token::new(kind, line));
                }
                '"' => {
                    let kind = self.scan_string()?;
                    tokens.push(Token::new(kind, line));
                }
                _ => {
                    return Err(format!("Unexpected character '{}' at line {}", c, line));
                }
            }
        }
        tokens.push(Token::new(TokenKind::Eof, self.line));
        Ok(tokens)
    }

    fn scan_number(&mut self, first: char) -> Result<TokenKind, String> {
        let mut lexeme = String::new();
        lexeme.push(first);

        let first_digit = if first == '-' {
            let d = self
                .chars
                .next()
                .expect("match guard guarantees a digit after '-'");
            lexeme.push(d);
            d
        } else {
            first
        };

        if first_digit == '0' && self.chars.peek().is_some_and(|d| d.is_ascii_digit()) {
            return Err(format!("Leading zero in integer at line {}", self.line));
        }

        while let Some(ch) = self.chars.next_if(|d| d.is_ascii_digit()) {
            lexeme.push(ch);
        }

        if self.chars.next_if_eq(&'.').is_some() {
            lexeme.push('.');
            if !self.chars.peek().is_some_and(|d| d.is_ascii_digit()) {
                return Err(format!("Expected digit after '.' at line {}", self.line));
            }
            while let Some(ch) = self.chars.next_if(|d| d.is_ascii_digit()) {
                lexeme.push(ch);
            }

            self.ensure_no_number_suffix()?;

            let f: f64 = lexeme.parse().map_err(|err| {
                format!("Invalid float '{}' at line {}: {}", lexeme, self.line, err)
            })?;
            return Ok(TokenKind::Float(f));
        }

        self.ensure_no_number_suffix()?;

        let n: i64 = lexeme.parse().map_err(|err| {
            format!(
                "Invalid integer '{}' at line {}: {}",
                lexeme, self.line, err
            )
        })?;
        Ok(TokenKind::Int(n))
    }

    fn ensure_no_number_suffix(&mut self) -> Result<(), String> {
        if let Some(&ch) = self.chars.peek()
            && (ch.is_ascii_alphabetic() || ch == '_')
        {
            return Err(format!(
                "Unexpected character '{}' in number suffix at line {}",
                ch, self.line
            ));
        }
        Ok(())
    }

    fn scan_word(&mut self, first: char) -> TokenKind {
        let mut lexeme = String::new();
        lexeme.push(first);

        while let Some(ch) = self
            .chars
            .next_if(|&c| c.is_ascii_alphanumeric() || c == '_')
        {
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

    fn scan_string(&mut self) -> Result<TokenKind, String> {
        let mut lexeme = String::new();

        let start_line = self.line;

        loop {
            match self.advance() {
                Some('"') => return Ok(TokenKind::String(lexeme)),
                Some('\\') => match self.advance() {
                    Some('n') => lexeme.push('\n'),
                    Some('t') => lexeme.push('\t'),
                    Some('"') => lexeme.push('"'),
                    Some('\\') => lexeme.push('\\'),
                    Some(esc) => {
                        return Err(format!(
                            "Unknow escape sequence '\\{}' at line: {}",
                            esc, self.line
                        ));
                    }
                    None => return Err(format!("Unterminated string at line: {}", start_line)),
                },
                Some(ch) => lexeme.push(ch),
                None => return Err(format!("Unterminated string at line: {}", start_line)),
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

        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[1].line, 1);
        assert_eq!(tokens[2].line, 1);
        assert_eq!(tokens[3].line, 2);
        assert_eq!(tokens[4].line, 2);
    }

    #[test]
    fn test_tokenize_unexpected_character() {
        let source = "@";
        let result = tokenize(source);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unexpected character '@' at line 1");
    }

    #[test]
    fn test_tokenize_unexpected_character_in_line_two() {
        let source = "\n@";
        let result = tokenize(source);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unexpected character '@' at line 2");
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
        assert_eq!(tokens[0].line, 2);
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].line, 2);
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
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[1].line, 3);
        assert_eq!(tokens[2].line, 3);
    }

    #[test]
    fn test_comment_at_eof_without_newline() {
        let source = ";\n // This is a comment";
        let tokens = tokenize(source).unwrap();

        let kinds: Vec<TokenKind> = tokens.iter().map(|token| token.kind.clone()).collect();
        assert_eq!(kinds, vec![TokenKind::Semicolon, TokenKind::Eof]);
        assert_eq!(tokens[0].line, 1);
        assert_eq!(tokens[1].line, 2);
    }

    #[test]
    fn test_token_line_number_after_multiline_comment() {
        let source = "// line 1\n// line2\n\n{";
        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::LBrace);
        assert_eq!(tokens[0].line, 4);
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].line, 4);
    }

    #[test]
    fn test_lone_slash_returns_error() {
        let source = "; /";
        let result = tokenize(source);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unexpected character '/' at line 1");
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
        let source = "99999999999999999999";
        let result = tokenize(source);

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.contains("99999999999999999999"));
        assert!(err.contains("line 1"));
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
        let source = "- 7";
        let result = tokenize(source);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Unexpected character '-' at line 1");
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
        let source = "08";
        let result = tokenize(source);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Leading zero in integer at line 1");
    }

    #[test]
    fn test_minus_with_zero_infornt_digit_is_err() {
        let source = "-008";
        let result = tokenize(source);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Leading zero in integer at line 1");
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
            ("3.;", "Expected digit after '.'"),
            (".5;", "Unexpected character '.'"),
            ("00.5;", "Leading zero"),
        ];

        for (source, expected_message) in cases {
            let result = tokenize(source);

            assert!(
                result.is_err(),
                "expected error for {source:?}, got {result:?}"
            );
            let err = result.unwrap_err();
            assert!(
                err.contains(expected_message),
                "error for {source:?} should contain {expected_message:?}, got {err:?}"
            );
        }
    }

    #[test]
    fn test_number_with_letter_suffix_is_err() {
        let cases = [
            ("5drink", "'d'"),
            ("5.5x", "'x'"),
            ("-5_", "'_'"),
            ("0a", "'a'"),
        ];

        for (source, expected_char) in cases {
            let result = tokenize(source);

            assert!(
                result.is_err(),
                "expected error for {source:?}, got {result:?}"
            );
            let err = result.unwrap_err();
            assert!(
                err.contains("number suffix") && err.contains(expected_char),
                "error for {source:?} should be a number suffix error with {expected_char}, got {err:?}"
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
        assert_eq!(tokens[2].line, 2);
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
        for source in ["ż", "piwo_ż", "łyk"] {
            let result = tokenize(source);

            assert!(
                result.is_err(),
                "expected error for {source:?}, got {result:?}"
            );
            assert!(result.unwrap_err().contains("Unexpected character"));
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
            tokens[0].line, 1,
            "string token should have the line it starts on"
        );
        assert_eq!(tokens[1].kind, TokenKind::Semicolon);
        assert_eq!(tokens[1].line, 2);
    }

    #[test]
    fn test_unterminated_string_reports_start_line() {
        let cases = [("\"abc", 1), ("\"\n\nabc", 1), ("drink;\n\"abc\n\n", 2)];

        for (source, start_line) in cases {
            let result = tokenize(source);

            assert!(
                result.is_err(),
                "expected error for {source:?}, got {result:?}"
            );
            let err = result.unwrap_err();
            assert!(
                err.contains("Unterminated string") && err.contains(&start_line.to_string()),
                "error for {source:?} should report unterminated string at line {start_line}, got {err:?}"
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
        assert_eq!(tokens[1].line, 1, "'\\n' escape is not a real line break");
    }

    #[test]
    fn test_unknown_escape_sequence_is_err() {
        let source = r#""\q""#;
        let result = tokenize(source);

        assert!(result.is_err(), "expected error, got {result:?}");
        let err = result.unwrap_err();
        assert!(
            err.contains("escape") && err.contains(r"'\q'"),
            "error should mention the unknown escape '\\q', got {err:?}"
        );
    }

    #[test]
    fn test_backslash_at_end_of_file_is_unterminated() {
        let source = r#""abc\"#;
        let result = tokenize(source);

        assert!(result.is_err(), "expected error, got {result:?}");
        assert!(result.unwrap_err().contains("Unterminated string"));
    }
}
