//! Solving systems of equations.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::math::Scalar;
use crate::matrix::Matrix;

use core::cmp::{Eq, PartialEq};
use core::hash::Hash;
use core::iter;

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
	Sc: Scalar + Ord,
{
	/// An identifier.
	Id(Sc, Id),

	/// A scalar.
	Scalar(Sc),
}

/// An equation. Can be solved as is or used in a system.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug)]
pub struct Equation<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	/// Left-hand side.
	pub lhs: Vec<EqMember<Id, Sc>>,
	/// Right-hand side. Can only contain a scalar.
	pub rhs: Sc,
}

/// A solved [`Equation`].
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SolvedEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	/// The idenfier solved for.
	pub id:    Id,
	/// Its value.
	pub value: Ratio<Sc>,
}

/// A rational scalar.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Copy, Debug)]
pub struct Ratio<Sc>(pub Sc, pub Sc)
where
	Sc: Scalar;

/// A system of [`Equation`]s, represented as a matrix.
///
/// You can build one from an iterator of equations.
#[derive(Clone, Debug)]
pub struct SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	/// A list of identifiers used in this matrix, one per column.
	ids: Vec<Id>,
	/// The inner matrix.
	#[expect(dead_code, reason = "TODO")]
	eqs: Matrix<Sc, 2>,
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

impl<Id, Sc> Equation<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	/// Solve this equation.
	///
	/// ```
	/// use cpl::eq_solver::{Equation, Ratio, SolvedEq};
	/// use cpl::eq_solver::EqMember::{Id, Scalar};
	///
	/// // if it's more convenient for you, you can use &str or such.
	/// // see the Identifier trait
	/// #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
	/// struct X;
	///
	/// // 1 * X + 2 == 3
	/// let eq = Equation {
	///     lhs: vec![Id(1, X), Scalar(2)],
	///     rhs: 3,
	/// };
	///
	/// let solution = eq.solve();
	///
	/// assert!(matches!(
	///     solution,
	///     // X == 1
	///     Ok(SolvedEq { id: X, value: Ratio(1, 1) })
	/// ));
	/// ```
	pub fn solve(&self) -> Result<SolvedEq<Id, Sc>, SolutionErr> {
		use EqMember::{Id as Ident, Scalar};

		let (id, num) = self.lhs.iter().try_fold(
			(None, -self.rhs),
			|(curr_id, curr_num), next| match next {
				Scalar(num) => Ok((curr_id, curr_num + *num)),
				// 0 * variable
				Ident(next_denom, next_id) if *next_denom == Sc::neutral() => {
					Ok((curr_id, curr_num))
				},
				Ident(next_denom, next_id) => match (curr_id, next_id) {
					(None, next_id) => Ok((Some((*next_denom, *next_id)), curr_num)),
					(Some((curr_denom, curr_id)), next_id) => {
						if curr_id == *next_id {
							Ok((Some((curr_denom, curr_id)), curr_num))
						} else {
							Err(SolutionErr::TooManyVariables)
						}
					},
				},
			},
		)?;

		let (denom, id) = id.ok_or(SolutionErr::NoVariables)?;

		Ok(SolvedEq {
			id,
			value: Ratio(-num, denom),
		})
	}
}

impl<Sc> Ratio<Sc>
where
	Sc: Scalar + Ord,
{
	/// Simplify this fraction.
	///
	/// ```
	/// use cpl::eq_solver::Ratio;
	///
	/// assert_eq!(
	///     Ratio(6, 3).simplify(),
	///     Ratio(2, 1)
	/// );
	/// ```
	pub fn simplify(self) -> Self {
		fn gcd<Sc>(x: Sc, y: Sc) -> Sc
		where
			Sc: Scalar + Ord,
		{
			if y == Sc::neutral() { x } else { gcd(y, x % y) }
		}

		let frac = self.normalize_sign();
		let gcd = gcd(frac.0, frac.1);
		Self(frac.0 / gcd, frac.1 / gcd)
	}

	/// Normalize this rational.
	///
	/// `pos / pos`, or `neg / pos`.
	fn normalize_sign(self) -> Self {
		use core::cmp::Ordering::*;

		let zero = Sc::neutral();
		match (self.0.cmp(&zero), self.1.cmp(&zero)) {
			// invalid
			(_, Equal) => self,
			(Equal, Greater) => self,
			(Equal, Less) => Ratio(self.0, -self.1),
			(Greater, Greater) | (Less, Greater) => self,
			(Less, Less) | (Greater, Less) => Ratio(-self.0, -self.1),
		}
	}
}

