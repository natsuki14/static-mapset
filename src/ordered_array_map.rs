use core::{
	array,
	borrow::Borrow,
	iter::FusedIterator,
	ops::{Bound, Index, RangeBounds}
};

use crate::internal::ordered_map::{self as internal, order};

/// An iterator over the entries of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`iter`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`iter`]: OrderedArrayMap::iter
pub type Iter<'a, K, V> = internal::Iter<'a, K, V>;

/// An iterator over the keys of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`keys`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`keys`]: OrderedArrayMap::keys
pub type Keys<'a, K, V> = internal::Keys<'a, K, V>;

/// An iterator over a sub-range of entries in a `OrderedArrayMap`.
///
/// This `struct` is created by the [`range`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`range`]: OrderedArrayMap::range
pub type Range<'a, K, V> = internal::Iter<'a, K, V>;

/// An iterator over the values of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`values`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`values`]: OrderedArrayMap::values
pub type Values<'a, K, V> = internal::Values<'a, K, V>;

/// A cursor over a `OrderedArrayMap`.
///
/// A `Cursor` is like an iterator, except that it can freely seek back-and-forth.
///
/// Cursors always point to a gap between two elements in the map, and can
/// operate on the two immediately adjacent elements.
///
/// A `Cursor` is created with the [`OrderedArrayMap::lower_bound`] and [`OrderedArrayMap::upper_bound`] methods.
pub type Cursor<'a, K, V> = internal::Cursor<'a, K, V>;

/// A mutable iterator over the entries of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`iter_mut`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`iter_mut`]: OrderedArrayMap::iter_mut
pub type IterMut<'a, K, V> = internal::IterMut<'a, K, V>;

/// A mutable iterator over a sub-range of entries in a `OrderedArrayMap`.
///
/// This `struct` is created by the [`range_mut`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`range_mut`]: OrderedArrayMap::range_mut
pub type RangeMut<'a, K, V> = internal::IterMut<'a, K, V>;

/// A mutable iterator over the values of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`values_mut`] method on [`OrderedArrayMap`]. See its
/// documentation for more.
///
/// [`values_mut`]: OrderedArrayMap::values_mut
pub type ValuesMut<'a, K, V> = internal::ValuesMut<'a, K, V>;

/// A cursor over a `OrderedArrayMap` with editing operations.
///
/// A `Cursor` is like an iterator, except that it can freely seek back-and-forth, and can
/// safely mutate the map during iteration. This is because the lifetime of its yielded
/// references is tied to its own lifetime, instead of just the underlying map. This means
/// cursors cannot yield multiple elements at once.
///
/// Cursors always point to a gap between two elements in the map, and can
/// operate on the two immediately adjacent elements.
///
/// A `CursorMut` is created with the [`OrderedArrayMap::lower_bound_mut`] and [`OrderedArrayMap::upper_bound_mut`]
/// methods.
pub type CursorMut<'a, K, V> = internal::CursorMut<'a, K, V>;

#[derive(Debug, Clone)]
/// An owning iterator over the entries of a `OrderedArrayMap`, sorted by key.
///
/// This `struct` is created by the [`into_iter`] method on [`OrderedArrayMap`]
/// (provided by the [`IntoIterator`] trait). See its documentation for more.
///
/// [`into_iter`]: IntoIterator::into_iter
pub struct IntoIter<K, V, const S: usize>(array::IntoIter<(K, V), S>);

impl<K, V, const S: usize> Iterator for IntoIter<K, V, S> {
	type Item = (K, V);

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next()
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.0.size_hint()
	}
}

impl<K, V, const S: usize> DoubleEndedIterator for IntoIter<K, V, S> {
	fn next_back(&mut self) -> Option<Self::Item> {
		self.0.next_back()
	}
}

impl<K, V, const S: usize> ExactSizeIterator for IntoIter<K, V, S> {}
impl<K, V, const S: usize> FusedIterator for IntoIter<K, V, S> {}

#[derive(Debug, Clone)]
/// An owning iterator over the keys of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`into_keys`] method on [`OrderedArrayMap`].
/// See its documentation for more.
///
/// [`into_keys`]: OrderedArrayMap::into_keys
pub struct IntoKeys<K, V, const S: usize>(IntoIter<K, V, S>);

impl<K, V, const S: usize> IntoKeys<K, V, S> {
	/// Creates a new owning iterator over keys.
	///
	/// # Complexity
	///
	/// Constant.
	pub fn new(iter: IntoIter<K, V, S>) -> Self {
		IntoKeys(iter)
	}
}

