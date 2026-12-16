//! Reduced row echelon form matrices.

use crate::math::{Ratio, Scalar};
use crate::matrix::Matrix;

use core::ops::Deref;

use thiserror::Error;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A matrix in reduced row echelon form (newtype).
///
/// The following invariants are upheld:
///
/// - This matrix has len `[n, n + 1]`;
/// - Each row has up to two non-zero (non-[`Scalar::ADD_IDENTITY`]) cells:
///   the last cell, and its "echelon cell", which is always 1
///   ([`Scalar::MUL_IDENTITY`]).
#[derive(Clone, Debug)]
pub struct RowEchelon<Sc>(Matrix<Ratio<Sc>, 2>)
where
	Sc: Scalar;

/// Error while reducing a matrix using Gaussian elimination.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum ReductionErr {}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Sc> RowEchelon<Sc>
where
	Sc: Scalar,
{
	/// Reduce this matrix to reduced row echelon form using gaussian elimination.
	pub fn build_gauss_reduce(mut matrix: Matrix<Sc, 2>) -> Result<Self, ReductionErr> {
		// sort lines by leftmost non-zero column (leftmost comes first)
		matrix.sort_rows_by(|l, r| {
			l.iter()
				.position(|x| *x != Sc::ADD_IDENTITY)
				.unwrap_or(usize::MAX)
				.cmp(
					&r.iter()
						.position(|x| *x != Sc::ADD_IDENTITY)
						.unwrap_or(usize::MAX),
				)
		});

		todo!()
	}

	/// Consume this to get the inner matrix.
	pub fn into_inner(self) -> Matrix<Ratio<Sc>, 2> {
		self.0
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Sc> Deref for RowEchelon<Sc>
where
	Sc: Scalar,
{
	type Target = Matrix<Ratio<Sc>, 2>;
	fn deref(&self) -> &Matrix<Ratio<Sc>, 2> {
		&self.0
	}
}
