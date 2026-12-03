use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use crate::Interner;
use crate::internable::Internable;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Symbol(u32);

impl Symbol{
}