impl<K, V, const S: usize> Iterator for IntoKeys<K, V, S> {
	type Item = K;

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next().map(|(k, _)| k)
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.0.size_hint()
	}
}

impl<K, V, const S: usize> DoubleEndedIterator for IntoKeys<K, V, S> {
	fn next_back(&mut self) -> Option<Self::Item> {
		self.0.next_back().map(|(k, _)| k)
	}
}

impl<K, V, const S: usize> ExactSizeIterator for IntoKeys<K, V, S> {}
impl<K, V, const S: usize> FusedIterator for IntoKeys<K, V, S> {}

#[derive(Debug, Clone)]
/// An owning iterator over the values of a `OrderedArrayMap`.
///
/// This `struct` is created by the [`into_values`] method on [`OrderedArrayMap`].
/// See its documentation for more.
///
/// [`into_values`]: OrderedArrayMap::into_values
pub struct IntoValues<K, V, const S: usize>(IntoIter<K, V, S>);

impl<K, V, const S: usize> Iterator for IntoValues<K, V, S> {
	type Item = V;

	fn next(&mut self) -> Option<Self::Item> {
		self.0.next().map(|(_, v)| v)
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.0.size_hint()
	}
}

impl<K, V, const S: usize> DoubleEndedIterator for IntoValues<K, V, S> {
	fn next_back(&mut self) -> Option<Self::Item> {
		self.0.next_back().map(|(_, v)| v)
	}
}

impl<K, V, const S: usize> ExactSizeIterator for IntoValues<K, V, S> {}
impl<K, V, const S: usize> FusedIterator for IntoValues<K, V, S> {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
/// An ordered map based on an ordered array.
/// This structures provides a subset of the methods offered by the standard library's
/// `BTreeMap`.
///
/// # Examples
///
/// ```
/// use static_mapset::OrderedArrayMap;
///
/// let movie_reviews = OrderedArrayMap::new([
///     ("Office Space", "Deals with real issues in the workplace."),
///     ("Pulp Fiction", "Masterpiece."),
///     ("The Godfather", "Very enjoyable."),
///     ("The Blues Brothers", "Eye lyked it a lot.")
/// ]);
///
/// // check for a specific one.
/// if !movie_reviews.contains_key("Les Misérables") {
///     println!("We've got {} reviews, but Les Misérables ain't one.",
///              movie_reviews.len());
/// }
///
/// // look up the values associated with some keys.
/// let to_find = ["Up!", "Office Space"];
/// for movie in &to_find {
///     match movie_reviews.get(movie) {
///        Some(review) => println!("{movie}: {review}"),
///        None => println!("{movie} is unreviewed.")
///     }
/// }
///
/// // Look up the value for a key (will panic if the key is not found).
/// println!("Movie review: {}", movie_reviews[&"Office Space"]);
///
/// // iterate over everything.
/// for (movie, review) in &movie_reviews {
///     println!("{movie}: \"{review}\"");
/// }
/// ```
pub struct OrderedArrayMap<K, V, const S: usize> {
	inner: [(K, V); S],
	len: usize
}

impl<K, V, const S: usize> OrderedArrayMap<K, V, S> {
	/// Sorts the array and creates an `OrderedArrayMap`.
	/// Duplicate keys are removed, keeping the last occurrence.
	///
	/// # Complexity
	///
	/// Linearithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(2, "b"), (1, "a"), (2, "c")]);
	/// assert_eq!(map.first_key_value(), Some((&1, &"a")));
	/// assert_eq!(map.get(&2), Some(&"c"));
	/// ```
	pub fn new(mut items: [(K, V); S]) -> Self
	where
		K: Ord
	{
		let len = order(&mut items);
		OrderedArrayMap { inner: items, len }
	}

	/// Creates an `OrderedArrayMap` from an owned array without sorting.
	///
	/// The array must be sorted in ascending order with no duplicate keys.
	///
	/// # Complexity
	///
	/// Constant.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// static MAP: OrderedArrayMap<i32, &str, 2> = OrderedArrayMap::new_unchecked([(1, "a"), (2, "b")]);
	/// assert_eq!(MAP.get(&2), Some(&"b"));
	///
	/// // Incorrect key order or duplicates cause undefined behavior:
	/// // let map = OrderedArrayMap::new_unchecked([(2, "a"), (1, "b")]);
	/// // let map = OrderedArrayMap::new_unchecked([(1, "a"), (1, "b")]);
	/// ```
	pub const fn new_unchecked(ordered_items: [(K, V); S]) -> Self {
		OrderedArrayMap {
			inner: ordered_items,
			len: S
		}
	}

