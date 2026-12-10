//! `n`-dimensional matrices, backed by [`Vec`]s.

#![cfg(feature = "std")]
#![expect(dead_code, reason = "TODO")]
#![expect(unused_variables, reason = "TODO")]

extern crate alloc;

use core::iter;
use core::ops::{Index, IndexMut};

use alloc::vec::Vec;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// An `n`-dimension matrix, backed by a [`Vec`].
#[derive(Clone, Debug)]
pub struct Matrix<T, const N: usize> {
	/// The dimensions of the matrix.
	len: [usize; N],

	/// Inner data.
	vec: Vec<T>,
}

/// A 2-dimensional augmented matrix, e.g. for equation systems.
#[derive(Clone, Debug)]
pub struct AugmentedMatrix2<T> {
	/// The matrix.
	matrix:  Matrix<T, 2>,
	/// The augmented vector.
	aug_col: Vec<T>,
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<T, const N: usize> Matrix<T, N> {
	/// Build a matrix with no cells. At least one dim must be zero.
	pub fn build_empty_matrix(dims: [usize; N]) -> Option<Self> {
		(dims.iter().product::<usize>() == 0).then_some(Self {
			len: dims,
			vec: Vec::new(),
		})
	}

	/// Get this matrix's dimensions.
	pub fn len(&self) -> [usize; N] {
		self.len
	}
}

impl<T, const N: usize> Matrix<T, N>
where
	T: Clone + Default,
{
	/// Build a matrix of `T::default()`.
	pub fn build_default(dims: [usize; N]) -> Self {
		Self {
			len: dims,
			vec: iter::repeat_n(T::default(), dims.iter().product()).collect(),
		}
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<T, const N: usize> Index<usize> for Matrix<T, N> {
	type Output = T;
	fn index(&self, index: usize) -> &T {
		todo!()
	}
}

impl<T, const N: usize> IndexMut<usize> for Matrix<T, N> {
	fn index_mut(&mut self, index: usize) -> &mut T {
		todo!()
	}
}

impl<T, const N: usize> Index<[usize; N]> for Matrix<T, N> {
	type Output = T;
	fn index(&self, index: [usize; N]) -> &T {
		todo!()
	}
}

impl<T, const N: usize> IndexMut<[usize; N]> for Matrix<T, N> {
	fn index_mut(&mut self, index: [usize; N]) -> &mut T {
		todo!()
	}
}
