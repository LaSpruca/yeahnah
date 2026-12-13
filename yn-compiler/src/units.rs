use std::path::PathBuf;
use yn_compiler_lib::tokenizer::Token;

#[derive(Debug, Clone)]
pub struct File {
    path: PathBuf,
    contents: String,
}

#[derive(Debug, Clone)]
pub struct Module<TokenVariant>
where
    TokenVariant: std::fmt::Debug + Copy + Clone,
{
    files: Vec<File>,
    tokens: Vec<Token<TokenVariant>>,
}
