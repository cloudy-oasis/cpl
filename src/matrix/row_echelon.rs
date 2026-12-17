//! Reduced row echelon form matrices.

use crate::math::{Ratio, Scalar};
use crate::matrix::Matrix;

use core::cmp::Ordering;
use core::ops::Deref;

use thiserror::Error;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A matrix in reduced row echelon form, including the augmented column.
///
/// The following invariants are upheld:
///
/// - This matrix has len `[n, n + 1]` (the augmented column is included);
/// - Each row has two maybe-non-zero (non-[`Scalar::ADD_IDENTITY`]) cells:
///   the last cell, and its "echelon cell", which is always 1
///   ([`Scalar::MUL_IDENTITY`]), if it has one;
/// - The "echelon cells" of rows are always further right than those of
///   previous rows;
/// - Rows without "echelon cells" are always at the bottom.
#[derive(Clone, Debug)]
pub struct RowEchelon<Sc>(Matrix<Ratio<Sc>, 2>)
where
	Sc: Scalar;

/// Error while reducing a matrix using Gaussian elimination.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum ReductionErr {
	/// Matrix len is incorrect for gaussian reduction.
	#[error("incorrect len for gaussian reduction: expected [n, n + 1], got .0")]
	IncorrectLen([usize; 2]),
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Sc> RowEchelon<Sc>
where
	Sc: Scalar,
{
	/// Build the reduced row echelon form of this matrix using gaussian elimination.
	///
	/// This uses a two-step process:
	///
	/// - First, convert the matrix to a triangular matrix, top-down;
	/// + Then, convert it to reduced row echelon form, bottom-up.
	///
	/// Ratios are simplified before each step and at the end of the reduction
	/// to avoid large coefficients.
	pub fn build_gauss_reduce(mut matrix: Matrix<Ratio<Sc>, 2>) -> Result<Self, ReductionErr> {
		let matrix_len = matrix.len();

		if matrix_len[0] + 1 != matrix_len[1] {
			return Err(ReductionErr::IncorrectLen(matrix_len));
		}

		matrix.sort_rows_by(Self::cmp_rows);

		// 1. convert this to a triangular matrix.
		//    for each row, we'll:
		//    1. get its leading nonzero entry ("echelon cell")
		//    2. reduce that entry to 1
		//    3. subtract this row from further rows to zero the rest of the
		//       column
		for ref_y in 0..(matrix_len[0]) {
			// 1. get this row's leading nonzero entry ("echelon cell")
			let ref_row = matrix
				.nth_row_mut(ref_y)
				.expect("iterating through right len");
			let Some((echelon_col, ref_sc)) = Self::get_leading(ref_row) else {
				// this row is completely zeroed, so we've reduced the matrix
				// to a triangular matrix
				break;
			};

			// 2. reduce that entry to 1
			Self::div_assign_row(ref_row, ref_sc);
			// simplify to avoid issues with large nums/denoms
			Self::simplify_row(ref_row);
			// ...and clone to drop the exclusive ref to the matrix
			let ref_row = ref_row.to_vec();

			// 3. subtract this row from further rows to zero the rest of the
			//    column
			for sub_y in (ref_y + 1)..(matrix_len[0]) {
				let sub_row: &mut [Ratio<Sc>] = matrix
					.nth_row_mut(sub_y)
					.expect("iterating through right len");
				let sub_sc = *sub_row
					.get(echelon_col)
					.expect("index should be in range because it is in range of another row");
				// we should actually use sub_sc / ref_sc, but we just set
				// ref_sc to 1 in step 1.2 so this is correct
				Self::sub_assign_mul_row(sub_row, &ref_row, sub_sc);
			}
		}

		// 2. we now have an upper triangular matrix whose leading coefs are
		//    all zero. we will now zero all non-leading coefficients (except
		//    the augmented column). for each row:
		//    1. get its leading nonzero entry ("echelon cell")
		//    2. subtract this row from further rows to zero the rest of the
		//       column
		//
		// we'll be doing this bottom-up rather than top-down, since we want
		// to go from right to left.
		for ref_y in (0..matrix_len[0]).rev() {
			// 1. get this row's leading nonzero entry ("echelon cell")
			let ref_row = matrix
				.nth_row_mut(ref_y)
				.expect("row was checked to be in range");
			Self::simplify_row(ref_row);
			let Some((echelon_col, _)) = Self::get_leading(ref_row) else {
				// we haven't reached non-zero rows yet
				continue;
			};
			let ref_row = ref_row.to_vec();

			// 2. subtract this row from further rows to zero the rest of the
			//    column
			for sub_y in 0..ref_y {
				let sub_row: &mut [Ratio<Sc>] = matrix
					.nth_row_mut(sub_y)
					.expect("row was checked to be in range");
				let mul = *sub_row
					.get(echelon_col)
					.expect("index should be in range because it is in range of another row");
				Self::sub_assign_mul_row(sub_row, &ref_row, mul);
			}
		}

		for row in matrix.rows_mut() {
			Self::simplify_row(row);
		}

		Ok(Self(matrix))
	}

	/// Get the value for a specific column.
	///
	/// I.E., "get a variable's rhs".
	pub fn value_for_col(&self, x: usize) -> Option<Ratio<Sc>> {
		self.0
			.rows()
			.find(|row| row.get(x).is_some_and(|x| *x != Ratio::ADD_IDENTITY))
			.map(|row| {
				*row.last()
					.expect("row is at least 1 because of row echelon shape")
			})
	}

	/// Consume this to get the inner matrix.
	pub fn into_inner(self) -> Matrix<Ratio<Sc>, 2> {
		self.0
	}

	/// Subtract one row, multiplied by a ratio, to another.
	fn sub_assign_mul_row(lhs: &mut [Ratio<Sc>], rhs: &[Ratio<Sc>], ratio: Ratio<Sc>) {
		for (i, j) in lhs.iter_mut().zip(rhs.iter()) {
			*i -= *j * ratio;
		}
	}

	/// Divide a row by a ratio.
	fn div_assign_row(lhs: &mut [Ratio<Sc>], rhs: Ratio<Sc>) {
		for i in lhs {
			*i /= rhs;
		}
	}

	/// Simplify a row's fractions.
	fn simplify_row(row: &mut [Ratio<Sc>]) {
		for i in row {
			*i = i.simplify();
		}
	}

	/// Get a row's leading entry ("echelon cell").
	///
	/// Ignores the augmented column.
	fn get_leading(row: &[Ratio<Sc>]) -> Option<(usize, Ratio<Sc>)> {
		row.iter()
			.copied()
			.enumerate()
			// ignore the augmented column
			.take(row.len() - 1)
			.find(|(_, sc)| *sc != Ratio::ADD_IDENTITY)
	}

	/// Compare two rows according to their first nonzero cell.
	///
	/// Rows with leftmost nonzero cells are ordered first.
	fn cmp_rows(lhs: &[Ratio<Sc>], rhs: &[Ratio<Sc>]) -> Ordering {
		lhs.iter()
			.position(|x| *x != Ratio::ADD_IDENTITY)
			.unwrap_or(usize::MAX)
			.cmp(
				&rhs.iter()
					.position(|x| *x != Ratio::ADD_IDENTITY)
					.unwrap_or(usize::MAX),
			)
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

#[cfg(test)]
mod test {
	use super::*;
	use crate::matrix::Matrix;

	#[test]
	fn div_assign_row() {
		let row = &mut [Ratio(2, 1), Ratio(2, 2), Ratio(2, 3)];
		let div = Ratio(3, 1);
		let res = &[Ratio(2, 3), Ratio(1, 3), Ratio(2, 9)];

		RowEchelon::div_assign_row(row, div);

		assert_eq!(row, res);
	}

	#[test]
	fn sub_assign_mul_row() {
		let lhs = &mut [Ratio(2, 1), Ratio(1, 1), Ratio(1, 2)];
		let rhs = &[Ratio(2, 1), Ratio(1, 2), Ratio(1, 4)];
		let div = Ratio(3, 1);
		let res = &[Ratio(-4, 1), Ratio(-1, 2), Ratio(-1, 4)];

		RowEchelon::sub_assign_mul_row(lhs, rhs, div);

		assert_eq!(lhs, res);
	}

	#[test]
	fn gauss_reduce() {
		let matrix = Matrix::from_components(
			[3, 4],
			&[
				Ratio(2, 1),
				Ratio(1, 1),
				Ratio(-1, 1),
				Ratio(8, 1),
				Ratio(-3, 1),
				Ratio(-1, 1),
				Ratio(2, 1),
				Ratio(-11, 1),
				Ratio(-2, 1),
				Ratio(1, 1),
				Ratio(2, 1),
				Ratio(-3, 1),
			],
		)
		.unwrap();

		let expected = Matrix::from_components(
			[3, 4],
			&[
				Ratio(1, 1),
				Ratio(0, 1),
				Ratio(0, 1),
				Ratio(2, 1),
				Ratio(0, 1),
				Ratio(1, 1),
				Ratio(0, 1),
				Ratio(3, 1),
				Ratio(0, 1),
				Ratio(0, 1),
				Ratio(1, 1),
				Ratio(-1, 1),
			],
		)
		.unwrap();

		let actual = RowEchelon::build_gauss_reduce(matrix).unwrap();
		assert_eq!(actual.into_inner(), expected);
	}
}
