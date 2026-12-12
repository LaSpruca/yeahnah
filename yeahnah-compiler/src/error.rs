#[derive(Debug, Clone)]
pub struct Error {
    file_index: usize,
    ptr_to: usize,
    error_kind: ErrorKind,
    start_line: usize,
    end_line: usize,
}

#[derive(Debug, Clone)]
pub enum ErrorKind {
    InvalidString,
}
