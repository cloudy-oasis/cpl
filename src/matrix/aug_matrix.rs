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
