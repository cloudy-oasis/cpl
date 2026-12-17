//! Systems of linear equations.

extern crate alloc;
extern crate std;

use crate::math::equation::SolutionErr;
use crate::math::equation::linear::{LinEq, SimpleLinEq};
use crate::math::{Identifier, Ratio, Scalar};
use crate::matrix::{Matrix, RowEchelon};

use core::iter;

use alloc::vec::Vec;

use std::collections::HashMap;

use itertools::Itertools as _;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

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
			&sys.iter()
				.flat_map(|eq| Self::eq_to_row(eq, &ids))
				.collect::<Vec<_>>(),
		)?;

		Some((matrix, ids))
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

	/// Try to solve this system.
	pub fn solve(self) -> Result<SysLinSolution<Id, Sc>, SolutionErr<Id, Sc>> {
		match self {
			Self::Complete(s) => Ok(s.clone()),
			Self::Err(e) => Err(e),
			Self::Partial { .. } => {
				let (matrix, ids) = self.to_matrix().expect("TODO");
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
			},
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
	extern crate std;

	use crate::math::Ratio;
	use crate::math::equation::EqMember::{Id, Scalar as Sc};
	use crate::math::equation::{LinEq, SysLinEq};

	use std::collections::HashMap;
	use std::vec;

	#[test]
	fn solve_sys() {
		let equation = SysLinEq::from_iter([
			LinEq {
				lhs: vec![Id(2, "x"), Id(1, "y"), Id(-1, "z")],
				rhs: vec![Sc(8)],
			},
			LinEq {
				lhs: vec![Id(-3, "x"), Id(-1, "y"), Id(2, "z")],
				rhs: vec![Sc(-11)],
			},
			LinEq {
				lhs: vec![Id(-2, "x"), Id(1, "y"), Id(2, "z")],
				rhs: vec![Sc(-3)],
			},
		]);

		#[rustfmt::skip]
		let expected = HashMap::from([
			("x", Ratio(2, 1)),
			("y", Ratio(3, 1)),
			("z", Ratio(-1, 1)),
		]);

		let actual = equation.solve().unwrap().into_inner();

		assert_eq!(actual, expected);
	}
}
