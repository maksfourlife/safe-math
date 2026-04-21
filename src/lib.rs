#![no_std]

pub use num_traits;
pub use safe_math_macros::safe_math;

#[derive(Debug)]
pub struct SafeMathError {
    pub op: CheckedOp,
    pub repr: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug)]
pub enum CheckedOp {
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    CheckedDiv,
}

impl core::fmt::Display for CheckedOp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            CheckedOp::CheckedAdd => "+",
            CheckedOp::CheckedSub => "-",
            CheckedOp::CheckedMul => "*",
            CheckedOp::CheckedDiv => "/",
        })
    }
}

impl core::fmt::Display for SafeMathError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "safe math error: operation `{}` overflowed on `{}` at {}:{}:{}",
            self.op, self.repr, self.file, self.line, self.column
        )
    }
}

impl core::error::Error for SafeMathError {}
