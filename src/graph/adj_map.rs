//! See the [`AdjMap`] type.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::graph::{Edge, Graph, Node};

use std::collections::HashMap;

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
