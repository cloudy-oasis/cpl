//! `n`-dimensional matrices, backed by [`Vec`]s.

#![cfg(feature = "std")]

extern crate alloc;

use crate::math::Scalar;

use core::cmp::Ordering;
use core::error::Error;
use core::iter;
use core::ops::{Index, IndexMut};
use core::ptr::copy_nonoverlapping;
use core::str::{FromStr, pattern::Pattern};

use alloc::vec::Vec;

use itertools::Itertools as _;
use thiserror::Error;

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// An `n`-dimension matrix, backed by a [`Vec`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Matrix<T, const N: usize> {
	/// The dimensions of the matrix.
	len: [usize; N],

	/// Index offsets, to make computing indices faster.
	offsets: [usize; N],

	/// Inner data.
	vec: Vec<T>,
}

/// Error while parsing a matrix.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum ParseErr<E>
where
	E: Error,
{
	/// Error while parsing a cell.
	#[error("error while parsing cell .coords: .err")]
	CellErr {
		/// Coordinates of the cell.
		coords: [usize; 2],
		/// Error encountered.
		#[source]
		err:    E,
	},

	/// Rows have mismatched lens (i.e., matrix is not rectangular).
	#[error("mismatched row lens: expected .expected, got .expected")]
	MismatchedRowLens {
		/// How long lines were so far.
		expected: usize,
		/// How long the unexpected len was.
		got:      usize,
	},
}

