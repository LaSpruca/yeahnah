// use crate::{
//     error::Error,
//     units::{Token, TokenVariant},
// };
// use yeahnah_compiler_macros::{text_match, token};

use yeahnah_compiler_macros::token_matcher;

use crate::{error::Error, units::Token};

#[derive(Debug, Copy, Clone)]
pub struct TokenizerState<'a> {
    pub chars: &'a [char],
    pub index: usize,
    pub file_index: usize,
}

// type TokenizerReturn = Option<Result<(Token, usize), Error>>;
// trait TokenizerFn: Fn(TokenizerState) -> TokenizerReturn + Copy {}
// impl<T> TokenizerFn for T where T: Fn(TokenizerState) -> TokenizerReturn + Copy {}

// #[derive(Clone, Copy)]
// struct TokenizerChain<T>(T)
// where
//     T: TokenizerFn;

// impl<T> TokenizerChain<T>
// where
//     T: TokenizerFn,
// {
//     pub const fn new(f: T) -> Self {
//         TokenizerChain(f)
//     }

//     pub const fn then<U>(self, next: U) -> TokenizerChain<impl TokenizerFn>
//     where
//         U: TokenizerFn,
//     {
//         TokenizerChain(move |inner| self.0(inner).or_else(|| next(inner)))
//     }
// }

// impl<T> FnOnce<(TokenizerState<'_>,)> for TokenizerChain<T>
// where
//     T: TokenizerFn,
// {
//     type Output = TokenizerReturn;

//     extern "rust-call" fn call_once(self, args: (TokenizerState<'_>,)) -> Self::Output {
//         self.0(args.0)
//     }
// }

// impl<T> FnMut<(TokenizerState<'_>,)> for TokenizerChain<T>
// where
//     T: TokenizerFn,
// {
//     extern "rust-call" fn call_mut(&mut self, args: (TokenizerState<'_>,)) -> Self::Output {
//         self.0(args.0)
//     }
// }

// impl<T> Fn<(TokenizerState<'_>,)> for TokenizerChain<T>
// where
//     T: TokenizerFn,
// {
//     extern "rust-call" fn call(&self, args: (TokenizerState<'_>,)) -> Self::Output {
//         self.0(args.0)
//     }
// }

// pub fn parse_string(
//     TokenizerState {
//         chars,
//         index,
//         file_index,
//     }: TokenizerState,
// ) -> TokenizerReturn {
//     if chars[index] != '"' {
//         return None;
//     }

//     todo!()
// }

// pub fn parse_char(
//     TokenizerState {
//         chars,
//         index,
//         file_index,
//     }: TokenizerState,
// ) -> TokenizerReturn {
//     if chars[index] != '\'' {
//         return None;
//     }

//     todo!()
// }

// pub fn parse_number(
//     TokenizerState {
//         chars,
//         index,
//         file_index,
//     }: TokenizerState,
// ) -> TokenizerReturn {
//     if chars[index].is_numeric() {
//         return None;
//     }

//     todo!();
// }

// pub fn parse_operators(
//     TokenizerState {
//         chars,
//         index,
//         file_index,
//     }: TokenizerState,
// ) -> TokenizerReturn {
//     let token = todo!();
//     #[allow(unreachable_code)]
//     match chars[index] {
//         token!(Equal, '='),
//         '!' => token!(Bang, 1),
//         ',' => token!(Comma, 1),
//         '#' => token!(Hashtag, 1),

//         '(' => token!(LeftParen, 1),
//         ')' => token!(RightParen, 1),
//         '[' => token!(LeftSquare, 1),
//         ']' => token!(RightSquare, 1),
//         '{' => token!(LeftBrace, 1),
//         '}' => token!(RightBrace, 1),

//         '<' if index + 2 < chars.len() && chars[index + 1] == '<' && chars[index + 2] == '=' => {
//             token!()
//         }
//         '<' if index + 1 < chars.len() && chars[index + 1] == '<' => Some(Ok((token, index + 2))),
//         '<' => Some(Ok((token, index + 1))),

