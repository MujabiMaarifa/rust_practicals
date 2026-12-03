use std::cmp::Ordering;
use std::rc:: Rc;
use std::fmt;
use std::hash::{Hash, Hasher};

use typed_ids::SerialU64;
use crate::internable::Internable;
use crate::Interner;

#[derive(Clone, Debug, Copy, Hash, PartialEq, Eq)]
pub struct Symbol<T: Iternable + 'static'> {
    //map the symbol to an entry in the table
    id: SerialU64<T>,

    //reference to the table storing the symbol
    lookup: Rc<dyn Resolvable>,
}
impl<T: Internable + 'static> Symbol<T> {
    pub fn new<R: Resolvable + 'static>(id: SerialU64<T>, lookup: R) -> Self {
        let lookup = Rc::new(lookup);
        Self { id, lookup }
    }

    pub fn id(&self) -> SerialU64<T> {
        self.id
    }

    pub fn erase_type(&self) -> SerialU64<()> {
        let id_unwrapped = self.id.get();
        SerialU64::<()>::try_from(id_unwrapped).unwrap()
    }

    pub fn origin(&self) -> *const (dyn Interner + 'static) {
        self.lookup.addr()
    }

    fn into(&self) -> T {
        let erased = self.erase_type();
        let interned_string = self.lookup.resolve(erased);
        let value = T::try_from(interned_string);
        match value {
            Ok(item) => item,
            Err(_) => panic!("Interned value was not recoverable."),
        }
    }
}

impl<T: Internable + 'static> fmt::Display for Symbol<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let recovered_item: T = self.into();
        let as_string: String = recovered_item.as_ref().to_string();
        write!(f, "{}", as_string)
    }
}

impl<T: Internable + 'static> fmt::Debug for Symbol<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self)
    }
}

impl<T: Internable + 'static> PartialEq for Symbol<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.lookup.addr() == other.lookup.addr()
    }
}

impl<T: Internable + 'static> Eq for Symbol<T> {}

impl<T: Internable + 'static> Hash for Symbol<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl<T: Internable + 'static> Ord for Symbol<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl<T: Internable + 'static> PartialOrd for Symbol<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub trait Resolvable {
    fn resolve(&self, id: SerialU64<()>) -> String;
    fn addr(&self) -> *const (dyn Interner + 'static);
}

#[cfg(test)]
mod tests {
    use static_assertions::assert_obj_safe;

    use super::Resolvable;

    #[test]
    fn resolvable_is_obj_safe() {
        assert_obj_safe!(Resolvable);
    }
}

fn main() {
    println!("Hello, world!");
}
