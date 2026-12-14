//! `n`-dimensional matrices, backed by [`Vec`]s.

#![cfg(feature = "std")]

mod aug_matrix;

pub use aug_matrix::AugmentedMatrix2;

extern crate alloc;

use core::iter;
use core::ops::{Index, IndexMut};

use alloc::vec::Vec;

use itertools::Itertools as _;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// An `n`-dimension matrix, backed by a [`Vec`].
#[derive(Clone, Debug)]
pub struct Matrix<T, const N: usize> {
	/// The dimensions of the matrix.
	len: [usize; N],

	/// Index offsets, to make computing indices faster.
	offsets: [usize; N],

	/// Inner data.
	vec: Vec<T>,
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<T, const N: usize> Matrix<T, N> {
	/// Build a matrix with no cells. At least one dim must be zero.
	pub fn build_empty_matrix(dims: [usize; N]) -> Option<Self> {
		(dims.iter().product::<usize>() == 0).then_some(Self {
			len:     dims,
			offsets: Self::offsets_from_len(dims),
			vec:     Vec::new(),
		})
	}

	/// Get this matrix's dimensions.
	pub fn len(&self) -> [usize; N] {
		self.len
	}

	/// Calculate this matrix's offsets from its length.
	fn offsets_from_len(xs: [usize; N]) -> [usize; N] {
		// if we don't check this, we might get stuff like [0, 0, 1] if
		// rightmost dims aren't zero
		if xs.contains(&0) {
			[0; N]
		} else {
			let mut offsets = xs
				.iter()
				.rev()
				.scan(1, |product, len| {
					let dim = *product;
					*product *= len;
					Some(dim)
				})
				.collect_array()
				.expect("this scan does not change iterator len");
			offsets.reverse();
			offsets
		}
	}

	/// Get the real index this points to.
	fn real_index(&self, index: [usize; N]) -> Option<usize> {
		self.offsets
			.iter()
			.zip(self.len)
			.zip(index)
			.map(|((offset, dim), index)| (dim > index).then_some(offset * index))
			.sum()
	}
}

impl<T, const N: usize> Matrix<T, N>
where
	T: Clone + Default,
{
	/// Build a matrix of `T::default()`.
	pub fn build_default(dims: [usize; N]) -> Self {
		Self {
			len:     dims,
			offsets: Self::offsets_from_len(dims),
			vec:     iter::repeat_n(T::default(), dims.iter().product()).collect(),
		}
	}
}

impl<T> Matrix<T, 2> {
	/// This matrix's item, grouped by first dim.
	pub fn rows(&self) -> impl Iterator<Item = &[T]> {
		self.vec.chunks(self.len[1])
	}

	/// Push a row, if it has the right len.
	pub fn push_row(&mut self, _row: &[T]) -> Option<()> {
		todo!()
		// if row.len() == self.len[1] {
		// 	self.vec.extend(row);
		// 	self.len[1] += 1;
		// 	todo!()
		// }
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

#[expect(clippy::indexing_slicing, reason = "implementing Index")]
impl<T, const N: usize> Index<usize> for Matrix<T, N> {
	type Output = T;
	fn index(&self, index: usize) -> &T {
		&self.vec[index]
	}
}

#[expect(clippy::indexing_slicing, reason = "implementing Index")]
impl<T, const N: usize> IndexMut<usize> for Matrix<T, N> {
	fn index_mut(&mut self, index: usize) -> &mut T {
		&mut self.vec[index]
	}
}

#[expect(clippy::panic, clippy::indexing_slicing, reason = "implementing Index")]
impl<T, const N: usize> Index<[usize; N]> for Matrix<T, N> {
	type Output = T;
	fn index(&self, index: [usize; N]) -> &T {
		let Some(index) = self.real_index(index) else {
			panic!(
				"index out of bounds: indexed {index:?} but matrix dims are {:?}",
				self.len
			)
		};

		&self.vec[index]
	}
}

#[expect(clippy::panic, clippy::indexing_slicing, reason = "implementing Index")]
impl<T, const N: usize> IndexMut<[usize; N]> for Matrix<T, N> {
	fn index_mut(&mut self, index: [usize; N]) -> &mut T {
		let Some(index) = self.real_index(index) else {
			panic!(
				"index out of bounds: indexed {index:?} but matrix dims are {:?}",
				self.len
			)
		};

		&mut self.vec[index]
	}
}

#[cfg(test)]
mod test {
	use super::Matrix;

	#[test]
	fn offsets() {
		assert_eq!(Matrix::<usize, 3>::offsets_from_len([4, 3, 2]), [6, 2, 1]);
		assert_eq!(Matrix::<usize, 3>::offsets_from_len([4, 3, 0]), [0, 0, 0]);
		assert_eq!(Matrix::<usize, 3>::offsets_from_len([0, 0, 5]), [0, 0, 0]);
	}

	#[test]
	fn real_index() {
		let matrix: Matrix<usize, 3> = Matrix::build_default([4, 3, 2]);
		assert_eq!(matrix.real_index([0, 0, 0]), Some(0));

		// first dim
		assert_eq!(matrix.real_index([0, 0, 1]), Some(1));
		assert_eq!(matrix.real_index([0, 0, 2]), None);

		// middle dim
		assert_eq!(matrix.real_index([0, 1, 0]), Some(2));
		assert_eq!(matrix.real_index([0, 2, 0]), Some(4));
		assert_eq!(matrix.real_index([0, 3, 0]), None);

		// last dim
		assert_eq!(matrix.real_index([1, 0, 0]), Some(6));
		assert_eq!(matrix.real_index([3, 0, 0]), Some(18));
		assert_eq!(matrix.real_index([4, 0, 0]), None);

		// first & second dims
		assert_eq!(matrix.real_index([0, 1, 1]), Some(3));
		assert_eq!(matrix.real_index([0, 1, 2]), None);
		assert_eq!(matrix.real_index([0, 2, 1]), Some(5));
		assert_eq!(matrix.real_index([0, 2, 2]), None);
		assert_eq!(matrix.real_index([0, 3, 1]), None);
		assert_eq!(matrix.real_index([0, 3, 2]), None);

		// second & third dims
		assert_eq!(matrix.real_index([1, 0, 1]), Some(7));
		assert_eq!(matrix.real_index([1, 0, 2]), None);
		assert_eq!(matrix.real_index([3, 0, 1]), Some(19));
		assert_eq!(matrix.real_index([3, 0, 2]), None);
		assert_eq!(matrix.real_index([4, 0, 0]), None);
		assert_eq!(matrix.real_index([4, 0, 0]), None);

		// all dims
		assert_eq!(matrix.real_index([1, 1, 1]), Some(9));
		assert_eq!(matrix.real_index([1, 1, 2]), None);
		assert_eq!(matrix.real_index([1, 2, 1]), Some(11));
		assert_eq!(matrix.real_index([1, 3, 1]), None);
		assert_eq!(matrix.real_index([2, 1, 1]), Some(15));
		assert_eq!(matrix.real_index([2, 1, 2]), None);
		assert_eq!(matrix.real_index([2, 2, 1]), Some(17));
		assert_eq!(matrix.real_index([1, 2, 1]), Some(11));
		assert_eq!(matrix.real_index([3, 2, 1]), Some(23));
		assert_eq!(matrix.real_index([3, 2, 2]), None);
	}
}
