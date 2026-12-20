//! Utilities for dynamic programming.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

pub use crate::math::Identifier;

use core::cell::RefCell;
use core::fmt;

use std::collections::HashMap;

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// A value stored in a cache.
pub trait CacheV: Clone + fmt::Debug {}

////////////////////////////////////////
// blanket implementations
////////////////////////////////////////

impl<T> CacheV for T
where
	T: Clone + fmt::Debug,
{}

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A cache for dynamic programming, backed by a [`HashMap`].
///
/// This is effectively a "lazy map". Items are only inserted when requested.
/// Items are built, recursively if needed, using a [`CacheBuilder`] provided
/// when building the cache.
///
/// Items will then be inserted when requested. Because of this, it is not
/// possible to obtain references to the contained items directly, meaning
/// that this type does not implement [`Index`](std::ops::Index) and that
/// inner items are immutable. Because of this, this type is technically
/// [not a container].
///
/// [not a container]: https://cppreference.com/cpp/container/vector_bool#Notes
///
/// Examples
/// ========
///
/// For example, to build a fibonacci cache:
///
/// ```
/// use cpl::dynamic::HashCache;
///
/// fn cached_fib(n: usize, cache: &HashCache<usize, usize>) -> usize {
///     match n {
///         0 => 0,
///         1 => 1,
///         // thanks to our cache, we won't accidentally recurse twice
///         _ => cache.get(n - 1) + cache.get(n - 2),
///     }
/// }
///
/// let fib_cache = HashCache::build(cached_fib);
///
/// assert_eq!(fib_cache.get(6), 8);
/// ```
///
/// Or, with base cases built directly into the cache instead:
///
/// ```
/// # use cpl::dynamic::HashCache;
/// fn baseless_cached_fib(n: usize, cache: &HashCache<usize, usize>) -> usize {
///     cache.get(n - 1) + cache.get(n - 2)
/// }
///
/// let fib_cache = HashCache::build_with_base(
///     baseless_cached_fib,
///     [(0, 0), (1, 1)],
/// );
///
/// assert_eq!(fib_cache.get(6), 8);
/// ```
///
/// If the base cases were not manually added, this would infinitely recurse
/// and eventually overflow the stack:
///
/// ```should_panic
/// # use cpl::dynamic::HashCache;
/// # fn baseless_cached_fib(n: usize, cache: &HashCache<usize, usize>) -> usize {
/// #     cache.get(n - 1) + cache.get(n - 2)
/// # }
/// let fib_cache = HashCache::build(baseless_cached_fib);
///
/// // overflows on release, or will panic due to subtract underflow on debug:
/// assert_eq!(fib_cache.get(6), 8);
/// ```
#[derive(Clone)]
pub struct HashCache<K, V>
where
	K: Identifier,
	V: CacheV,
{
	/// The inner cache.
	inner: RefCell<HashMap<K, V>>,

	/// Build an item in the cache.
	build: CacheBuilder<K, V>,
}

#[expect(clippy::doc_paragraphs_missing_punctuation, reason = "emoji")]
/// Build an item `V` in a [`HashCache<K, V>`].
///
/// This should be a recursive function. However, it should not call itself
/// directly; instead, it should call `cache.get()`, which will call it
/// again properly. If this is not a recursive function, reconsider whether
/// you need a cache for your use case. **Remember to add your base cases,
/// unless you built them in your cache directly.**
///
/// You generally shouldn't need to use this alias directly while using a
/// cache, but it can be useful as a generic bound.
///
/// Base cases
/// ==========
///
/// Again, remember to add your base cases :p
///
/// Examples
/// ========
///
/// Since this alias is generally not used directly, see [`HashCache`]'s
/// documentation for examples.
pub type CacheBuilder<K, V> = fn(K, &HashCache<K, V>) -> V;

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<K, V> HashCache<K, V>
where
	K: Identifier,
	V: CacheV,
{
	/// Build an empty cache.
	pub fn build(build_item: CacheBuilder<K, V>) -> Self {
		Self {
			inner: RefCell::new(HashMap::new()),
			build: build_item,
		}
	}

	/// Build a cache with base cases.
	///
	/// This can be useful if you do not want to add these base cases to
	/// `build_item`, e.g. for performance or complexity reasons.
	pub fn build_with_base<I>(build_item: CacheBuilder<K, V>, bases: I) -> Self
	where
		I: IntoIterator<Item = (K, V)>,
	{
		Self {
			inner: RefCell::new(bases.into_iter().collect()),
			build: build_item,
		}
	}

	/// Get an item from this cache, resolving if needed.
	///
	/// This function always succeeds, because it will resolve items if needed.
	pub fn get(&self, key: K) -> V {
		if let Some(v) = self.inner.borrow().get(&key) {
			v.clone()
		} else {
			let v = (self.build)(key, self);
			self.inner.borrow_mut().insert(key, v.clone());
			v
		}
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<K, V> fmt::Debug for HashCache<K, V>
where
	K: Identifier,
	V: CacheV,
{
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		f.debug_map()
			.entries(self.inner.borrow().iter())
			.finish_non_exhaustive()
	}
}
