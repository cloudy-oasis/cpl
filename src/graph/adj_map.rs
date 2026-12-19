//! See the [`AdjMap`] type.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::graph::{Edge, Graph, Node};

use std::collections::HashMap;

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
	#[expect(dead_code, reason = "TODO")]
	map: HashMap<N, HashMap<N, E>>,
}

impl<N, E> Graph for AdjMap<N, E>
where
	N: Node,
	E: Edge,
{
	type Node = N;
	type Edge = E;
}
