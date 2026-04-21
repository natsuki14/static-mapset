#[cfg(feature = "std")]
use std::collections::BTreeSet;

pub trait Ordered<'a, T: 'a + PartialOrd> {
	type Iter: Iterator<Item = &'a T>;

	fn ordered_iter(&'a self) -> Self::Iter;
}

#[cfg(feature = "std")]
impl<'a, T: 'a + PartialOrd> Ordered<'a, T> for BTreeSet<T> {
	type Iter = std::collections::btree_set::Iter<'a, T>;

	fn ordered_iter(&'a self) -> Self::Iter {
		self.iter()
	}
}
