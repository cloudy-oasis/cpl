//! See the [`AdjMap`] type.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::graph::{Edge, Graph, Node};

use core::iter;
use alloc::vec::Vec;
use alloc::collections::VecDeque;
use std::collections::{HashMap, HashSet};

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// An adjacency map.
///
/// This is a directional graph, represented as an adjacency map.
#[derive(Clone, Debug)]
pub struct AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	/// The inner graph.
	map: HashMap<N, HashMap<N, E>>,
}

/// Shorthand for [`AdjMap`] with unit edges.
pub type AdjSet<N> = AdjMap<N, ()>;

/// Traverse adjacent nodes recursively.
#[derive(Clone, Debug)]
pub struct AdjRecIter<'g, N, E>
where
	N: Node,
	E: Edge,
{
	/// Graph being traversed.
	graph: &'g AdjMap<N, E>,

	/// Nodes already visited.
	visited: HashSet<&'g N>,

	/// Nodes left to visit.
	frontier: VecDeque<&'g N>,
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<N, E> AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	/// Build an empty graph.
	pub fn new() -> Self {
		Self {
			map: HashMap::new(),
		}
	}

	/// Get the number of nodes in this graph.
	pub fn len(&self) -> usize {
		self.map.len()
	}

	/// Check whether this graph has no nodes.
	pub fn is_empty(&self) -> bool {
		self.len() == 0
	}

	/// Check whether this graph contains a node.
	pub fn contains(&self, n: &N) -> bool {
		self.map.contains_key(n)
	}

	/// Get a node in this graph.
	pub fn node(&'_ self, n: &N) -> Option<&'_ N> {
		self.map
			.get_key_value(n)
			.map(|(n, _)| n)
	}

	/// Get a node's adjacent components.
	pub fn adjacent(&self, n: &N) -> Option<&HashMap<N, E>> {
		self.map.get(n)
	}

	/// Traverse this graph from a node, including the initial item.
	pub fn traverse_from(&self, n: &N) -> Option<AdjRecIter<'_, N, E>> {
		self.node(n)
			.map(|n|
				AdjRecIter {
					graph: self,
					visited: HashSet::new(),
					frontier: iter::once(n)
						.chain(
							self.adjacent(n)
							.expect("node was checked to be in the graph")
							.keys()
						)
						.collect(),
				}
			)
	}

	/// Get the underlying map.
	pub fn into_inner(self) -> HashMap<N, HashMap<N, E>> {
		self.map
	}

	/// Make all of this graph's edges bidirectional.
	pub fn make_bidirectional(&mut self) {
		let to_insert: Vec<(N, N, E)> = self.map
			.iter()
			.flat_map(|(id, connected)| {
				connected
					.iter()
					.map(|(n, e)| (*n, *id, *e))
					.collect::<Vec<_>>()
					.into_iter()
			})
			.collect();
		for (src, dest, e) in to_insert {
			self.map
				.entry(src)
				.or_insert_with(|| HashMap::new())
				.insert(dest, e);
		}
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<N, E> Graph for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	type Node = N;
	type Edge = E;
}

impl<N, E> Default for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn default() -> Self {
		Self::new()
	}
}

impl<N, E> Extend<(N, HashMap<N, E>)> for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = (N, HashMap<N, E>)>,
	{
		for (src, map) in iter {
			#[expect(clippy::iter_over_hash_type, reason = "order is irrelevant")]
			for node in map.keys() {
				self.map
					.entry(*node)
					.or_insert_with(|| HashMap::new());
			}
			self.map
				.entry(src)
				.or_insert_with(|| HashMap::new())
				.extend(map);
		}
	}
}

impl<N> Extend<(N, HashSet<N>)> for AdjMap<N, ()>
where
	N: Node,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = (N, HashSet<N>)>,
	{
		for (src, map) in iter {
			#[expect(clippy::iter_over_hash_type, reason = "order is irrelevant")]
			for node in map.iter() {
				self.map
					.entry(*node)
					.or_insert_with(|| HashMap::new());
			}
			self.map
				.entry(src)
				.or_insert_with(|| HashMap::new())
				.extend(map.into_iter().map(|n| (n, ())));
		}
	}
}

impl<N, E> Extend<(N, N, E)> for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = (N, N, E)>,
	{
		for (src, dest, e) in iter {
			self.map
				.entry(src)
				.or_insert_with(|| HashMap::new())
				.insert(dest, e);
			self.map
				.entry(dest)
				.or_insert_with(|| HashMap::new());
		}
	}
}

impl<N, E> Extend<N> for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = N>,
	{
		for node in iter {
			self.map
				.entry(node)
				.or_insert_with(|| HashMap::new());
		}
	}
}

impl<N> Extend<(N, N)> for AdjMap<N, ()>
where
	N: Node,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = (N, N)>,
	{
		for (src, dest) in iter {
			self.map
				.entry(src)
				.or_insert_with(|| HashMap::new())
				.insert(dest, ());
			self.map
				.entry(dest)
				.or_insert_with(|| HashMap::new());
		}
	}
}

