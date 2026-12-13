use crate::error::Error;
use yn_compiler_lib::{
    tokenizer::{Token, TokenizerState},
    tokenizer_function,
};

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

fn parse_attr(TokenizerState { chars, index, .. }: TokenizerState) -> Result<usize, Error> {
    let mut i = index;
    while i < chars.len() && chars[i] != '\n' {
        i += 1;
    }

    Ok(i - index)
}

tokenizer_function! {
    TokenVariant tokenize { err: Error } => {
        "\"".. => parse_string as String,
        "\'".. => parse_char as Char,
        "#".. => parse_attr as ParseAttr,
        if x where
            x.is_numeric()
            || (
                (x == '.' || x == '-')
                && index + 1 < chars.len() && chars[index + 1].is_numeric())
            => parse_number as Number,

        "!"       => Bang,
        ","       => Comma,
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
        "switch"  => Switch,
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
