//! Utilities for equations, systems, and solving them.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::math::{Identifier, Ratio, Scalar};

use core::cmp::{Eq, PartialEq};

use alloc::vec::Vec;

use std::collections::HashMap;

use itertools::Itertools as _;
use thiserror::Error;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A member of a [`LinEq`].
///
/// E.g., in `x + y - 1 = 0`, these would be `x`, `y`, `-1`, and `0`.
#[expect(clippy::exhaustive_enums, reason = "this enum is exhaustive")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EqMember<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// An identifier.
	Id(Sc, Id),

	/// A scalar.
	Scalar(Sc),
}

/// A linear equation.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug)]
pub struct LinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Left-hand side.
	pub lhs: Vec<EqMember<Id, Sc>>,
	/// Right-hand side.
	pub rhs: Vec<EqMember<Id, Sc>>,
}

/// A simplified linear equation.
///
/// It is a linear equation of the following form:
///
/// ```text
/// (c_0 * x_0) + ... + (c_n * x_n) = y
/// ```
///
/// where all `x_i` are variables, and where `c_i` and `y` are scalars.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SimpleLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Left-hand side.
	pub lhs: HashMap<Id, Sc>,
	/// Right-hand side.
	pub rhs: Sc,
}

/// A system of [`LinEq`]s, represented as a matrix.
///
/// You can build one from an iterator of equations.
#[derive(Clone, Debug)]
pub struct SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// A list of identifiers with known solutions.
	#[expect(dead_code, reason = "TODO")]
	ids: HashMap<Id, Sc>,
	/// This system's equations.
	eqs: Vec<LinEq<Id, Sc>>,
}

/// Error while solving an equation.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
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
	/// The scalar type cannot represent the solution, typically for rationals.
	#[error("this scalar type cannot represent the solution")]
	InexactSolution,
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Id, Sc> LinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Simplify this equation.
	///
	/// ```
	/// use std::collections::HashMap;
	/// use cpl::eq_solver::{LinEq, SimpleLinEq};
	/// use cpl::eq_solver::EqMember::{Id, Scalar as Sc};
	///
	/// // 2x + 3y + 30 + 20 == x + 2y + 10
	/// let eq = LinEq {
	///     lhs: vec![Id(2, "x"), Id(3, "y"), Sc(30), Sc(20)],
	///     rhs: vec![Id(1, "x"), Id(2, "z"), Sc(10)],
	/// };
	///
	/// // x + 3y - 2z = -40
	/// let simplified = SimpleLinEq {
	///     lhs: HashMap::from([
	///         ("x", 1),
	///         ("y", 3),
	///         ("z", -2),
	///     ]),
	///     rhs: -40,
	/// };
	///
	/// assert_eq!(eq.simplify(), simplified);
	/// ```
	pub fn simplify(self) -> SimpleLinEq<Id, Sc> {
		use EqMember::{Id as Ident, Scalar};

		let (mut lhs_ids, lhs_scalar) = self.lhs.into_iter().fold(
			(HashMap::new(), Sc::ADD_IDENTITY),
			|(mut ids, mut scalar), next| {
				match next {
					Ident(sc, id) => *ids.entry(id).or_insert(Sc::ADD_IDENTITY) += sc,
					Scalar(sc) => scalar += sc,
				}
				(ids, scalar)
			},
		);

		let (rhs_ids, rhs_scalar) = self.rhs.into_iter().fold(
			(HashMap::new(), Sc::ADD_IDENTITY),
			|(mut ids, mut scalar), next| {
				match next {
					Ident(sc, id) => *ids.entry(id).or_insert(Sc::ADD_IDENTITY) += sc,
					Scalar(sc) => scalar += sc,
				}
				(ids, scalar)
			},
		);

		#[expect(clippy::iter_over_hash_type, reason = "order is irrelevant")]
		for (id, sc) in rhs_ids {
			*lhs_ids.entry(id).or_insert(Sc::ADD_IDENTITY) -= sc;
		}

		SimpleLinEq {
			lhs: lhs_ids,
			rhs: rhs_scalar - lhs_scalar,
		}
	}
}

impl<Id, Sc> SimpleLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Solve this equation.
	pub fn solve(mut self) -> Result<(Id, Ratio<Sc>), SolutionErr> {
		self.remove_zero_ids();

		let Some([(&id, &sc)]) = self
			.lhs
			.iter()
			.collect_array()
		else {
			return match self.lhs.len() {
				0 => Err(SolutionErr::NoVariables),
				2.. => Err(SolutionErr::TooManyVariables),
				1 => unreachable!("collect_array failed, the len shouldn't be 1"),
			};
		};

		if sc == Sc::ADD_IDENTITY {
			unreachable!("we just pruned zero-coef IDs");
		}

		Ok((id, Ratio(self.rhs, sc)))
	}

	/// Prune variables with zero coefficients.
	fn remove_zero_ids(&mut self) {
		self.lhs = self
			.lhs
			.iter()
			.map(|(id, sc)| (*id, *sc))
			.filter(|(_, sc)| *sc != Sc::ADD_IDENTITY)
			.collect();
	}
}