	/// Returns `true` if the map is ordered correctly.
	///
	/// # Complexity
	///
	/// Linear in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new_unchecked([(1, "a"), (2, "b"), (3, "b")]);
	/// assert!(map.is_valid());
	///
	/// let map = OrderedArrayMap::new_unchecked([(1, "a"), (2, "b"), (2, "c")]);
	/// assert!(!map.is_valid());
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b"), (f64::NAN, "c")]);
	/// assert!(!map.is_valid());
	/// ```
	pub fn is_valid(&self) -> bool
	where
		K: PartialOrd
	{
		internal::is_valid(&self.inner[..self.len])
	}

	/// Returns `true` if the map contains a value for the specified key.
	///
	/// The key may be any borrowed form of the map's key type, but the ordering
	/// on the borrowed form *must* match the ordering on the key type.
	/// If equal keys are present, this returns `true` if any matching key exists.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(1, "a")]);
	/// assert_eq!(map.contains_key(&1), true);
	/// assert_eq!(map.contains_key(&2), false);
	///
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so key lookups by NaN never match.
	/// assert_eq!(map.contains_key(&f64::NAN), false);
	/// ```
	pub fn contains_key<Q>(&self, key: &Q) -> bool
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::contains_key(&self.inner[..self.len], key)
	}

	/// Returns the first key-value pair in the map.
	/// The key in this pair is the minimum key in the map.
	///
	/// # Complexity
	///
	/// Constant.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map: OrderedArrayMap<i32, &str, 0> = OrderedArrayMap::new([]);
	/// assert_eq!(map.first_key_value(), None);
	///
	/// let map = OrderedArrayMap::new([(1, "b"), (2, "a")]);
	/// assert_eq!(map.first_key_value(), Some((&1, &"b")));
	/// ```
	pub fn first_key_value(&self) -> Option<(&K, &V)> {
		internal::first_key_value(&self.inner[..self.len])
	}

