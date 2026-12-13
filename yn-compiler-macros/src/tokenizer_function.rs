use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{
    Block, Error, Expr, Field, Ident, Lit, LitChar, LitStr, Token, Type, braced, parse::Parse,
    parse_macro_input,
};

#[derive(Clone)]
enum Case {
    FixedCase {
        from: String,
        from_span: Span,
        to: Ident,
    },
    FunctionCase {
        from: String,
        from_span: Span,
        consume_fn: Ident,
        to: Ident,
    },
    IfCase {
        name: Ident,
        if_expr: Expr,
        consume_fn: Ident,
        to: Ident,
    },
    ElseCase {
        name: Option<Ident>,
        body: Block,
    },
}

impl Case {
    fn to_tokens(&self, variant_name: &Ident) -> TokenStream {
        match self {
            Case::FixedCase {
                from,
                from_span,
                to,
            } => {
                let lits: Vec<_> = from.chars().map(|c| LitChar::new(c, *from_span)).collect();
                let Some((first, rest)) = lits.split_first() else {
                    return quote_spanned! {*from_span => _ => compile_error!("Pattern length can't be zero"), };
                };
                let len = lits.len();
                let guard = (!rest.is_empty())
                    .then(|| quote! { if chars[index + 1..].starts_with(&[#(#rest),*]) });
                let offset = rest.len();

                quote! {
                    #first #guard => Ok((
                        ::yn_compiler_lib::tokenizer::Token {
                            file_index,
                            variant: #variant_name::#to,
                            range: (index..=index + #offset).into(),
                        },
                        index + #len,
                    )),
                }
            }
            Case::FunctionCase {
                from,
                from_span,
                consume_fn,
                to,
            } => {
                let Some(ch) = from.chars().next() else {
                    return quote_spanned! { *from_span => _ => compile_error!("Pattern must be longer than one character"), };
                };
                let tk = Lit::Char(LitChar::new(ch, *from_span));

                quote! {
                    #tk => {
                        let len = #consume_fn(state)?;
                        Ok((::yn_compiler_lib::tokenizer::Token {
                            file_index,
                            variant: #variant_name::#to,
                            range: (index..=index + len).into()
                        }, index + len + 1))
                    }
                }
            }
            Case::IfCase {
                name,
                if_expr,
                consume_fn,
                to,
            } => {
                quote! {
                    #name @ _ if #if_expr => {
                        let len = #consume_fn(state)?;
                        Ok((::yn_compiler_lib::tokenizer::Token {
                            file_index,
                            variant: #variant_name::#to,
                            range: (index..=index + len).into()
                        }, index + len + 1))
                    }
                }
            }
            Case::ElseCase { name, body } => {
                if let Some(name) = name {
                    quote! {
                        #name @ _ => #body
                    }
                } else {
                    quote! {
                        _ => #body
                    }
                }
            }
        }
    }
}

impl Parse for Case {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.parse::<Option<Token![if]>>()?.is_some() {
            let name = input.parse()?;
            input.parse::<Token![where]>()?;
            let if_expr = input.parse()?;
            input.parse::<Token![=>]>()?;
            let consume_fn = input.parse()?;
            input.parse::<Token![as]>()?;
            let to = input.parse()?;

            return Ok(Case::IfCase {
                name,
                if_expr,
                consume_fn,
                to,
            });
        }

        if input.parse::<Option<Token![else]>>()?.is_some() {
            let name = input.parse()?;
            input.parse::<Token![=>]>()?;
            let body = input.parse()?;

            return Ok(Case::ElseCase { name, body });
        }

        let from = input.parse::<LitStr>()?;
        let from_span = from.span();
        let from = from.value();

        if input.parse::<Option<Token![..]>>()?.is_some() {
            input.parse::<Token![=>]>()?;
            let consume_fn = input.parse()?;
            input.parse::<Token![as]>()?;
            let to = input.parse()?;

            Ok(Case::FunctionCase {
                from,
                from_span,
                consume_fn,
                to,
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

pub struct MatcherArgs {
    name: Ident,
    fn_name: Ident,
    cases: Vec<Case>,
    error: Ident,
}

impl Parse for MatcherArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;
        let fn_name = input.parse()?;
        let options_brace;
        let mut error = None;
        braced!(options_brace in input);
        let options = options_brace.parse_terminated(Field::parse_named, Token![,])?;
        for field in options.into_iter() {
            if let Some(ident) = field.ident {
                if ident == "err" {
                    if let Type::Path(tp) = field.ty {
                        error = tp.path.get_ident().cloned();
                    } else {
                        return Err(Error::new(
                            options_brace.span(),
                            "`err` field must be an identifier",
                        ));
                    }
                }
            }
        }

        let Some(error) = error else {
            return Err(Error::new(options_brace.span(), "Missing `err` field"));
        };

        input.parse::<Token![=>]>()?;
        let braced_cases;
        braced!(braced_cases in input);

        let cases = braced_cases.parse_terminated(Case::parse, Token![,])?;

        return Ok(Self {
            name,
            fn_name,
            cases: cases.into_pairs().map(|pair| pair.into_value()).collect(),
            error,
        });
    }
}

fn generate_match(
    MatcherArgs {
        name,
        fn_name,
        cases,
        error,
    }: MatcherArgs,
) -> TokenStream {
    let match_body = cases.iter().map(|x| x.to_tokens(&name));
    let mut seen = HashSet::new();
    let variants: Vec<_> = cases
        .iter()
        .filter_map(|c| match c {
            Case::IfCase { to, .. }
            | Case::FixedCase { to, .. }
            | Case::FunctionCase { to, .. } => Some(to),
            Case::ElseCase { .. } => None,
        })
        .filter(|to| seen.insert(to.to_string()))
        .collect();

    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum #name {
            #(#variants),*
        }

        fn #fn_name(state: ::yn_compiler_lib::tokenizer::TokenizerState) -> Result<(::yn_compiler_lib::tokenizer::Token<#name>, usize), #error> {
            let chars = state.chars;
            let index = state.index;
            let file_index = state.file_index;

            match chars[index] {
                #(#match_body)*
            }
        }
    }
}

pub fn token_matcher(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let args = parse_macro_input!(tokens as MatcherArgs);

    generate_match(args).into()
}
