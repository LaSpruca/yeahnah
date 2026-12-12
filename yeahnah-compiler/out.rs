#![feature(prelude_import)]
#![feature(fn_traits)]
#![feature(unboxed_closures)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
extern crate self as yeahnah_compiler;
mod error {
    pub struct Error {
        file_index: usize,
        ptr_to: usize,
        error_kind: ErrorKind,
        start_line: usize,
        end_line: usize,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for Error {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field5_finish(
                f,
                "Error file_index ptr_to error_kind start_line end_line",
                &self.file_index,
                &self.ptr_to,
                &self.error_kind,
                &self.start_line,
                &&self.end_line,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for Error {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Error {
                file_index: ::core::clone::Clone::clone(&self.file_index),
                ptr_to: ::core::clone::Clone::clone(&self.ptr_to),
                error_kind: ::core::clone::Clone::clone(&self.error_kind),
                start_line: ::core::clone::Clone::clone(&self.start_line),
                end_line: ::core::clone::Clone::clone(&self.end_line),
            }
        }
    }
    pub enum ErrorKind {
        InvalidString,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for ErrorKind {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::write_str(f, "InvalidString")
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for ErrorKind {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            ErrorKind::InvalidString
        }
    }
}
mod il {}
mod parser {
    use yeahnah_compiler_macros::token_matcher;
    use crate::{error::Error, units::Token};
    pub struct TokenizerState<'a> {
        pub chars: &'a [char],
        pub index: usize,
        pub file_index: usize,
    }
    #[automatically_derived]
    impl<'a> ::core::fmt::Debug for TokenizerState<'a> {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(
                f,
                "TokenizerState chars index file_index",
                &self.chars,
                &self.index,
                &&self.file_index,
            )
        }
    }
    #[automatically_derived]
    impl<'a> ::core::marker::Copy for TokenizerState<'a> {}
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl<'a> ::core::clone::TrivialClone for TokenizerState<'a> {}
    #[automatically_derived]
    impl<'a> ::core::clone::Clone for TokenizerState<'a> {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            let _: ::core::clone::AssertParamIsClone<&'a [char]>;
            let _: ::core::clone::AssertParamIsClone<usize>;
            *self
        }
    }
    fn parse_char(
        TokenizerState { chars, index, file_index }: TokenizerState,
    ) -> Result<usize, Error> {
        ::core::panicking::todo_default_msg()
    }
    fn parse_string(
        TokenizerState { chars, index, file_index }: TokenizerState,
    ) -> Result<usize, Error> {
        ::core::panicking::todo_default_msg()
    }
    fn parse_number(
        TokenizerState { chars, index, file_index }: TokenizerState,
    ) -> Result<usize, Error> {
        ::core::panicking::todo_default_msg()
    }
    pub enum TokenVariant {
        String,
        Char,
        Number,
        Bang,
        Comma,
        Hashtag,
        Astresk,
        QuestionMark,
        Doller,
        At,
        LeftParen,
        RightParen,
        LeftSquare,
        RightSquare,
        LeftBrace,
        RightBrace,
        DoublePipe,
        Pipe,
        ShiftRightAssign,
        ShiftRight,
        GtEqual,
        ShiftLeftAssign,
        ShiftLeft,
        LtEqual,
        Case,
        Const,
        Else,
        For,
        If,
        Impl,
        Mut,
        Struct,
        Typedef,
        Var,
        While,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for TokenVariant {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_c_like_enum_write_str(
                f,
                "String Char Number Bang Comma Hashtag Astresk QuestionMark Doller At LeftParen RightParen LeftSquare RightSquare LeftBrace RightBrace DoublePipe Pipe ShiftRightAssign ShiftRight GtEqual ShiftLeftAssign ShiftLeft LtEqual Case Const Else For If Impl Mut Struct Typedef Var While",
                match self {
                    TokenVariant::String => 0usize,
                    TokenVariant::Char => 7usize,
                    TokenVariant::Number => 12usize,
                    TokenVariant::Bang => 19usize,
                    TokenVariant::Comma => 24usize,
                    TokenVariant::Hashtag => 30usize,
                    TokenVariant::Astresk => 38usize,
                    TokenVariant::QuestionMark => 46usize,
                    TokenVariant::Doller => 59usize,
                    TokenVariant::At => 66usize,
                    TokenVariant::LeftParen => 69usize,
                    TokenVariant::RightParen => 79usize,
                    TokenVariant::LeftSquare => 90usize,
                    TokenVariant::RightSquare => 101usize,
                    TokenVariant::LeftBrace => 113usize,
                    TokenVariant::RightBrace => 123usize,
                    TokenVariant::DoublePipe => 134usize,
                    TokenVariant::Pipe => 145usize,
                    TokenVariant::ShiftRightAssign => 150usize,
                    TokenVariant::ShiftRight => 167usize,
                    TokenVariant::GtEqual => 178usize,
                    TokenVariant::ShiftLeftAssign => 186usize,
                    TokenVariant::ShiftLeft => 202usize,
                    TokenVariant::LtEqual => 212usize,
                    TokenVariant::Case => 220usize,
                    TokenVariant::Const => 225usize,
                    TokenVariant::Else => 231usize,
                    TokenVariant::For => 236usize,
                    TokenVariant::If => 240usize,
                    TokenVariant::Impl => 243usize,
                    TokenVariant::Mut => 248usize,
                    TokenVariant::Struct => 252usize,
                    TokenVariant::Typedef => 259usize,
                    TokenVariant::Var => 267usize,
                    TokenVariant::While => 271usize,
                },
            )
        }
    }
    #[automatically_derived]
    #[doc(hidden)]
    unsafe impl ::core::clone::TrivialClone for TokenVariant {}
    #[automatically_derived]
    impl ::core::clone::Clone for TokenVariant {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            *self
        }
    }
    #[automatically_derived]
    impl ::core::marker::Copy for TokenVariant {}
    fn tokenize(state: TokenizerState) -> Result<(Token<TokenVariant>, usize), Error> {
        let chars = state.chars;
        let index = state.index;
        let file_index = state.file_index;
        match chars[index] {
            '"' => {
                let len = parse_string(state)?;
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::String,
                        range: (index..=index + len).into(),
                    },
                    index + len + 1,
                ))
            }
            '\'' => {
                let len = parse_char(state)?;
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Char,
                        range: (index..=index + len).into(),
                    },
                    index + len + 1,
                ))
            }
            x @ _ if x.is_numeric()
                || ((x == '.' || x == '-') && index + 1 < chars.len()
                    && chars[index + 1].is_numeric()) => {
                let len = parse_number(state)?;
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Number,
                        range: (index..=index + len).into(),
                    },
                    index + len + 1,
                ))
            }
            '!' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Bang,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            ',' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Comma,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '#' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Hashtag,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '*' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Astresk,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '?' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::QuestionMark,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '$' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Doller,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '@' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::At,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '(' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::LeftParen,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            ')' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::RightParen,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '[' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::LeftSquare,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            ']' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::RightSquare,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '{' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::LeftBrace,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '}' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::RightBrace,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '|' if chars[index + 1..].starts_with(&['|']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::DoublePipe,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            '|' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Pipe,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '>' if chars[index + 1..].starts_with(&['>', '=']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::ShiftRightAssign,
                        range: (index..=index + 2usize).into(),
                    },
                    index + 3usize,
                ))
            }
            '>' if chars[index + 1..].starts_with(&['>']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::ShiftRight,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            '>' if chars[index + 1..].starts_with(&['=']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::GtEqual,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            '>' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::RightBrace,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            '<' if chars[index + 1..].starts_with(&['<', '=']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::ShiftLeftAssign,
                        range: (index..=index + 2usize).into(),
                    },
                    index + 3usize,
                ))
            }
            '<' if chars[index + 1..].starts_with(&['<']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::ShiftLeft,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            '<' if chars[index + 1..].starts_with(&['=']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::LtEqual,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            '<' => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::LeftBrace,
                        range: (index..=index + 0usize).into(),
                    },
                    index + 1usize,
                ))
            }
            'c' if chars[index + 1..].starts_with(&['a', 's', 'e']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Case,
                        range: (index..=index + 3usize).into(),
                    },
                    index + 4usize,
                ))
            }
            'c' if chars[index + 1..].starts_with(&['o', 'n', 's', 't']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Const,
                        range: (index..=index + 4usize).into(),
                    },
                    index + 5usize,
                ))
            }
            'e' if chars[index + 1..].starts_with(&['l', 's', 'e']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Else,
                        range: (index..=index + 3usize).into(),
                    },
                    index + 4usize,
                ))
            }
            'f' if chars[index + 1..].starts_with(&['o', 'r']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::For,
                        range: (index..=index + 2usize).into(),
                    },
                    index + 3usize,
                ))
            }
            'i' if chars[index + 1..].starts_with(&['f']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::If,
                        range: (index..=index + 1usize).into(),
                    },
                    index + 2usize,
                ))
            }
            'i' if chars[index + 1..].starts_with(&['m', 'p', 'l']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Impl,
                        range: (index..=index + 3usize).into(),
                    },
                    index + 4usize,
                ))
            }
            'm' if chars[index + 1..].starts_with(&['u', 't']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Mut,
                        range: (index..=index + 2usize).into(),
                    },
                    index + 3usize,
                ))
            }
            's' if chars[index + 1..].starts_with(&['t', 'r', 'u', 'c', 't']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Struct,
                        range: (index..=index + 5usize).into(),
                    },
                    index + 6usize,
                ))
            }
            't' if chars[index + 1..].starts_with(&['y', 'p', 'e', 'd', 'e', 'f']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Typedef,
                        range: (index..=index + 6usize).into(),
                    },
                    index + 7usize,
                ))
            }
            'v' if chars[index + 1..].starts_with(&['a', 'r']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::Var,
                        range: (index..=index + 2usize).into(),
                    },
                    index + 3usize,
                ))
            }
            'w' if chars[index + 1..].starts_with(&['h', 'i', 'l', 'e']) => {
                Ok((
                    ::yeahnah_compiler::units::Token {
                        file_index,
                        variant: TokenVariant::While,
                        range: (index..=index + 4usize).into(),
                    },
                    index + 5usize,
                ))
            }
            _ => ::core::panicking::unreachable_default_msg(),
        }
    }
    #[allow(dead_code)]
    pub fn parse_stream(
        file_index: usize,
        src: String,
    ) -> Result<Vec<Token<TokenVariant>>, Error> {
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
}
mod units {
    use std::{path::PathBuf, range::RangeInclusive};
    pub struct Token<Variant>
    where
        Variant: std::fmt::Debug + Copy + Clone,
    {
        pub file_index: usize,
        pub range: RangeInclusive<usize>,
        pub variant: Variant,
    }
    #[automatically_derived]
    impl<Variant: ::core::fmt::Debug> ::core::fmt::Debug for Token<Variant>
    where
        Variant: std::fmt::Debug + Copy + Clone,
    {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field3_finish(
                f,
                "Token file_index range variant",
                &self.file_index,
                &self.range,
                &&self.variant,
            )
        }
    }
    #[automatically_derived]
    impl<Variant: ::core::clone::Clone> ::core::clone::Clone for Token<Variant>
    where
        Variant: std::fmt::Debug + Copy + Clone,
    {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Token {
                file_index: ::core::clone::Clone::clone(&self.file_index),
                range: ::core::clone::Clone::clone(&self.range),
                variant: ::core::clone::Clone::clone(&self.variant),
            }
        }
    }
    #[automatically_derived]
    impl<Variant: ::core::marker::Copy> ::core::marker::Copy for Token<Variant>
    where
        Variant: std::fmt::Debug + Copy + Clone,
    {}
    pub struct File {
        path: PathBuf,
        contents: String,
    }
    #[automatically_derived]
    impl ::core::fmt::Debug for File {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "File path contents",
                &self.path,
                &&self.contents,
            )
        }
    }
    #[automatically_derived]
    impl ::core::clone::Clone for File {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            File {
                path: ::core::clone::Clone::clone(&self.path),
                contents: ::core::clone::Clone::clone(&self.contents),
            }
        }
    }
    pub struct Module<TokenVariant>
    where
        TokenVariant: std::fmt::Debug + Copy + Clone,
    {
        files: Vec<File>,
        tokens: Vec<Token<TokenVariant>>,
    }
    #[automatically_derived]
    impl<TokenVariant: ::core::fmt::Debug> ::core::fmt::Debug for Module<TokenVariant>
    where
        TokenVariant: std::fmt::Debug + Copy + Clone,
    {
        #[inline]
        #[rustc_trivial_field_reads]
        fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
            ::core::fmt::Formatter::debug_struct_field2_finish(
                f,
                "Module files tokens",
                &self.files,
                &&self.tokens,
            )
        }
    }
    #[automatically_derived]
    impl<TokenVariant: ::core::clone::Clone> ::core::clone::Clone
    for Module<TokenVariant>
    where
        TokenVariant: std::fmt::Debug + Copy + Clone,
    {
        #[inline]
        #[rustc_trivial_field_reads]
        fn clone(&self) -> Self {
            Module {
                files: ::core::clone::Clone::clone(&self.files),
                tokens: ::core::clone::Clone::clone(&self.tokens),
            }
        }
    }
}
fn main() {
    {
        ::std::io::_print(format_args!("Hello, world!\n"));
    };
}
