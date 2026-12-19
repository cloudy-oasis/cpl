//! Graph types and algorithms.

mod adj_map;

#[cfg(feature = "std")]
pub use adj_map::{AdjMap, AdjSet};

use crate::math::Identifier;

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// A graph node (vertex).
pub trait Node: Identifier {}

/// A graph edge.
pub trait Edge: Clone + Copy {}

/// A graph.
pub trait Graph {
	/// A node (vertex) in the graph.
	type Node: Node;

	/// An edge in the graph.
	type Edge: Edge;
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<T> Node for T where T: Identifier {}

impl<T> Edge for T where T: Clone + Copy {}
