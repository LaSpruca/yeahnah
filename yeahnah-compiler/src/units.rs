use std::{path::PathBuf, range::RangeInclusive};

#[derive(Debug, Clone, Copy)]
pub struct Token<Variant>
where
    Variant: std::fmt::Debug + Copy + Clone,
{
    pub file_index: usize,
    pub range: RangeInclusive<usize>,
    pub variant: Variant,
}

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
