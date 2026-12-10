//! Solving systems of equations.

#![cfg(feature = "std")]
#![expect(dead_code, reason = "TODO")]

extern crate alloc;
extern crate std;

use crate::math::Scalar;
use crate::matrix::Matrix;

use core::cmp::{Eq, PartialEq};
use core::hash::Hash;

use alloc::vec::Vec;

use thiserror::Error;

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// An identifier for an equation variable.
///
/// This can be implemented for your own types, and is implemented by [`&str`].
pub trait Identifier: Copy + Clone + Eq + PartialEq + Hash {}

impl<T> Identifier for T where T: Copy + Clone + Eq + PartialEq + Hash {}

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A member of an [`Equation`].
///
/// E.g., in `x + y - 1 = 0`, these would be `x`, `y`, `-1`, and `0`.
#[expect(clippy::exhaustive_enums, reason = "this enum is exhaustive")]
#[derive(Clone, Debug)]
pub enum EqMember<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// An identifier.
	Id(Id),

	/// A scalar.
	Scalar(Sc),
}

/// An equation. Can be solved as is or used in a system.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug)]
pub struct Equation<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Left-hand side.
	pub lhs: Vec<EqMember<Id, Sc>>,
	/// Right-hand side. Can only contain a scalar.
	pub rhs: Sc,
}

/// A solved [`Equation`].
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug)]
pub struct SolvedEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// The idenfier solved for.
	pub id:    Id,
	/// Its value.
	pub value: Sc,
}

/// A system of [`Equation`]s, represented as a matrix.
///
/// You can build one from an iterator of equations.
#[derive(Clone, Debug)]
pub struct SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// A list of identifiers used in this matrix, one per column.
	ids: Vec<Id>,
	/// The inner matrix.
	eqs: Matrix<Sc, 2>,
}

/// Error while solving an equation.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum SolutionErr {
	/// This equation has no solution.
	#[error("this equation has no solution")]
	NoSolution,
	/// This equation cannot be solved because it has too many variables.
	#[error("this equation cannot be solved because it has too many variables")]
	TooManyVariables,
	/// This equation has no variables to solve for.
	#[error("this equation has no variables to solve for")]
	NoVariables,
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Id, Sc> Equation<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Solve this equation.
	///
	/// ```
	/// use cpl::eq_solver::{Equation, SolvedEq};
	/// use cpl::eq_solver::EqMember::{Id, Scalar};
	///
	/// // if it's more convenient for you, you can use &str or such.
	/// // see the Identifier trait
	/// #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
	/// struct X;
	///
	/// // X + 2 == 3
	/// let eq = Equation {
	///     lhs: vec![Id(X), Scalar(2)],
	///     rhs: 3,
	/// };
	///
	/// let solution = eq.solve();
	///
	/// assert!(matches!(
	///     solution,
	///     // X == 1
	///     Ok(SolvedEq { id: X, value: 1 })
	/// ));
	/// ```
	pub fn solve(&self) -> Result<SolvedEq<Id, Sc>, SolutionErr> {
		let (id, value) = self.lhs.iter().try_fold(
			(None, -self.rhs),
			|(curr_id, curr_val), next| match next {
				EqMember::Scalar(s) => Ok((curr_id, curr_val + *s)),
				EqMember::Id(i) => match (curr_id, i) {
					(None, r) => Ok((Some(*r), curr_val)),
					(Some(l), r) => {
						if l == *r {
							Ok((Some(l), curr_val))
						} else {
							Err(SolutionErr::TooManyVariables)
						}
					},
				},
			},
		)?;

		Ok(SolvedEq {
			id:    id.ok_or(SolutionErr::NoVariables)?,
			value: -value,
		})
	}
}

impl<Id, Sc> SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Build an empty system.
	pub fn new() -> Self {
		Self {
			ids: Vec::new(),
			eqs: Matrix::build_empty_matrix([0, 0]).expect("dims are hardcoded"),
		}
	}

	/// Add an equation to this system, including necessary identifiers.
	pub fn push_eq(&mut self, _eq: Equation<Id, Sc>) {
		todo!()
	}

	/// Add an equation to this system, unless it includes new identifiers.
	pub fn push_eq_weak(&mut self, _eq: Equation<Id, Sc>) -> Option<()> {
		todo!()
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Id, Sc> Default for SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn default() -> Self {
		Self::new()
	}
}

impl<Id, Sc> FromIterator<Equation<Id, Sc>> for SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = Equation<Id, Sc>>,
	{
		let eqs: Vec<Equation<_, _>> = iter.into_iter().collect();

		let mut sys = Self {
			ids: Vec::new(),
			eqs: Matrix::build_empty_matrix([0, 0]).expect("dims are hardcoded"),
		};

		for eq in eqs {
			sys.push_eq(eq);
		}

		sys
	}
}
