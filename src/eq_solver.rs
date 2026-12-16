//! Utilities for equations, systems, and solving them.

#![cfg(feature = "std")]

extern crate alloc;
extern crate std;

use crate::math::{Identifier, Ratio, Scalar};
use crate::matrix::Matrix;

use core::cmp::{Eq, PartialEq};
use core::iter;
use core::ops::ControlFlow::{self, Break, Continue};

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
	pub rhs: Ratio<Sc>,
}

/// A system of [`LinEq`]s.
///
/// You can build one from an iterator of equations.
#[derive(Clone, Debug)]
#[expect(clippy::exhaustive_enums, reason = "this enum is exhaustive")]
pub enum SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// This system is partially solved.
	Partial {
		/// IDs known so far.
		ids: HashMap<Id, Ratio<Sc>>,
		/// Remaining system.
		sys: Vec<SimpleLinEq<Id, Sc>>,
	},

	/// This system is solved.
	Complete(SysLinSolution<Id, Sc>),

	/// Error while solving this system.
	Err(SolutionErr<Id, Sc>),
}

/// A solution to a system of linear equations.
#[derive(Clone, Debug)]
pub struct SysLinSolution<Id, Sc>(HashMap<Id, Ratio<Sc>>)
where
	Id: Identifier,
	Sc: Scalar;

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
	/// use cpl::math::Ratio;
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
	///     rhs: Ratio::from(-40),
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
			rhs: (rhs_scalar - lhs_scalar).into(),
		}
	}
}

impl<Id, Sc> SimpleLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Solve this equation.
	pub fn solve(self) -> Result<(Id, Ratio<Sc>), SolutionErr<Id, Sc>> {
		let Some([(&id, &sc)]) = self
			.lhs
			.iter()
			.filter(|(_, sc)| **sc != Sc::ADD_IDENTITY)
			.collect_array()
		else {
			return match self
				.lhs
				.iter()
				.filter(|(_, sc)| **sc != Sc::ADD_IDENTITY)
				.count()
			{
				0 => Err(SolutionErr::NoVariables),
				1 => unreachable!("collect_array failed, the len shouldn't be 1"),
				i => Err(SolutionErr::TooManyVariables {
					expected: 1,
					actual:   i,
				}),
			};
		};

		if sc == Sc::ADD_IDENTITY {
			unreachable!("we skipped zero-coef IDs");
		}

		Ok((id, self.rhs / sc))
	}

	/// Substitute IDs by their values.
	///
	/// Returns `Some(())` if any IDs could be substituted, `None` otherwise.
	pub fn substitute_ids(&mut self, known_ids: &HashMap<Id, Ratio<Sc>>) -> Option<()> {
		let (remaining_ids, solved_ratio): (HashMap<Id, Sc>, Ratio<Sc>) = self.lhs.iter().fold(
			(HashMap::new(), Ratio::from(Sc::ADD_IDENTITY)),
			|(mut rem_ids, mut solved_sc), (next_id, next_sc)| {
				match known_ids.get(next_id) {
					Some(known_ratio) => {
						solved_sc += *known_ratio * *next_sc;
					},
					None => {
						let None = rem_ids.insert(*next_id, *next_sc) else {
							unreachable!("got a duplicate key from a hashmap")
						};
					},
				}
				(rem_ids, solved_sc)
			},
		);

		let any_solved = remaining_ids.len() != self.lhs.len();

		self.lhs = remaining_ids;
		self.rhs -= solved_ratio;

		any_solved.then_some(())
	}
}

