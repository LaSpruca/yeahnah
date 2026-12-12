use std::fmt::Debug;

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::{
    Block, Ident, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

enum Case {
    FixedCase {
        from: String,
        from_span: Span,
        to: Ident,
    },
    FunctionCase {
        from: String,
        from_span: Span,
        body: Block,
    },
}

impl Debug for Case {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FixedCase {
                from,
                from_span,
                to,
            } => f
                .debug_struct("FixedCase")
                .field("from", from)
                .field("from_span", from_span)
                .field("to", to)
                .finish(),
            Self::FunctionCase {
                from,
                from_span,
                body: _,
            } => f
                .debug_struct("FunctionCase")
                .field("from", from)
                .field("from_span", from_span)
                .finish(),
        }
    }
}

impl Parse for Case {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let from = input.parse::<LitStr>()?;
        let from_span = from.span();
        let from = from.value();

        if input.parse::<Option<Token![..]>>()?.is_some() {
            input.parse::<Token![=>]>()?;
            let body = input.parse()?;

            Ok(Case::FunctionCase {
                from,
                from_span,
                body,
            })
        } else {
            input.parse::<Token![=>]>()?;
            let to = input.parse()?;

            Ok(Case::FixedCase {
                from,
                from_span,
                to,
            })
        }
    }
}

#[derive(Debug)]
pub struct MatcherArgs {
    cases: Vec<Case>,
}

impl Parse for MatcherArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let cases = input.parse_terminated(Case::parse, Token![,])?;

        return Ok(Self {
            cases: cases.into_pairs().map(|pair| pair.into_value()).collect(),
        });
    }
}

fn generate_match(MatcherArgs { cases }: MatcherArgs) -> TokenStream {
    let cases = format!("{:#?}", cases);
    quote! {
        "#cases";
        todo!("Todo")
    }
}

pub fn token_matcher(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let cases = parse_macro_input!(tokens as MatcherArgs);

    generate_match(cases).into()
}
