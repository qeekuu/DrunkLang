#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Single-character tokens
    Comma,
    LBrace,
    LParen,
    RBrace,
    RParen,
    Semicolon,

    // Literals
    Identifier(String),
    Int(i64),
    Float(f64),
    String(String),

    // Keywords
    Breathalyzer,
    BuyRound,
    Cheers,
    CutOff,
    Double,
    Drink,
    Else,
    GoHome,
    Hangover,
    IfSober,
    LastCall,
    Listen,
    Mix,
    Nah,
    NextRound,
    PassOut,
    Pour,
    Puke,
    Raise,
    Refill,
    Round,
    Same,
    Shout,
    Sip,
    Spill,
    SplitBill,
    Stronger,
    Tab,
    Tip,
    Toast,
    Weaker,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize) -> Self {
        Self { kind, line }
    }
}