/// Error while reducing a matrix using Gaussian elimination.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum ReductionErr {}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<T, const N: usize> Matrix<T, N> {
	/// Build a matrix with no cells. At least one dim must be zero.
	pub fn build_empty(dims: [usize; N]) -> Option<Self> {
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
	T: Clone,
{
	/// Build a matrix from its contents.
	pub fn from_components(dims: [usize; N], cells: &[T]) -> Option<Self> {
		(dims.iter().product::<usize>() == cells.len()).then(|| Self {
			len:     dims,
			offsets: Self::offsets_from_len(dims),
			vec:     cells.to_vec(),
		})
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

	/// Get this matrix's rows mutably.
	pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut [T]> {
		self.vec.chunks_mut(self.len[1])
	}

	/// Swap two rows.
	pub fn swap_rows(&mut self, x: usize, y: usize) -> Option<()> {
		if x == y {
			return None;
		}

		let x = self.real_index([x, 0])?;
		let y = self.real_index([y, 0])?;

		let x_ptr = &mut self[x] as *mut T;
		let y_ptr = &mut self[y] as *mut T;

		let row_len = self.len[1];

		// safety:
		//
		// - pointers point to two separate rows (x != y);
		// - pointers point to valid rows (their indices are checked);
		// - we move exactly one row len each time.
		// - the buffer is also allocated for one row len
		// therefore, pointers are valid and do not overlap.
		//
		// additionally, the buffer is dropped without being read, so this
		// is fine to use on T: !Copy.
		unsafe {
			let mut buf = Vec::with_capacity(row_len);
			let buf_ptr: *mut T = buf.as_mut_ptr();
			copy_nonoverlapping(x_ptr, buf_ptr, row_len);
			copy_nonoverlapping(y_ptr, x_ptr, row_len);
			copy_nonoverlapping(buf_ptr, y_ptr, row_len);
			drop(buf);
		}

		Some(())
	}

	/// Sort rows by a given order.
	#[expect(clippy::indexing_slicing, reason = "indices are known to be ok")]
	pub fn sort_rows_by<F>(&mut self, mut ord: F)
	where
		F: FnMut(&[T], &[T]) -> Ordering,
	{
		let mut rows: Vec<(usize, &[T])> = self.rows().enumerate().collect();
		rows.sort_by(|(_, l), (_, r)| ord(l, r));
		let rows: Vec<usize> = rows.into_iter().map(|(i, _)| i).collect();
		// copy sort from rows to self
		let mut row = 0;
		while row < self.len[0] {
			if rows[row] != row {
				self.swap_rows(row, rows[row])
					.expect("swapping rows failed despite checking conditions");
			} else {
				row += 1;
			}
		}
	}

	/// Parse from a string where each character represents a cell.
	///
	/// ```
	/// use cpl::matrix::Matrix;
	///
	/// # use thiserror::Error;
	///
	/// #[derive(Clone, Copy, Debug, Eq, PartialEq)]
	/// enum Cell {
	///     Empty,
	///     Filled,
	/// }
	///
	/// use Cell::{Empty, Filled};
	///
	/// # #[derive(Error)]
	/// #[derive(Clone, Copy, Debug)]
	/// # #[error("error while parsing cell")]
	/// struct CellParseErr;
	///
	/// // impl Error for CellParseErr...
	///
	/// fn parse(c: char) -> Result<Cell, CellParseErr> {
	///     match c {
	///         '.' => Ok(Empty),
	///         '#' => Ok(Filled),
	///         _ => Err(CellParseErr),
	///     }
	/// }
	///
	/// let s = ".#.\n#.#\n.#.\n";
	/// let parsed = Matrix::parse_from_chars(s, parse).unwrap();
	/// let from_array = Matrix::from_components(
	///         [3, 3],
	///         &[
	///             Empty,  Filled, Empty,
	///             Filled, Empty,  Filled,
	///             Empty,  Filled, Empty,
	///         ],
	///     )
	///     .unwrap();
	///
	/// assert_eq!(parsed, from_array);
	/// ```
	pub fn parse_from_chars<E, P>(s: &str, mut parse: P) -> Result<Self, ParseErr<E>>
	where
		E: Error,
		P: FnMut(char) -> Result<T, E>,
	{
		let lines = s
			.lines()
			.enumerate()
			.map(|(y, line)| {
				line.chars()
					.enumerate()
					.map(|(x, c)| {
						parse(c).map_err(|e| ParseErr::CellErr {
							coords: [y, x],
							err:    e,
						})
					})
					.collect::<Result<Vec<T>, ParseErr<E>>>()
			})
			.collect::<Result<Vec<Vec<T>>, ParseErr<E>>>()?;

		let y = lines.len();
		if y == 0 {
			return Ok(Self {
				len:     [0, 0],
				offsets: [0, 0],
				vec:     Vec::new(),
			});
		}
		let x = lines
			.iter()
			.map(|l| l.len())
			.all_equal_value()
			.map_err(|e| {
				let [expected, got] = e.0.expect("already returned if there are no values");
				ParseErr::MismatchedRowLens { expected, got }
			})?;

		Ok(Self {
			len:     [y, x],
			offsets: Self::offsets_from_len([y, x]),
			vec:     lines.into_iter().flatten().collect(),
		})
	}
}

impl<T> Matrix<T, 2>
where
	T: Scalar,
{
	/// Reduce this matrix to reduced row echelon form using gaussian elimination.
	pub fn gauss_reduce(&mut self) -> Result<(), ReductionErr> {
		// sort lines by leftmost non-zero column (leftmost comes first)
		self.sort_rows_by(|l, r| {
			l.iter()
				.position(|x| *x != T::ADD_IDENTITY)
				.unwrap_or(usize::MAX)
				.cmp(
					&r.iter()
						.position(|x| *x != T::ADD_IDENTITY)
						.unwrap_or(usize::MAX)
					)
		});

		todo!()
	}
}

impl<T> Matrix<T, 2>
where
	T: FromStr,
	<T as FromStr>::Err: Error,
{
	/// Parse a matrix from lines and a way to split them.
	///
	/// ```
	/// use cpl::matrix::Matrix;
	///
	/// let s = "0 1 2\n3 4 5\n6 7 8\n";
	/// let parsed = Matrix::<i32, 2>::parse_from_split(s, ' ').unwrap();
	/// let from_array = Matrix::from_components(
	///         [3, 3],
	///         &[
	///             0, 1, 2,
	///             3, 4, 5,
	///             6, 7, 8,
	///         ],
	///     )
	///     .unwrap();
	///
	/// assert_eq!(parsed, from_array)
	/// ```
	pub fn parse_from_split<P>(s: &str, pat: P) -> Result<Self, ParseErr<T::Err>>
	where
		// not perfect, but as of today all Pattern types are also Copy
		P: Pattern + Copy,
	{
		let lines = s
			.lines()
			.enumerate()
			.map(|(y, line)| {
				line.split(pat)
					.enumerate()
					.map(|(x, s)| {
						s.parse::<T>().map_err(|e| ParseErr::CellErr {
							coords: [y, x],
							err:    e,
						})
					})
					.collect::<Result<Vec<T>, ParseErr<T::Err>>>()
			})
			.collect::<Result<Vec<Vec<T>>, ParseErr<T::Err>>>()?;

		let y = lines.len();
		if y == 0 {
			return Ok(Self {
				len:     [0, 0],
				offsets: [0, 0],
				vec:     Vec::new(),
			});
		}
		let x = lines
			.iter()
			.map(|l| l.len())
			.all_equal_value()
			.map_err(|e| {
				let [expected, got] = e.0.expect("already returned if there are no values");
				ParseErr::MismatchedRowLens { expected, got }
			})?;

		Ok(Self {
			len:     [y, x],
			offsets: Self::offsets_from_len([y, x]),
			vec:     lines.into_iter().flatten().collect(),
		})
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

////////////////////////////////////////
// tests
////////////////////////////////////////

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