impl<Id, Sc> SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	/// Build an empty system.
	pub fn new() -> Self {
		Self {
			ids: Vec::new(),
			eqs: Matrix::build_empty_matrix([0, 0]).expect("dims are hardcoded"),
		}
	}

	/// Add an equation to this system, including necessary identifiers.
	pub fn push_eq(&mut self, eq: Equation<Id, Sc>) {
		for id in eq.lhs.iter().filter_map(|x| match x {
			EqMember::Id(_, i) => Some(i),
			EqMember::Scalar(_) => None,
		})
		{
			if !self.ids.contains(id) {
				self.ids.push(*id);
			}
		}
	}

	/// Add an equation to this system, unless it includes new identifiers.
	pub fn push_eq_weak(&mut self, eq: Equation<Id, Sc>) -> Option<()> {
		eq
			.lhs
			.iter()
			.filter_map(|x| match x {
				EqMember::Id(_, i) => Some(i),
				EqMember::Scalar(_) => None,
			})
			.all(|x| self.ids.contains(x))
			.then(|| self.push_eq_known_ids(eq))
	}

	/// Push an equation whose IDs are already known (in the system).
	fn push_eq_known_ids(&mut self, eq: Equation<Id, Sc>) {
		let mut _v: Vec<_> = iter::repeat_n(Sc::neutral(), self.ids.len()).collect();
		for _i in eq.lhs {
			todo!()
		}
		// self.eqs.push_row(&v);
	}

	/// Get the index of an ID's column, if it's in the system.
	#[expect(dead_code, reason = "TODO")]
	fn index_of(&self, id: Id) -> Option<usize> {
		self.ids.iter().enumerate().find(|(_, i)| **i == id).map(|(i, _)| i)
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Id, Sc> Default for SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
{
	fn default() -> Self {
		Self::new()
	}
}

impl<Id, Sc> FromIterator<Equation<Id, Sc>> for SysEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar + Ord,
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

impl<Sc> PartialEq for Ratio<Sc>
where
	Sc: Scalar + Ord,
{
	fn eq(&self, other: &Self) -> bool {
		let Ratio(s_n, s_d) = self.simplify();
		let Ratio(o_n, o_d) = other.simplify();
		s_n == o_n && s_d == o_d
	}
}

impl<Sc> Eq for Ratio<Sc> where Sc: Scalar + Ord {}

#[cfg(test)]
mod test {
	extern crate alloc;
	extern crate std;

	use alloc::vec::Vec;
	use std::{format, vec};

	#[test]
	fn eq_solve() {
		use super::EqMember::{self, Id, Scalar as Sc};
		use super::{Equation, Ratio, SolutionErr, SolvedEq};

		let eqs: &[(
			(Vec<EqMember<_, _>>, _),
			Result<SolvedEq<_, _>, SolutionErr>,
		)] = &[
			// VALID EQUATIONS
			// 1 * x + 0 == 0 ==> x == 0
			(
				(vec![Id(1, "x"), Sc(0)], 0),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(0, 1),
				}),
			),
			// 2 * x + 0 == 0 ==> x == 0
			(
				(vec![Id(2, "x"), Sc(0)], 0),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(0, 1),
				}),
			),
			// 1 * x + 2 == 3 ==> x == 1
			(
				(vec![Id(1, "x"), Sc(2)], 3),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(1, 1),
				}),
			),
			// 2 * x + 0 == 3 ==> x == 3/2
			(
				(vec![Id(2, "x"), Sc(0)], 3),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(3, 2),
				}),
			),
			// 2 * x + 3 == 10 ==> x == 7/2
			(
				(vec![Id(2, "x"), Sc(3)], 10),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(7, 2),
				}),
			),
			// 2 * x - 1 == 3 ==> x == 0
			(
				(vec![Id(2, "x"), Sc(-1)], 3),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(2, 1),
				}),
			),
			// -2 * x + 1 == 7 ==> x == -3
			(
				(vec![Id(-2, "x"), Sc(1)], 7),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(-3, 1),
				}),
			),
			// -2 * x + 1 == -7 ==> x == 4
			(
				(vec![Id(-2, "x"), Sc(1)], -7),
				Ok(SolvedEq {
					id:    "x",
					value: Ratio(4, 1),
				}),
			),
			// INVALID EQUATIONS
			((vec![], 0), Err(SolutionErr::NoVariables)),
			((vec![], 1), Err(SolutionErr::NoVariables)),
			((vec![Sc(0)], 0), Err(SolutionErr::NoVariables)),
			((vec![Sc(1)], 0), Err(SolutionErr::NoVariables)),
			(
				(vec![Id(1, "x"), Id(1, "y")], 0),
				Err(SolutionErr::TooManyVariables),
			),
			((vec![Id(0, "x")], 1), Err(SolutionErr::NoVariables)),
			((vec![Id(0, "x"), Sc(1)], 2), Err(SolutionErr::NoVariables)),
		];

		for ((lhs, rhs), solution) in eqs {
			assert_eq!(
				*solution,
				Equation {
					lhs: lhs.to_vec(),
					rhs: *rhs,
				}
				.solve(),
				"{}",
				format!("failed with eq: \"{lhs:?} == {rhs:?}\", expected: {solution:?}"),
			);
		}
	}
}
