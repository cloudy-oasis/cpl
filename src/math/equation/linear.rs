//! Linear equations.

extern crate alloc;
extern crate std;

use crate::math::equation::SolutionErr;
use crate::math::{Identifier, Ratio, Scalar};

use core::cmp::{Eq, PartialEq};

use alloc::vec::Vec;

use std::collections::HashMap;

use itertools::Itertools as _;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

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
	/// use cpl::math::equation::{LinEq, SimpleLinEq};
	/// use cpl::math::equation::EqMember::{Id, Scalar as Sc};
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

		Ok((id, (self.rhs / sc).simplify()))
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
		self.rhs = (self.rhs - solved_ratio).simplify();

		any_solved.then_some(())
	}
}

////////////////////////////////////////
// tests
////////////////////////////////////////

#[cfg(test)]
mod test {
	extern crate alloc;
	extern crate std;

	use crate::math::Ratio;
	use crate::math::equation::{SimpleLinEq, SolutionErr};

	use std::collections::HashMap;

	#[test]
	fn solve() {
		let eqs = &[
			// basic eq
			(
				SimpleLinEq {
					lhs: HashMap::from([("x", 1)]),
					rhs: 100.into(),
				},
				Ok(("x", 100.into())),
			),
			// ratio
			(
				SimpleLinEq {
					lhs: HashMap::from([("x", -2)]),
					rhs: 100.into(),
				},
				Ok(("x", (-50).into())),
			),
			// detect zero-variables
			(
				SimpleLinEq {
					lhs: HashMap::from([("x", 1), ("y", 0)]),
					rhs: 100.into(),
				},
				Ok(("x", 100.into())),
			),
			// detect multiple variables + zero variables
			(
				SimpleLinEq {
					lhs: HashMap::from([("x", -2), ("y", 1), ("z", 0)]),
					rhs: 100.into(),
				},
				Err(SolutionErr::TooManyVariables {
					expected: 1,
					actual:   2,
				}),
			),
			// detect no variables
			(
				SimpleLinEq {
					lhs: HashMap::from([("x", 0)]),
					rhs: 100.into(),
				},
				Err(SolutionErr::NoVariables),
			),
		];

		for (eq, sol) in eqs {
			assert_eq!(eq.clone().solve(), *sol);
		}
	}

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
