//! Utilities for equations, systems, and solving them.

#![cfg(feature = "std")]

mod linear;
mod sys;

pub use linear::{EqMember, LinEq, SimpleLinEq};
pub use sys::{SysLinEq, SysLinSolution};

use crate::math::{Identifier, Ratio, Scalar};

use thiserror::Error;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// Error while solving an equation.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
#[non_exhaustive]
pub enum SolutionErr<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// This equation has no solution.
	#[error("this equation has no solution")]
	NoSolution,
	/// This equation cannot be solved because it has too many variables.
	#[error(
		"this equation is unsolvable because it has too many variables: expected .expected, got .actual"
	)]
	TooManyVariables {
		/// Expected number of variables.
		expected: usize,
		/// Actual number of variables.
		actual:   usize,
	},
	/// This equation has no variables to solve for.
	#[error("this equation has no variables to solve for")]
	NoVariables,
	/// Multiple values were found for a single variable.
	#[error("variable .id couldn't be solved because it needs to be .values.0 and .values.1")]
	ValueConflict {
		/// The variable that couldn't be solved.
		id:     Id,
		/// The conflicting values.
		values: (Ratio<Sc>, Ratio<Sc>),
	},
}
