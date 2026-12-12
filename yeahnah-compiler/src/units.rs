use std::{path::PathBuf, range::RangeInclusive};

#[derive(Debug, Clone, Copy)]
pub enum TokenVariant {
    String,
    Char,
    Int,
    Decimal,

    Typedef,
    Srtuct,
    Union,
    Enum,
    Trait,
    For,
    While,
    Impl,
    In,
    Var,

    Identifier,

    LeftParen,
    RightParen,
    LeftSquare,
    RightSquare,
    LeftBrace,
    RightBrace,
    LeftAngle,
    RightAngle,

    Fullstop,
    Comma,
    Astresk,
    Ampersand,
    Slash,
    SemiColon,
    Colon,
    QuestionMark,
    Bang,
    Carrot,
    Percent,
    At,
    Hashtag,
    Doller,
    Plus,
    Minus,
    Equal,
    Pipe,
}

#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub file_index: usize,
    pub range: RangeInclusive<usize>,
    pub variant: TokenVariant,
}

#[derive(Debug, Clone)]
pub struct File {
    path: PathBuf,
    contents: String,
}

#[derive(Debug, Clone)]
pub struct Module {
    files: Vec<File>,
    tokens: Vec<Token>,
}
