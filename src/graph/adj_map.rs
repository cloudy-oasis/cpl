//! See the [`AdjMap`] type.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::graph::{Edge, Graph, Node};

use alloc::vec::Vec;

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

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<N, E> AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	/// Get a node's adjacent components.
	pub fn adjacent(&self, n: &N) -> Option<&HashMap<N, E>> {
		self.map.get(n)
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

	/// Insert implicit nodes into the map.
	#[expect(dead_code, reason = "already written and might be needed in the future")]
	fn insert_implicit(&mut self) {
		let nodes: HashSet<N> = self.map
			.values()
			.flat_map(|connected| {
				connected
					.keys()
					.copied()
					.collect::<HashSet<N>>()
					.into_iter()
			})
			.collect();

		self.extend(nodes);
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
				.or_insert_with(|| HashMap::from([(dest, e)]));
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
				.or_insert_with(|| HashMap::from([(dest, ())]));
			self.map
				.entry(dest)
				.or_insert_with(|| HashMap::new());
		}
	}
}
