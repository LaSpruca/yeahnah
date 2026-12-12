mod token_matcher;

use proc_macro::TokenStream;

#[proc_macro]
pub fn token_matcher(stream: TokenStream) -> TokenStream {
    token_matcher::token_matcher(stream)
}
