use crate::{error::Error, units::Token};
use yeahnah_compiler_macros::token_matcher;

#[derive(Debug, Copy, Clone)]
pub struct TokenizerState<'a> {
    pub chars: &'a [char],
    pub index: usize,
    pub file_index: usize,
}

fn parse_char(
    TokenizerState {
        chars,
        index,
        file_index,
    }: TokenizerState,
) -> Result<usize, Error> {
    todo!()
}

fn parse_string(
    TokenizerState {
        chars,
        index,
        file_index,
    }: TokenizerState,
) -> Result<usize, Error> {
    todo!()
}

fn parse_number(
    TokenizerState {
        chars,
        index,
        file_index,
    }: TokenizerState,
) -> Result<usize, Error> {
    todo!()
}

token_matcher! {
    TokenVariant tokenize => {
        "\"".. => parse_string as String,
        "\'".. => parse_char as Char,
        if x where
            x.is_numeric()
            || (
                (x == '.' || x == '-')
                && index + 1 < chars.len() && chars[index + 1].is_numeric())
            => parse_number as Number,

        "!"       => Bang,
        ","       => Comma,
        "#"       => Hashtag,
        "*"       => Astresk,
        "?"       => QuestionMark,
        "$"       => Doller,
        "@"       => At,

        "("       => LeftParen,
        ")"       => RightParen,
        "["       => LeftSquare,
        "]"       => RightSquare,
        "{"       => LeftBrace,
        "}"       => RightBrace,

        "||"      => DoublePipe,
        "|"       => Pipe,

        ">>="     => ShiftRightAssign,
        ">>"      => ShiftRight,
        ">="      => GtEqual,
        ">"       => RightBrace,

        "<<="     => ShiftLeftAssign,
        "<<"      => ShiftLeft,
        "<="      => LtEqual,
        "<"       => LeftBrace,

        "++"      => Increment,
        "+="      => PlusAssign,
        "+"       => Plus,

        "--"      => Increment,
        "-="      => PlusAssign,
        "-"       => Plus,

        "case"    => Case,
        "const"   => Const,
        "else"    => Else,
        "for"     => For,
        "if"      => If,
        "impl"    => Impl,
        "mut"     => Mut,
        "struct"  => Struct,
        "typedef" => Typedef,
        "var"     => Var,
        "while"   => While,

        else => { unreachable!() },
    }
}

#[allow(dead_code)]
pub fn parse_stream(file_index: usize, src: String) -> Result<Vec<Token<TokenVariant>>, Error> {
    let chars = src.chars().collect::<Vec<char>>();
    let mut tokens = Vec::with_capacity(chars.len() / 5);
    let mut state = TokenizerState {
        chars: &chars,
        index: 0,
        file_index,
    };

    while state.index < state.chars.len() {
        let (token, index) = tokenize(state)?;
        state.index = index;
        tokens.push(token);
    }

    Ok(tokens)
}
