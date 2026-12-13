use std::range::RangeInclusive;

#[derive(Debug, Clone, Copy)]
pub struct Token<Variant>
where
    Variant: std::fmt::Debug + Copy + Clone,
{
    pub file_index: usize,
    pub range: RangeInclusive<usize>,
    pub variant: Variant,
}

#[derive(Debug, Copy, Clone)]
pub struct TokenizerState<'a> {
    pub chars: &'a [char],
    pub index: usize,
    pub file_index: usize,
}