	/// Returns a reference to the value corresponding to the key.
	///
	/// The key may be any borrowed form of the map's key type, but the ordering
	/// on the borrowed form *must* match the ordering on the key type.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(1, "a")]);
	/// assert_eq!(map.get(&1), Some(&"a"));
	/// assert_eq!(map.get(&2), None);
	///
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so key lookups by NaN never match.
	/// assert_eq!(map.get(&f64::NAN), None);
	/// ```
	pub fn get<Q>(&self, key: &Q) -> Option<&V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::get(&self.inner[..self.len], key)
	}

	/// Returns the key-value pair corresponding to the supplied key.
	///
	/// The supplied key may be any borrowed form of the map's key type, but the ordering
	/// on the borrowed form *must* match the ordering on the key type.
	/// If equal keys are present, the first matching entry in key order is returned.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use std::cmp::Ordering;
	/// use static_mapset::OrderedArrayMap;
	///
	/// #[derive(Clone, Copy, Debug)]
	/// struct S {
	///     id: u32,
	/// #   #[allow(unused)] // prevents a "field `name` is never read" error
	///     name: &'static str, // ignored by equality and ordering operations
	/// }
	///
	/// impl PartialEq for S {
	///     fn eq(&self, other: &S) -> bool {
	///         self.id == other.id
	///     }
	/// }
	///
	/// impl Eq for S {}
	///
	/// impl PartialOrd for S {
	///     fn partial_cmp(&self, other: &S) -> Option<Ordering> {
	///         self.id.partial_cmp(&other.id)
	///     }
	/// }
	///
	/// impl Ord for S {
	///     fn cmp(&self, other: &S) -> Ordering {
	///         self.id.cmp(&other.id)
	///     }
	/// }
	///
	/// let j_a = S { id: 1, name: "Jessica" };
	/// let j_b = S { id: 1, name: "Jess" };
	/// let p = S { id: 2, name: "Paul" };
	/// assert_eq!(j_a, j_b);
	///
	/// let map = OrderedArrayMap::new([(j_a, "Paris")]);
	/// assert_eq!(map.get_key_value(&j_a), Some((&j_a, &"Paris")));
	/// assert_eq!(map.get_key_value(&j_b), Some((&j_a, &"Paris"))); // the notable case
	/// assert_eq!(map.get_key_value(&p), None);
	///
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so key lookups by NaN never match.
	/// assert_eq!(map.get_key_value(&f64::NAN), None);
	/// ```
	pub fn get_key_value<Q>(&self, key: &Q) -> Option<(&K, &V)>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::get_key_value(&self.inner[..self.len], key)
	}

	/// Returns `true` if the map contains no elements.
	///
	/// # Complexity
	///
	/// Constant.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let mut a: OrderedArrayMap<i32, &str, 0> = OrderedArrayMap::new([]);
	/// assert!(a.is_empty());
	/// let a = OrderedArrayMap::new([(1, "a")]);
	/// assert!(!a.is_empty());
	/// ```
	pub const fn is_empty(&self) -> bool {
		self.len == 0
	}

	/// Gets an iterator over the entries of the map, sorted by key.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(2, "b"), (1, "a")]);
	///
	/// let (first_key, first_value) = map.iter().next().unwrap();
	/// assert_eq!((*first_key, *first_value), (1, "a"));
	/// ```
	pub fn iter(&self) -> Iter<'_, K, V> {
		internal::iter(&self.inner[..self.len])
	}

	/// Gets an iterator over the keys of the map, in sorted order.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(2, "b"), (1, "a")]);
	///
	/// let keys: Vec<_> = map.keys().cloned().collect();
	/// assert_eq!(keys, [1, 2]);
	/// ```
	pub fn keys(&self) -> Keys<'_, K, V> {
		internal::keys(&self.inner[..self.len])
	}

	/// Returns the last key-value pair in the map.
	/// The key in this pair is the maximum key in the map.
	///
	/// # Complexity
	///
	/// Constant.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(2, "a"), (1, "b")]);
	/// assert_eq!(map.last_key_value(), Some((&2, &"a")));
	/// ```
	pub fn last_key_value(&self) -> Option<(&K, &V)> {
		internal::last_key_value(&self.inner[..self.len])
	}

	/// Returns the number of elements in the map.
	///
	/// # Complexity
	///
	/// Constant.
	pub const fn len(&self) -> usize {
		self.len
	}

	/// Returns a [`Cursor`] pointing at the gap before the smallest key
	/// greater than the given bound.
	///
	/// Passing `Bound::Included(x)` will return a cursor pointing to the
	/// gap before the smallest key greater than or equal to `x`.
	///
	/// Passing `Bound::Excluded(x)` will return a cursor pointing to the
	/// gap before the smallest key greater than `x`.
	///
	/// Passing `Bound::Unbounded` will return a cursor pointing to the
	/// gap before the smallest key in the map.
	/// With equal keys, `Included` points before the first equal key and `Excluded` points after the last equal key.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	/// use std::ops::Bound;
	///
	/// let map = OrderedArrayMap::from([
	///     (1, "a"),
	///     (2, "b"),
	///     (3, "c"),
	///     (4, "d"),
	/// ]);
	///
	/// let cursor = map.lower_bound(Bound::Included(&2));
	/// assert_eq!(cursor.peek_prev(), Some((&1, &"a")));
	/// assert_eq!(cursor.peek_next(), Some((&2, &"b")));
	///
	/// let cursor = map.lower_bound(Bound::Excluded(&2));
	/// assert_eq!(cursor.peek_prev(), Some((&2, &"b")));
	/// assert_eq!(cursor.peek_next(), Some((&3, &"c")));
	///
	/// let cursor = map.lower_bound(Bound::Unbounded);
	/// assert_eq!(cursor.peek_prev(), None);
	/// assert_eq!(cursor.peek_next(), Some((&1, &"a")));
	///
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so the cursor points to the gap after the last key.
	/// let cursor = map.lower_bound(Bound::Included(&f64::NAN));
	/// assert_eq!(cursor.peek_prev(), Some((&2.0, &"b")));
	/// ```
	pub fn lower_bound<Q>(&self, bound: Bound<&Q>) -> Cursor<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::lower_bound(&self.inner[..self.len], bound)
	}

	/// Constructs a double-ended iterator over a sub-range of elements in the map.
	/// The simplest way is to use the range syntax `min..max`, thus `range(min..max)` will
	/// yield elements from min (inclusive) to max (exclusive).
	/// The range may also be entered as `(Bound<T>, Bound<T>)`, so for example
	/// `range((Excluded(4), Included(10)))` will yield a left-exclusive, right-inclusive
	/// range from 4 to 10.
	///
	/// # Panics
	///
	/// Panics if range `start > end`.
	/// Panics if range `start == end` and both bounds are `Excluded`.
	/// Panics if `start` (or `end`() is incomparable and `end` (or `start`) is bounded.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	/// use std::ops::Bound::Included;
	///
	/// let map = OrderedArrayMap::new([
	///     (3, "a"),
	///     (5, "b"),
	///     (8, "c")
	/// ]);
	/// for (&key, &value) in map.range((Included(&4), Included(&8))) {
	///     println!("{key}: {value}");
	/// }
	/// assert_eq!(Some((&5, &"b")), map.range(4..).next());
	/// ```
	pub fn range<Q, R>(&self, range: R) -> Range<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized,
		R: RangeBounds<Q>
	{
		internal::range(&self.inner[..self.len], range)
	}

	/// Returns a [`Cursor`] pointing at the gap after the greatest key
	/// smaller than the given bound.
	///
	/// Passing `Bound::Included(x)` will return a cursor pointing to the
	/// gap after the greatest key smaller than or equal to `x`.
	///
	/// Passing `Bound::Excluded(x)` will return a cursor pointing to the
	/// gap after the greatest key smaller than `x`.
	///
	/// Passing `Bound::Unbounded` will return a cursor pointing to the
	/// gap after the greatest key in the map.
	/// With equal keys, `Excluded` points before the first equal key and `Included` points after the last equal key.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	///
	/// use static_mapset::OrderedArrayMap;
	/// use std::ops::Bound;
	///
	/// let map = OrderedArrayMap::from([
	///     (1, "a"),
	///     (2, "b"),
	///     (3, "c"),
	///     (4, "d"),
	/// ]);
	///
	/// let cursor = map.upper_bound(Bound::Included(&3));
	/// assert_eq!(cursor.peek_prev(), Some((&3, &"c")));
	/// assert_eq!(cursor.peek_next(), Some((&4, &"d")));
	///
	/// let cursor = map.upper_bound(Bound::Excluded(&3));
	/// assert_eq!(cursor.peek_prev(), Some((&2, &"b")));
	/// assert_eq!(cursor.peek_next(), Some((&3, &"c")));
	///
	/// let cursor = map.upper_bound(Bound::Unbounded);
	/// assert_eq!(cursor.peek_prev(), Some((&4, &"d")));
	/// assert_eq!(cursor.peek_next(), None);
	///
	/// let map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so the cursor points to the gap after the last key.
	/// let cursor = map.upper_bound(Bound::Included(&f64::NAN));
	/// assert_eq!(cursor.peek_prev(), Some((&2.0, &"b")));
	/// ```
	pub fn upper_bound<Q>(&self, bound: Bound<&Q>) -> Cursor<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::upper_bound(&self.inner[..self.len], bound)
	}

	/// Gets an iterator over the values of the map, in order by key.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let map = OrderedArrayMap::new([(2, "b"), (1, "a")]);
	///
	/// let values: Vec<_> = map.values().cloned().collect();
	/// assert_eq!(values, ["a", "b"]);
	/// ```
	pub fn values(&self) -> Values<'_, K, V> {
		internal::values(&self.inner[..self.len])
	}

	/// Returns a mutable reference to the value corresponding to the key.
	///
	/// The key may be any borrowed form of the map's key type, but the ordering
	/// on the borrowed form *must* match the ordering on the key type.
	/// If equal keys are present, the first matching entry in key order is returned.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let mut map = OrderedArrayMap::new([(1, "a")]);
	/// assert_eq!(map.get_mut(&1), Some(&mut "a"));
	/// assert_eq!(map.get_mut(&2), None);
	///
	/// let mut map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so key lookups by NaN never match.
	/// assert_eq!(map.get_mut(&f64::NAN), None);
	/// ```
	pub fn get_mut<'a, Q>(&'a mut self, key: &Q) -> Option<&'a mut V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::get_mut(&mut self.inner[..self.len], key)
	}

	/// Gets a mutable iterator over the entries of the map, sorted by key.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let mut map = OrderedArrayMap::from([
	///    ("a", 1),
	///    ("b", 2),
	///    ("c", 3),
	/// ]);
	///
	/// // add 10 to the value if the key isn't "a"
	/// for (key, value) in map.iter_mut() {
	///     if key != &"a" {
	///         *value += 10;
	///     }
	/// }
	///
	/// let values: Vec<_> = map.values().cloned().collect();
	/// assert_eq!(values, [1, 12, 13]);
	/// ```
	pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
		internal::iter_mut(&mut self.inner[..self.len])
	}

	/// Returns a [`CursorMut`] pointing at the gap before the smallest key
	/// greater than the given bound.
	///
	/// Passing `Bound::Included(x)` will return a cursor pointing to the
	/// gap before the smallest key greater than or equal to `x`.
	///
	/// Passing `Bound::Excluded(x)` will return a cursor pointing to the
	/// gap before the smallest key greater than `x`.
	///
	/// Passing `Bound::Unbounded` will return a cursor pointing to the
	/// gap before the smallest key in the map.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	/// use std::ops::Bound;
	///
	/// let mut map = OrderedArrayMap::from([
	///     (1, "a"),
	///     (2, "b"),
	///     (3, "c"),
	///     (4, "d"),
	/// ]);
	///
	/// let mut cursor = map.lower_bound_mut(Bound::Included(&2));
	/// assert_eq!(cursor.peek_prev(), Some((&1, &mut "a")));
	/// assert_eq!(cursor.peek_next(), Some((&2, &mut "b")));
	///
	/// let mut cursor = map.lower_bound_mut(Bound::Excluded(&2));
	/// assert_eq!(cursor.peek_prev(), Some((&2, &mut "b")));
	/// assert_eq!(cursor.peek_next(), Some((&3, &mut "c")));
	///
	/// let mut cursor = map.lower_bound_mut(Bound::Unbounded);
	/// assert_eq!(cursor.peek_prev(), None);
	/// assert_eq!(cursor.peek_next(), Some((&1, &mut "a")));
	///
	/// let mut map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so the cursor points to the gap after the last key.
	/// let mut cursor = map.lower_bound_mut(Bound::Included(&f64::NAN));
	/// assert_eq!(cursor.peek_prev(), Some((&2.0, &mut "b")));
	/// ```
	pub fn lower_bound_mut<Q>(&mut self, bound: Bound<&Q>) -> CursorMut<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::lower_bound_mut(&mut self.inner[..self.len], bound)
	}

	/// Constructs a mutable double-ended iterator over a sub-range of elements in the map.
	/// The simplest way is to use the range syntax `min..max`, thus `range(min..max)` will
	/// yield elements from min (inclusive) to max (exclusive).
	/// The range may also be entered as `(Bound<T>, Bound<T>)`, so for example
	/// `range((Excluded(4), Included(10)))` will yield a left-exclusive, right-inclusive
	/// range from 4 to 10.
	///
	/// # Panics
	///
	/// Panics if range `start > end`.
	/// Panics if range `start == end` and both bounds are `Excluded`.
	/// Panics if `start` (or `end`() is incomparable and `end` (or `start`) is bounded.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let mut map = OrderedArrayMap::new([
	///     ("Alice", 0),
	///     ("Bob", 0),
	///     ("Carol", 0),
	///     ("Cheryl", 0)
	/// ]);
	/// for (_, balance) in map.range_mut("B".."Cheryl") {
	///     *balance += 100;
	/// }
	/// for (name, balance) in &map {
	///     println!("{name} => {balance}");
	/// }
	/// ```
	pub fn range_mut<Q, R>(&mut self, range: R) -> RangeMut<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized,
		R: RangeBounds<Q>
	{
		internal::range_mut(&mut self.inner[..self.len], range)
	}

	/// Returns a [`CursorMut`] pointing at the gap after the greatest key
	/// smaller than the given bound.
	///
	/// Passing `Bound::Included(x)` will return a cursor pointing to the
	/// gap after the greatest key smaller than or equal to `x`.
	///
	/// Passing `Bound::Excluded(x)` will return a cursor pointing to the
	/// gap after the greatest key smaller than `x`.
	///
	/// Passing `Bound::Unbounded` will return a cursor pointing to the
	/// gap after the greatest key in the map.
	///
	/// # Complexity
	///
	/// Logarithmic in `self.len()`.
	///
	/// # Examples
	///
	/// ```
	///
	/// use static_mapset::OrderedArrayMap;
	/// use std::ops::Bound;
	///
	/// let mut map = OrderedArrayMap::from([
	///     (1, "a"),
	///     (2, "b"),
	///     (3, "c"),
	///     (4, "d"),
	/// ]);
	///
	/// let mut cursor = map.upper_bound_mut(Bound::Included(&3));
	/// assert_eq!(cursor.peek_prev(), Some((&3, &mut "c")));
	/// assert_eq!(cursor.peek_next(), Some((&4, &mut "d")));
	///
	/// let mut cursor = map.upper_bound_mut(Bound::Excluded(&3));
	/// assert_eq!(cursor.peek_prev(), Some((&2, &mut "b")));
	/// assert_eq!(cursor.peek_next(), Some((&3, &mut "c")));
	///
	/// let mut cursor = map.upper_bound_mut(Bound::Unbounded);
	/// assert_eq!(cursor.peek_prev(), Some((&4, &mut "d")));
	/// assert_eq!(cursor.peek_next(), None);
	///
	/// let mut map = OrderedArrayMap::new_unchecked([(1.0, "a"), (2.0, "b")]);
	/// // f64::NAN is incomparable, so the cursor points to the gap after the last key.
	/// let mut cursor = map.upper_bound_mut(Bound::Included(&f64::NAN));
	/// assert_eq!(cursor.peek_prev(), Some((&2.0, &mut "b")));
	/// ```
	pub fn upper_bound_mut<Q>(&mut self, bound: Bound<&Q>) -> CursorMut<'_, K, V>
	where
		K: Borrow<Q>,
		Q: PartialOrd + ?Sized
	{
		internal::upper_bound_mut(&mut self.inner[..self.len], bound)
	}

	/// Gets a mutable iterator over the values of the map, in order by key.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let mut a = OrderedArrayMap::new([
	///     (1, String::from("hello")),
	///     (2, String::from("goodbye"))
	/// ]);
	///
	/// for value in a.values_mut() {
	///     value.push_str("!");
	/// }
	///
	/// let values: Vec<String> = a.values().cloned().collect();
	/// assert_eq!(values, [String::from("hello!"),
	///                     String::from("goodbye!")]);
	/// ```
	pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
		internal::values_mut(&mut self.inner[..self.len])
	}

	/// Creates a consuming iterator visiting all the keys, in sorted order.
	/// The map cannot be used after calling this.
	/// The iterator element type is `K`.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let a = OrderedArrayMap::new([(2, "b"), (1, "a")]);
	///
	/// let keys: Vec<i32> = a.into_keys().collect();
	/// assert_eq!(keys, [1, 2]);
	/// ```
	pub fn into_keys(self) -> IntoKeys<K, V, S> {
		IntoKeys(self.into_iter())
	}

	/// Creates a consuming iterator visiting all the values, in order by key.
	/// The map cannot be used after calling this.
	/// The iterator element type is `V`.
	///
	/// # Complexity
	///
	/// Linear in `self.len()` to iterate all elements.
	///
	/// # Examples
	///
	/// ```
	/// use static_mapset::OrderedArrayMap;
	///
	/// let a = OrderedArrayMap::new([(1, "hello"), (2, "goodbye")]);
	///
	/// let values: Vec<&str> = a.into_values().collect();
	/// assert_eq!(values, ["hello", "goodbye"]);
	/// ```
	pub fn into_values(self) -> IntoValues<K, V, S> {
		IntoValues(self.into_iter())
	}
}