impl<N, E> FromIterator<(N, N, E)> for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = (N, N, E)>,
	{
		let mut map = Self::new();
		map.extend(iter);
		map
	}
}

impl<N, E> FromIterator<(N, HashMap<N, E>)> for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = (N, HashMap<N, E>)>,
	{
		let mut map = Self::new();
		map.extend(iter);
		map
	}
}

impl<N> FromIterator<(N, HashSet<N>)> for AdjMap<N, ()>
where
	N: Node,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = (N, HashSet<N>)>,
	{
		let mut map = Self::new();
		map.extend(iter);
		map
	}
}


impl<N> FromIterator<(N, N)> for AdjMap<N, ()>
where
	N: Node,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = (N, N)>,
	{
		let mut map = Self::new();
		map.extend(iter);
		map
	}
}

impl<N> FromIterator<N> for AdjMap<N, ()>
where
	N: Node,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = N>,
	{
		let mut map = Self::new();
		map.extend(iter);
		map
	}
}

impl<'g, N, E> Iterator for AdjRecIter<'g, N, E>
where
	N: Node,
	E: Edge,
{
	type Item = &'g N;
	fn next(&mut self) -> Option<&'g N> {
		let next = self.frontier.pop_front()?;
		self.visited.insert(next);

		#[expect(clippy::unwrap_in_result, reason = "this would be a logic error")]
		self.frontier.extend(
			self.graph
				.adjacent(next)
				.expect("node was checked to be in the graph")
				.keys()
				.filter(|n| !self.visited.contains(n))
		);

		Some(next)
	}
}

#[cfg(test)]
mod test {
	extern crate alloc;
	extern crate std;

	use crate::graph::{AdjMap, AdjSet};

	use std::collections::{HashMap, HashSet};

	#[test]
	fn traverse_adj_rec() {
		let g = AdjMap::<&str, ()>::from_iter([
			("a", "b"),
			("b", "c"),
			("c", "c"),
			("d", "c"),
			("c", "e"),
			("d", "e"),
			("a", "e"),
		]);

		let reachable: HashSet<&str> = g.traverse_from(&"a").unwrap().copied().collect();

		assert_eq!(reachable, HashSet::from(["a", "b", "c", "e"]));
	}

	#[test]
	fn extend_items() {
		let it = &[
			("a", "b", 1),
			("a", "c", 1),
			("b", "a", 2),
		];

		let map_3: AdjMap<&str, i32> = it
			.into_iter()
			.copied()
			.collect();
		let map_2: AdjSet<&str> = it
			.into_iter()
			.map(|(src, dest, _)| (*src, *dest))
			.collect();
		let map_1: AdjSet<&str> = it
			.into_iter()
			.map(|(n, _, _)| *n)
			.collect();

		#[rustfmt::skip]
		assert_eq!(
			map_3.into_inner(),
			HashMap::from([
				("a", HashMap::from([
					("b", 1),
					("c", 1),
				])),
				("b", HashMap::from([
					("a", 2),
				])),
				("c", HashMap::new()),
			]),
			"AdjMap fails to extend with (N, N, E) iterators",
		);

		#[rustfmt::skip]
		assert_eq!(
			map_2.into_inner(),
			HashMap::from([
				("a", HashMap::from([
					("b", ()),
					("c", ()),
				])),
				("b", HashMap::from([
					("a", ()),
				])),
				("c", HashMap::new()),
			]),
			"AdjMap fails to extend with (N, N) iterators",
		);

		#[rustfmt::skip]
		assert_eq!(
			map_1.into_inner(),
			HashMap::from([
				("a", HashMap::new()),
				("b", HashMap::new()),
			]),
			"AdjMap fails to extend with N iterators",
		);
	}

	#[test]
	fn extend_maps() {
		#[rustfmt::skip]
		let it = HashMap::from([
			(
				"a",
				HashMap::from([
					("b", 1),
					("c", 1),
				]),
			),
			(
				"b",
				HashMap::from([
					("a", 2),
				]),
			)
		]);

		let map_map: AdjMap<&str, i32> = it
			.iter()
			.map(|(k, v)| (*k, v.clone()))
			.collect();

		let map_set: AdjSet<&str> = it
			.iter()
			.map(|(k, v)| (*k, v.keys().copied().collect::<HashSet<_>>()))
			.collect();

		#[rustfmt::skip]
		assert_eq!(
			map_map.into_inner(),
			HashMap::from([
				("a", HashMap::from([("b", 1), ("c", 1)])),
				("b", HashMap::from([("a", 2)])),
				("c", HashMap::new())
			]),
			"AdjMap fails to extend from HashMap iterators"
		);

		#[rustfmt::skip]
		assert_eq!(
			map_set.into_inner(),
			HashMap::from([
				("a", HashMap::from([("b", ()), ("c", ())])),
				("b", HashMap::from([("a", ())])),
				("c", HashMap::new())
			]),
			"AdjMap fails to extend from HashSet iterators"
		);
	}
}
