use std::cmp::Ordering;
use std::rc:: Rc;
use std::fmt;
use std::hash::{Hash, Hasher};

use typed_ids::SerialU64;
use crate::internable::Internable;
use crate::Interner;

#[derive(Clone)]
pub struct Symbol<T: Iternable + 'static'> {
    //map the symbol to an entry in the table
    id: SerialU64<T>,

    //reference to the table storing the symbol
    lookup: Rc<dyn Resolvable>,
}
fn main() {
    println!("Hello, world!");
}
