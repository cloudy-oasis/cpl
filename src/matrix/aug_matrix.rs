//! Augmented matrix for Gaussian elimination.

extern crate alloc;

use crate::matrix::Matrix;

use alloc::vec::Vec;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A 2-dimensional augmented matrix, e.g. for equation systems.
#[derive(Clone, Debug)]
pub struct AugmentedMatrix2<T> {
	/// The matrix.
	matrix: Matrix<T, 2>,

	/// The augmented vector.
	aug_col: Vec<T>,
}

impl<T> AugmentedMatrix2<T> {
	/// Build an augmented matrix from a matrix and its augmented column.
	pub fn build(matrix: Matrix<T, 2>, aug_col: Vec<T>) -> Option<Self> {
		(matrix.len()[0] == aug_col.len())
			.then_some(Self { matrix, aug_col })
	}

	/// This matrix's lines.
	pub fn lines(&self) -> impl Iterator<Item = (&[T], &T)> {
		self.matrix
			.lines()
			.zip(self.aug_col.iter())
	}
}
