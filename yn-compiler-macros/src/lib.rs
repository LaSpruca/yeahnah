mod tokenizer_function;

use proc_macro::TokenStream;

#[proc_macro]
pub fn tokenizer_function(stream: TokenStream) -> TokenStream {
    tokenizer_function::token_matcher(stream)
}
