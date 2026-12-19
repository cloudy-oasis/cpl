//! Systems of linear equations.

extern crate alloc;
extern crate std;

use crate::math::equation::SolutionErr;
use crate::math::equation::linear::{LinEq, SimpleLinEq};
use crate::math::{Identifier, Ratio, Scalar};
use crate::matrix::{Matrix, RowEchelon};

use core::iter;
use core::mem::take;

use alloc::vec::Vec;

use std::collections::{HashMap, HashSet};

use itertools::Either::{Left, Right};
use itertools::Itertools as _;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A system of [`LinEq`]s.
///
/// You can build one from an iterator of equations.
#[derive(Clone, Debug)]
pub struct SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Remaining system.
	sys: Vec<SimpleLinEq<Id, Sc>>,
}

/// A solution to a system of linear equations.
#[derive(Clone, Debug)]
pub struct SysLinSolution<Id, Sc>(HashMap<Id, Ratio<Sc>>)
where
	Id: Identifier,
	Sc: Scalar;

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Id, Sc> SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	/// Build an empty system.
	pub fn new() -> Self {
		Self { sys: Vec::new() }
	}

	/// Get the number of equations in this system.
	pub fn len(&self) -> usize {
		self.sys.len()
	}

	/// Check whether this system has any equations.
	pub fn is_empty(&self) -> bool {
		self.sys.is_empty()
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
	/// use cpl::math::equation::{LinEq, SysLinEq};
	/// use cpl::math::equation::EqMember::{self, Id, Scalar as Sc};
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
	pub fn to_matrix(
		&self,
	) -> Result<(Matrix<Ratio<Sc>, 2>, HashMap<Id, usize>), SolutionErr<Id, Sc>> {
		let ids: HashMap<Id, usize> = self
			.sys
			.iter()
			.flat_map(|eq| eq.lhs.keys().copied())
			.unique()
			.enumerate()
			.map(|(i, id)| (id, i))
			.collect();

		let matrix = Matrix::from_components(
			[self.sys.len(), ids.len() + 1],
			&self
				.sys
				.iter()
				.flat_map(|eq| Self::eq_to_row(eq, &ids))
				.collect::<Vec<_>>(),
		)
		.expect("converting equations to rows should give a correct matrix len");

		Ok((matrix, ids))
	}

	/// Try to solve this system using Gaussian reduction.
	///
	/// Consider simplifying the system first.
	pub fn solve_gauss_reduce(self) -> Result<SysLinSolution<Id, Sc>, SolutionErr<Id, Sc>> {
		let (matrix, ids) = self.to_matrix()?;

		if ids.len() > self.sys.len() {
			return Err(SolutionErr::TooManyVariables {
				expected: self.sys.len(),
				actual:   ids.len(),
			});
		}

		#[expect(clippy::unwrap_in_result, reason = "this is a logic error")]
		let echelon = RowEchelon::build_gauss_reduce(matrix)
			.expect("equation matrix should have correct size");
		let solution_map: HashMap<Id, Ratio<Sc>> = ids
			.into_iter()
			.map(|(id, col)| {
				(
					id,
					echelon
						.value_for_col(col)
						.expect("no value for solved variable"),
				)
			})
			.collect();
		Ok(SysLinSolution(solution_map))
	}

	/// Try to solve easy parts of this system (useful before e.g. Gaussian reduction).
	///
	/// This is done in two steps:
	///
	/// 1. Solve 1-variable equations;
	/// 2. Substitute the solved variables in other equations.
	///
	/// This process is repeated until no more progress is made.
	pub fn simplify(&mut self) -> HashMap<Id, Ratio<Sc>> {
		let mut solved_acc = HashMap::new();
		loop {
			let solved = self.solve_1var_eqs();
			let solve_progress = !solved.is_empty();
			solved_acc.extend(solved);
			let substitute_progress = self.substitute_ids(&solved_acc).is_some();
			if !solve_progress && !substitute_progress {
				break;
			}
		}
		solved_acc
	}

	/// Keep only equations containing IDs in this list.
	pub fn keep_only(&mut self, ids: &HashSet<Id>) {
		self.sys = take(&mut self.sys)
			.into_iter()
			.filter(|eq| {
				HashSet::from_iter(eq.lhs.iter().filter_map(|(k, v)| (*v != Sc::ADD_IDENTITY).then_some(*k)))
					.intersection(ids)
					.count() > 0
			})
			.collect();
	}

	/// Solve 1-variable equations of this system.
	fn solve_1var_eqs(&mut self) -> HashMap<Id, Ratio<Sc>> {
		#[expect(clippy::type_complexity, reason = "nuh uh")]
		let (solved, rem): (HashMap<Id, Ratio<Sc>>, Vec<SimpleLinEq<Id, Sc>>) = take(&mut self.sys)
			.iter()
			.partition_map(|eq| match eq.clone().solve() {
				Ok(solution) => Left(solution),
				Err(_) => Right((*eq).clone()),
			});

		self.sys = rem;
		solved
	}

	/// Substitute known IDs by their values.
	fn substitute_ids(&mut self, ids: &HashMap<Id, Ratio<Sc>>) -> Option<()> {
		(self
			.sys
			.iter_mut()
			.map(|eq| eq.substitute_ids(ids))
			.filter(|res| res.is_some())
			.count() > 0)
			.then_some(())
	}

	/// Convert an equation to a row.
	#[expect(
		clippy::iter_over_hash_type,
		reason = "we account for the unknown order"
	)]
	fn eq_to_row(eq: &SimpleLinEq<Id, Sc>, ids: &HashMap<Id, usize>) -> Vec<Ratio<Sc>> {
		let mut buf: Vec<Ratio<Sc>> = iter::repeat_n(Ratio::ADD_IDENTITY, ids.len() + 1).collect();
		for (id, &sc) in &eq.lhs {
			if let Some(&i) = ids.get(id) {
				*buf.get_mut(i)
					.expect("equation variable index out of range for matrix") = Ratio::from(sc);
			}
		}
		*buf.last_mut()
			.expect("matrix row should have a column for rhs") = eq.rhs;
		buf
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

impl<Id, Sc> Extend<LinEq<Id, Sc>> for SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = LinEq<Id, Sc>>,
	{
		self.sys.extend(iter.into_iter().map(LinEq::simplify))
	}
}