//         '>' if index + 2 < chars.len() && chars[index + 1] == '>' && chars[index + 2] == '=' => {
//             Some(Ok((token, index + 2)))
//         }
//         '>' if index + 1 < chars.len() && chars[index + 1] == '>' => Some(Ok((token, index + 2))),
//         '>' => Some(Ok((token, index + 1))),

//         '+' if index + 1 < chars.len() && chars[index + 1] == '+' => Some(Ok((token, index + 2))),
//         '+' if index + 1 < chars.len() && chars[index + 1] == '=' => Some(Ok((token, index + 2))),
//         '+' => Some(Ok((token, index + 1))),

//         '-' if index + 1 < chars.len() && chars[index + 1] == '+' => Some(Ok((token, index + 2))),
//         '-' if index + 1 < chars.len() && chars[index + 1] == '=' => Some(Ok((token, index + 2))),
//         '-' => Some(Ok((token, index + 1))),

//         '.' if index + 2 < chars.len() && chars[index + 1] == '.' && chars[index + 2] == '=' => {
//             Some(Ok((token, index + 2)))
//         }
//         '.' if index + 1 < chars.len() && chars[index + 1] == '.' => Some(Ok((token, index + 2))),
//         '.' => Some(Ok((token, index + 1))),

//         _ => None,
//     }
// }

// pub fn parse_keyword(
//     TokenizerState {
//         chars,
//         index,
//         file_index,
//     }: TokenizerState,
// ) -> TokenizerReturn {
//     match chars[index] {
//         'c' if index + 4 < chars.len() && chars[index + 1..=index + 4] == ['o', 'n', 's', 't'] => {
//             Some(Ok((todo!(), index + 5)))
//         }
//         'c' if index + 3 < chars.len() && chars[index + 1..=index + 3] == ['a', 's', 'e'] => {
//             Some(Ok((todo!(), index + 4)))
//         }
//         'e' if index + 3 < chars.len() && chars[index + 1..=index + 3] == ['l', 's', 'e'] => {
//             Some(Ok((todo!(), index + 4)))
//         }
//         'f' if index + 2 < chars.len() && chars[index + 1..=index + 2] == ['o', 'r'] => {
//             Some(Ok((todo!(), index + 3)))
//         }
//         'i' if index + 3 < chars.len() && chars[index + 1..=index + 3] == ['m', 'p', 'l'] => {
//             Some(Ok((todo!(), index + 4)))
//         }
//         'i' if index + 1 < chars.len() && chars[index + 1] == 'f' => Some(Ok((todo!(), index + 2))),
//         'm' if index + 2 < chars.len() && chars[index + 1..=index + 2] == ['u', 't'] => {
//             Some(Ok((todo!(), index + 3)))
//         }
//         's' if index + 6 < chars.len()
//             && chars[index + 1..=index + 6] == ['t', 'r', 'u', 'c', 't'] =>
//         {
//             Some(Ok((todo!(), index + 6)))
//         }
//         's' => {}
//         't' => {}
//         'v' => {}
//         'w' => {}
//         _ => None,
//     }
// }

fn tokenize(
    TokenizerState {
        chars,
        index,
        file_index,
    }: TokenizerState,
) -> Result<(Token, usize), Error> {
    token_matcher! {
        "'".. => {},
        "!" => Bang
    }
}

#[allow(dead_code)]
pub fn parse_stream(file_index: usize, src: String) -> Result<Vec<Token>, Error> {
    // let tokenizer_chain = const {
    //     TokenizerChain::new(parse_string)
    //         .then(parse_char)
    //         .then(parse_number)
    //         .then(parse_operators)
    //         .then(parse_keyword)
    // };

    let chars = src.chars().collect::<Vec<char>>();
    let mut tokens = Vec::with_capacity(chars.len() / 5);
    let mut state = TokenizerState {
        chars: &chars,
        index: 0,
        file_index,
    };

    while state.index < state.chars.len() {
        let Some(value) = tokenize(state) else {
            break;
        };

        let (token, index) = value?;
        state.index = index;
        tokens.push(token);
    }

    Ok(tokens)
}