impl<Id, Sc> SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Build an empty system.
	pub fn new() -> Self {
		Self {
			ids: HashMap::new(),
			eqs: Vec::new(),
		}
	}

	/// Add an equation to this system.
	pub fn push_eq(&mut self, eq: LinEq<Id, Sc>) {
		self.eqs.push(eq);
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Id, Sc> Default for SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn default() -> Self {
		Self::new()
	}
}

impl<Id, Sc> FromIterator<LinEq<Id, Sc>> for SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = LinEq<Id, Sc>>,
	{
		let eqs: Vec<LinEq<_, _>> = iter.into_iter().collect();

		let mut sys = Self::new();

		for eq in eqs {
			sys.push_eq(eq);
		}

		sys
	}
}

////////////////////////////////////////
// tests
////////////////////////////////////////

// #[cfg(test)]
// mod test {
// 	extern crate alloc;
// 	extern crate std;
//
// 	use alloc::vec::Vec;
// 	use std::{format, vec};
//
// 	#[test]
// 	fn eq_solve() {
// 		use super::EqMember::{self, Id, Scalar as Sc};
// 		use super::{LinEq, Ratio, Solution, SolutionErr};
//
// 		let eqs: &[(
// 			(Vec<EqMember<_, _>>, _),
// 			Result<Solution<_, _>, SolutionErr>,
// 		)] = &[
// 			// VALID EQUATIONS
// 			// 1 * x + 0 == 0 ==> x == 0
// 			(
// 				(vec![Id(1, "x"), Sc(0)], 0),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(0, 1),
// 				}),
// 			),
// 			// 2 * x + 0 == 0 ==> x == 0
// 			(
// 				(vec![Id(2, "x"), Sc(0)], 0),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(0, 1),
// 				}),
// 			),
// 			// 1 * x + 2 == 3 ==> x == 1
// 			(
// 				(vec![Id(1, "x"), Sc(2)], 3),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(1, 1),
// 				}),
// 			),
// 			// 2 * x + 0 == 3 ==> x == 3/2
// 			(
// 				(vec![Id(2, "x"), Sc(0)], 3),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(3, 2),
// 				}),
// 			),
// 			// 2 * x + 3 == 10 ==> x == 7/2
// 			(
// 				(vec![Id(2, "x"), Sc(3)], 10),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(7, 2),
// 				}),
// 			),
// 			// 2 * x - 1 == 3 ==> x == 0
// 			(
// 				(vec![Id(2, "x"), Sc(-1)], 3),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(2, 1),
// 				}),
// 			),
// 			// -2 * x + 1 == 7 ==> x == -3
// 			(
// 				(vec![Id(-2, "x"), Sc(1)], 7),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(-3, 1),
// 				}),
// 			),
// 			// -2 * x + 1 == -7 ==> x == 4
// 			(
// 				(vec![Id(-2, "x"), Sc(1)], -7),
// 				Ok(Solution {
// 					id:    "x",
// 					value: Ratio(4, 1),
// 				}),
// 			),
// 			// INVALID EQUATIONS
// 			((vec![], 0), Err(SolutionErr::NoVariables)),
// 			((vec![], 1), Err(SolutionErr::NoVariables)),
// 			((vec![Sc(0)], 0), Err(SolutionErr::NoVariables)),
// 			((vec![Sc(1)], 0), Err(SolutionErr::NoVariables)),
// 			(
// 				(vec![Id(1, "x"), Id(1, "y")], 0),
// 				Err(SolutionErr::TooManyVariables),
// 			),
// 			((vec![Id(0, "x")], 1), Err(SolutionErr::NoVariables)),
// 			((vec![Id(0, "x"), Sc(1)], 2), Err(SolutionErr::NoVariables)),
// 		];
//
// 		for ((lhs, rhs), solution) in eqs {
// 			assert_eq!(
// 				*solution,
// 				LinEq {
// 					lhs: lhs.to_vec(),
// 					rhs: *rhs,
// 				}
// 				.solve(),
// 				"{}",
// 				format!("failed with eq: \"{lhs:?} == {rhs:?}\", expected: {solution:?}"),
// 			);
// 		}
// 	}
// }