impl<Id, Sc> SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Build an empty system.
	pub fn new() -> Self {
		Self::Partial {
			ids: HashMap::new(),
			sys: Vec::new(),
		}
	}

	/// Returns this system's corresponding matrix.
	///
	/// The matrix is guaranteed to be of size `[n, n + 1]`, where `n` is the
	/// degree of the system.
	///
	/// The hashmap indicates each variable's column. Each variable is
	/// guaranteed to have a unique column in `0..n`.
	///
	/// ```
	/// use std::collections::HashMap;
	///
	/// use cpl::eq_solver::{LinEq, SysLinEq};
	/// use cpl::eq_solver::EqMember::{self, Id, Scalar as Sc};
	/// use cpl::math::Ratio;
	/// use cpl::matrix::Matrix;
	///
	/// let sys: SysLinEq<&str, i32> = SysLinEq::from_iter([
	///     LinEq {
	///         lhs: vec![Id(2, "x"), Id(1, "y"), Id(-1, "z")],
	///         rhs: vec![Sc(8)],
	///     },
	///     LinEq {
	///         lhs: vec![Id(-3, "x"), Id(-1, "y"), Id(2, "z")],
	///         rhs: vec![Sc(-11)],
	///     },
	///     LinEq {
	///         lhs: vec![Id(-2, "x"), Id(1, "y"), Id(2, "z")],
	///         rhs: vec![Sc(-3)],
	///     },
	/// ]);
	///
	/// let (matrix, ids) = sys.to_matrix().unwrap();
	///
	/// // verification is more complex and not performed here. however, the
	/// // matrix is guaranteed to be like the following, with the columns
	/// // swapped according to `ids`'s ordering.
	/// let expected_matrix: Matrix<Ratio<i32>, 2> = Matrix::from_components(
	///     [3, 4],
	///     &[
	///     //   x    y    z = ..
	///          2,   1,  -1,   8,
	///         -3,  -1,   2, -11,
	///         -2,   1,   2,  -3,
	///     ]
	///     .into_iter()
	///     .map(Ratio::from)
	///     .collect::<Vec<_>>(),
	/// ).unwrap();
	/// ```
	#[expect(clippy::type_complexity, reason = "TODO: maybe split it?")]
	pub fn to_matrix(&self) -> Option<(Matrix<Ratio<Sc>, 2>, HashMap<Id, usize>)> {
		let sys = match self {
			Self::Partial { sys, .. } => Some(sys),
			_ => None,
		}?;

		let ids: HashMap<Id, usize> = sys
			.iter()
			.flat_map(|eq| eq.lhs.keys().copied())
			.unique()
			.enumerate()
			.map(|(i, id)| (id, i))
			.collect();

		let matrix = Matrix::from_components(
			[ids.len(), ids.len() + 1],
			&sys.iter().flat_map(|eq| Self::eq_to_row(eq, &ids)).collect::<Vec<_>>(),
		)?;

		Some((matrix, ids))
	}

	/// Convert an equation to a row.
	#[expect(clippy::iter_over_hash_type, reason = "we account for the unknown order")]
	fn eq_to_row(eq: &SimpleLinEq<Id, Sc>, ids: &HashMap<Id, usize>) -> Vec<Ratio<Sc>> {
		let mut buf: Vec<Ratio<Sc>> = iter::repeat_n(Ratio::ADD_IDENTITY, ids.len() + 1).collect();
		for (id, &sc) in &eq.lhs {
			if let Some(&i) = ids.get(id) {
				*buf.get_mut(i).expect("equation variable index out of range for matrix")
					= Ratio::from(sc);
			}
		}
		*buf.last_mut().expect("matrix row should have a column for rhs") = eq.rhs;
		buf
	}

	/// Try to solve this system, at least partially.
	///
	/// Returns `Ok(solution)` if the system could be *fully* solved; if it
	/// couldn't, then it returns a partially solved system or an error.
	///
	/// I know it's a bit ugly.
	pub fn solve(mut self) -> Result<SysLinSolution<Id, Sc>, SolutionErr<Id, Sc>> {
		match self {
			Self::Complete(s) => Ok(s.clone()),
			Self::Err(e) => Err(e),
			Self::Partial { .. } => {
				let res: Result<SysLinSolution<Id, Sc>, Self> = loop {
					match self.step_solve() {
						Ok(Continue(())) => continue,
						Ok(Break(())) => break Err(self),
						Err(e) => break Err(Self::Err(e)),
					}
				};
				match res {
					Ok(s) => Ok(s),
					Err(Self::Err(e)) => Err(e),
					Err(sys) => sys.gauss_reduce(),
				}
			},
		}
	}

	/// Solve this system using gaussian elimination.
	fn gauss_reduce(self) -> Result<SysLinSolution<Id, Sc>, SolutionErr<Id, Sc>> {
		todo!()
	}

	/// Try to make some progress in solving this system.
	///
	/// Returns `Ok(Continue)` if progress was made, `Ok(Break)` if not
	/// (including if this is an invalid variant), or `Err` if an error
	/// occured while solving.
	fn step_solve(&mut self) -> Result<ControlFlow<()>, SolutionErr<Id, Sc>> {
		match self {
			Self::Partial { ids, sys } => {
				let substitute_progress = sys.iter_mut().any(|eq| eq.substitute_ids(ids).is_some());

				let (new_ids, rem_eqs) = sys.iter().try_fold(
					(HashMap::new(), Vec::new()),
					|(mut new_ids, mut rem_eqs), eq| {
						match eq.clone().solve() {
							Ok((id, ratio)) => {
								// if this conflicts with a previously solved value
								if let Some(prev_ratio) =
									new_ids.insert(id, ratio).filter(|x| *x != ratio)
								{
									Err(SolutionErr::ValueConflict {
										id,
										values: (prev_ratio, ratio),
									})
								} else {
									Ok((new_ids, rem_eqs))
								}
							},
							Err(SolutionErr::TooManyVariables { .. }) => {
								rem_eqs.push(eq.clone());
								Ok((new_ids, rem_eqs))
							},
							Err(e) => Err(e),
						}
					},
				)?;

				let progress = substitute_progress || (ids.len() != new_ids.len());

				*ids = new_ids;
				*sys = rem_eqs;

				if progress {
					Ok(Continue(()))
				} else {
					Ok(Break(()))
				}
			},
			_ => Ok(Break(())),
		}
	}
}

impl<Id, Sc> SysLinSolution<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Consume this solution to get the inner value.
	pub fn into_inner(self) -> HashMap<Id, Ratio<Sc>> {
		self.0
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
		Self::Partial {
			ids: HashMap::new(),
			sys: iter.into_iter().map(|eq| eq.simplify()).collect(),
		}
	}
}

////////////////////////////////////////
// tests
////////////////////////////////////////

#[cfg(test)]
mod test {
	extern crate alloc;
	extern crate std;

	use super::*;

	#[test]
	fn substitute_ids() {
		let mut eq = SimpleLinEq {
			lhs: HashMap::from([("x", 1), ("y", 2), ("z", 3)]),
			rhs: 100.into(),
		};

		let known_ids = HashMap::from([("x", Ratio::from(10)), ("z", Ratio::from(10))]);

		let simplified_eq = SimpleLinEq {
			lhs: HashMap::from([("y", 2)]),
			rhs: 60.into(),
		};

		eq.substitute_ids(&known_ids);
		assert_eq!(eq, simplified_eq);
	}
}