impl<K, V, const S: usize> From<[(K, V); S]> for OrderedArrayMap<K, V, S>
where
	K: Ord
{
	fn from(value: [(K, V); S]) -> Self {
		OrderedArrayMap::new(value)
	}
}

impl<K, V, Q, const S: usize> Index<&Q> for OrderedArrayMap<K, V, S>
where
	K: Borrow<Q>,
	Q: PartialOrd
{
	type Output = V;

	fn index(&self, key: &Q) -> &Self::Output {
		self.get(key).expect("no entry found for key")
	}
}

impl<K, V, const S: usize> IntoIterator for OrderedArrayMap<K, V, S> {
	type Item = (K, V);
	type IntoIter = IntoIter<K, V, S>;

	fn into_iter(self) -> Self::IntoIter {
		let to_back = self.inner.len() - self.len;
		let mut inner = self.inner.into_iter();
		if to_back > 0 {
			inner.nth_back(to_back - 1);
		}
		IntoIter(inner)
	}
}

impl<'a, K, V, const S: usize> IntoIterator for &'a OrderedArrayMap<K, V, S> {
	type Item = (&'a K, &'a V);
	type IntoIter = Iter<'a, K, V>;

	fn into_iter(self) -> Self::IntoIter {
		self.iter()
	}
}