impl<Id, Sc> Extend<SimpleLinEq<Id, Sc>> for SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn extend<I>(&mut self, iter: I)
	where
		I: IntoIterator<Item = SimpleLinEq<Id, Sc>>,
	{
		self.sys.extend(iter);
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
		let mut sys = Self::new();
		sys.extend(iter);
		sys
	}
}

impl<Id, Sc> FromIterator<SimpleLinEq<Id, Sc>> for SysLinEq<Id, Sc>
where
	Id: Identifier,
	Sc: Scalar,
{
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = SimpleLinEq<Id, Sc>>,
	{
		let mut sys = Self::new();
		sys.extend(iter);
		sys
	}
}

////////////////////////////////////////
// tests
////////////////////////////////////////

#[cfg(test)]
mod test {
	extern crate std;

	use crate::math::Ratio;
	use crate::math::equation::{SimpleLinEq, SysLinEq};

	use std::collections::HashMap;
	use std::vec;

	#[test]
	fn solve_step_1var_eqs() {
		let mut sys = SysLinEq::from_iter([
			SimpleLinEq {
				lhs: HashMap::from([("x", 1)]),
				rhs: 100.into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", 5), ("y", 3)]),
				rhs: 200.into(),
			},
		]);

		let solved = sys.solve_1var_eqs();

		assert_eq!(solved, HashMap::from([("x", 100.into())]));
		assert_eq!(
			sys.sys,
			vec![SimpleLinEq {
				lhs: HashMap::from([("x", 5), ("y", 3)]),
				rhs: 200.into(),
			}]
		);
	}

	#[test]
	fn solve_step_substitute_ids() {
		let mut sys = SysLinEq::from_iter([
			SimpleLinEq {
				lhs: HashMap::from([("x", 2), ("y", 1), ("z", -1)]),
				rhs: 8.into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -3), ("y", -1), ("z", 2)]),
				rhs: (-11).into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -2), ("y", 1), ("z", 2)]),
				rhs: (-3).into(),
			},
		]);

		#[rustfmt::skip]
		let known_ids = HashMap::from([
			("y", Ratio(3, 1)),
			("z", Ratio(-1, 1)),
		]);

		let expected = SysLinEq::from_iter([
			SimpleLinEq {
				lhs: HashMap::from([("x", 2)]),
				rhs: 4.into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -3)]),
				rhs: (-6).into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -2)]),
				rhs: (-4).into(),
			},
		]);

		sys.substitute_ids(&known_ids).unwrap();

		let mut sys = sys.sys;
		let mut expected = expected.sys;

		// we don't care about order, but we do want the vecs to compare equal
		sys.sort_by_key(|eq| eq.rhs);
		expected.sort_by_key(|eq| eq.rhs);

		assert_eq!(sys, expected);
	}

	#[test]
	fn solve_simplify() {
		let mut sys = SysLinEq::from_iter([
			SimpleLinEq {
				lhs: HashMap::from([("x", 1)]),
				rhs: 100.into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", 5), ("y", 3)]),
				rhs: 200.into(),
			},
		]);

		let solved = sys.simplify();

		assert_eq!(
			solved,
			HashMap::from([("x", 100.into()), ("y", (-100).into()),])
		);
		assert_eq!(sys.sys, vec![]);
	}

	#[test]
	fn solve_gauss_reduce() {
		let sys = SysLinEq::from_iter([
			SimpleLinEq {
				lhs: HashMap::from([("x", 2), ("y", 1), ("z", -1)]),
				rhs: 8.into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -3), ("y", -1), ("z", 2)]),
				rhs: (-11).into(),
			},
			SimpleLinEq {
				lhs: HashMap::from([("x", -2), ("y", 1), ("z", 2)]),
				rhs: (-3).into(),
			},
		]);

		#[rustfmt::skip]
		let expected = HashMap::from([
			("x", Ratio(2, 1)),
			("y", Ratio(3, 1)),
			("z", Ratio(-1, 1)),
		]);

		let actual = sys.solve_gauss_reduce().unwrap().into_inner();

		assert_eq!(actual, expected);
	}
}