impl<'a, K, V, const S: usize> IntoIterator for &'a mut OrderedArrayMap<K, V, S> {
	type Item = (&'a K, &'a mut V);
	type IntoIter = IterMut<'a, K, V>;

	fn into_iter(self) -> Self::IntoIter {
		self.iter_mut()
	}
}

#[cfg(test)]
mod tests {
	use core::ops::Bound;

	use super::*;

	#[test]
	fn test_new() {
		let set = OrderedArrayMap::new([(5, 1), (1, 2), (3, 3), (1, 4)]);
		assert_eq!(set.into_iter().collect::<Vec<_>>(), vec![(1, 4), (3, 3), (5, 1)]);
	}

	#[test]
	fn test_empty_map() {
		let target: OrderedArrayMap<i32, i32, 0> = OrderedArrayMap::new_unchecked([]);
		assert_eq!(target.get(&0), None);
		assert_eq!(target.lower_bound(Bound::Included(&0)).next(), None);
		assert_eq!(target.lower_bound(Bound::Included(&0)).prev(), None);
		assert_eq!(target.lower_bound(Bound::Excluded(&0)).next(), None);
		assert_eq!(target.lower_bound(Bound::Excluded(&0)).prev(), None);
		assert_eq!(target.lower_bound(Bound::Unbounded).next(), None);
		assert_eq!(target.lower_bound(Bound::Unbounded).prev(), None);
		assert_eq!(target.upper_bound(Bound::Included(&0)).next(), None);
		assert_eq!(target.upper_bound(Bound::Included(&0)).prev(), None);
		assert_eq!(target.upper_bound(Bound::Excluded(&0)).next(), None);
		assert_eq!(target.upper_bound(Bound::Excluded(&0)).prev(), None);
		assert_eq!(target.upper_bound(Bound::Unbounded).next(), None);
		assert_eq!(target.upper_bound(Bound::Unbounded).prev(), None);
	}

	#[test]
	fn test_singleton_map() {
		let target = OrderedArrayMap::new_unchecked([(5, 25)]);
		assert_eq!(target.get(&4), None);
		assert_eq!(target.get(&5), Some(&25));
		assert_eq!(target.get(&6), None);
	}

	#[test]
	fn test_map() {
		let target = OrderedArrayMap::new_unchecked([(1, 1), (2, 4), (4, 16)]);
		assert_eq!(target.get(&0), None);
		assert_eq!(target.get(&1), Some(&1));
		assert_eq!(target.get(&2), Some(&4));
		assert_eq!(target.get(&3), None);
		assert_eq!(target.get(&4), Some(&16));
		assert_eq!(target.get(&5), None);
	}

	#[test]
	fn test_lower_bound_included() {
		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (5, 25)]);
		assert_eq!(target.lower_bound(Bound::Included(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&1)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&3)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&5)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&6)).next(), None);

		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (5, 25), (7, 49)]);
		assert_eq!(target.lower_bound(Bound::Included(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&1)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&3)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&5)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&6)).next(), Some((&7, &49)));
		assert_eq!(target.lower_bound(Bound::Included(&7)).next(), Some((&7, &49)));
		assert_eq!(target.lower_bound(Bound::Included(&8)).next(), None);

		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (3, 16), (5, 25)]);
		assert_eq!(target.lower_bound(Bound::Included(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&1)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Included(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&3)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Included(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&5)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Included(&6)).next(), None);
	}

	#[test]
	fn test_lower_bound_excluded() {
		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (5, 25)]);
		assert_eq!(target.lower_bound(Bound::Excluded(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Excluded(&1)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&3)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&5)).next(), None);
		assert_eq!(target.lower_bound(Bound::Excluded(&6)).next(), None);

		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (5, 25), (7, 49)]);
		assert_eq!(target.lower_bound(Bound::Excluded(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Excluded(&1)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&3)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&5)).next(), Some((&7, &49)));
		assert_eq!(target.lower_bound(Bound::Excluded(&6)).next(), Some((&7, &49)));
		assert_eq!(target.lower_bound(Bound::Excluded(&7)).next(), None);
		assert_eq!(target.lower_bound(Bound::Excluded(&8)).next(), None);

		let target = OrderedArrayMap::new_unchecked([(1, 1), (3, 9), (3, 16), (5, 25)]);
		assert_eq!(target.lower_bound(Bound::Excluded(&0)).next(), Some((&1, &1)));
		assert_eq!(target.lower_bound(Bound::Excluded(&1)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&2)).next(), Some((&3, &9)));
		assert_eq!(target.lower_bound(Bound::Excluded(&3)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&4)).next(), Some((&5, &25)));
		assert_eq!(target.lower_bound(Bound::Excluded(&5)).next(), None);
		assert_eq!(target.lower_bound(Bound::Excluded(&6)).next(), None);
	}
}
