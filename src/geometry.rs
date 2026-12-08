//! Geometry primitives.
//!
//! Notably: [`V`], [`Pos`], [`Diff`], and shorthands such as [`Pos2`].

use core::cmp::{Ordering, Ordering::*, PartialOrd};
use core::error::Error;
use core::fmt;
use core::ops::{Add, AddAssign, Deref, Div, DivAssign, Index, Mul, MulAssign, Sub, SubAssign};
use core::str::FromStr;

use itertools::Itertools as _;
use thiserror::Error;

/// A scalar primitive. Implemented for integer types.
pub trait ScalarPrimitive:
	Copy
	+ Add<Self, Output = Self>
	+ AddAssign<Self>
	+ Div<Self, Output = Self>
	+ DivAssign<Self>
	+ Mul<Self, Output = Self>
	+ MulAssign<Self>
	+ Sub<Self, Output = Self>
	+ SubAssign<Self>
	+ Eq
	+ Ord
	+ PartialEq
	+ PartialOrd
{
}

impl<T> ScalarPrimitive for T where
	T: Copy
		+ Add<Self, Output = Self>
		+ AddAssign<Self>
		+ Div<Self, Output = Self>
		+ DivAssign<Self>
		+ Mul<Self, Output = Self>
		+ MulAssign<Self>
		+ Sub<Self, Output = Self>
		+ SubAssign<Self>
		+ Eq
		+ Ord
		+ PartialEq
		+ PartialOrd
{
}

/// A generic `n`-dimensional vector of type `T`.
///
/// Can be used for positions, (geometric) vectors, and so on.
#[expect(clippy::exhaustive_structs, reason = "geometric primitive")]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct V<T, const N: usize>(pub [T; N])
where
	T: ScalarPrimitive;

/// The item type of a [`Pos`].
///
/// `usize` might be more appropriate in some problems, but this means you can't
/// use [`Pos`] and [`Diff`] as a vector space.
type PosT = isize;

/// The item type of a [`Diff`].
///
/// Diffs can be negative, so this can't be `usize`.
type DiffT = isize;

/// A position in space.
#[expect(clippy::exhaustive_structs, reason = "geometric primitive")]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd)]
pub struct Pos<const N: usize>(pub V<PosT, N>);

/// 2D position.
pub type Pos2 = Pos<2>;

/// 3D position.
pub type Pos3 = Pos<3>;

/// A difference between positions.
#[expect(clippy::exhaustive_structs, reason = "geometric primitive")]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd)]
pub struct Diff<const N: usize>(pub V<DiffT, N>);

/// 2D difference.
pub type Diff2 = Diff<2>;

/// 3D difference.
pub type Diff3 = Diff<3>;

/// Error while parsing a V.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum VParseErr<ScalarE: Error> {
	/// The amount of fields was incorrect.
	#[error("incorrect number of fields, expected .expected")]
	IncorrectFields {
		/// How many fields we expected.
		expected: usize,
	},

	/// A scalar failed to parse.
	#[error("error while parsing a scalar: .0")]
	InvalidScalar(#[from] ScalarE),
}

////////////////////////////////////////
// impl *
////////////////////////////////////////

impl Diff<2> {
	/// Rotate this `Diff` clockwise.
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	pub fn rotate_clockwise(self) -> Self {
		Self(V([-self.0[1], self.0[0]]))
	}
}

////////////////////////////////////////
// impl Deref for *
////////////////////////////////////////

impl<T, const N: usize> Deref for V<T, N>
where
	T: ScalarPrimitive,
{
	type Target = [T; N];
	fn deref(&self) -> &[T; N] {
		&self.0
	}
}

impl<const N: usize> Deref for Pos<N> {
	type Target = V<PosT, N>;
	fn deref(&self) -> &V<PosT, N> {
		&self.0
	}
}

impl<const N: usize> Deref for Diff<N> {
	type Target = V<DiffT, N>;
	fn deref(&self) -> &V<DiffT, N> {
		&self.0
	}
}

////////////////////////////////////////
// impl Index for *
////////////////////////////////////////

impl<T, const N: usize> Index<usize> for V<T, N>
where
	T: ScalarPrimitive,
{
	type Output = T;
	#[expect(clippy::indexing_slicing, reason = "intended")]
	fn index(&self, index: usize) -> &T {
		&self.0[index]
	}
}

impl<const N: usize> Index<usize> for Pos<N> {
	type Output = PosT;
	#[expect(clippy::indexing_slicing, reason = "intended")]
	fn index(&self, index: usize) -> &PosT {
		&self.0.0[index]
	}
}



impl<const N: usize> Index<usize> for Diff<N> {
	type Output = DiffT;
	#[expect(clippy::indexing_slicing, reason = "intended")]
	fn index(&self, index: usize) -> &DiffT {
		&self.0.0[index]
	}
}


////////////////////////////////////////
// impl arithmetic operators for V
////////////////////////////////////////

impl<T, const N: usize> AddAssign<Self> for V<T, N>
where
	T: ScalarPrimitive,
{
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn add_assign(&mut self, rhs: Self) {
		for i in 0..N {
			self.0[i] += rhs.0[i];
		}
	}
}

impl<T, const N: usize> Add<Self> for V<T, N>
where
	T: ScalarPrimitive,
{
	type Output = Self;
	fn add(self, rhs: Self) -> Self {
		let mut res = self;
		res += rhs;
		res
	}
}

impl<T, const N: usize> SubAssign<Self> for V<T, N>
where
	T: ScalarPrimitive,
{
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn sub_assign(&mut self, rhs: Self) {
		for i in 0..N {
			self.0[i] -= rhs.0[i];
		}
	}
}

impl<T, const N: usize> Sub<Self> for V<T, N>
where
	T: ScalarPrimitive,
{
	type Output = Self;
	fn sub(self, rhs: Self) -> Self {
		let mut res = self;
		res -= rhs;
		res
	}
}

impl<T, const N: usize> MulAssign<T> for V<T, N>
where
	T: ScalarPrimitive,
{
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn mul_assign(&mut self, rhs: T) {
		for i in 0..N {
			self.0[i] *= rhs;
		}
	}
}

impl<T, const N: usize> Mul<T> for V<T, N>
where
	T: ScalarPrimitive,
{
	type Output = Self;
	fn mul(self, rhs: T) -> Self {
		Self(self.0.map(|x| x * rhs))
	}
}

impl<T, const N: usize> DivAssign<T> for V<T, N>
where
	T: ScalarPrimitive,
{
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn div_assign(&mut self, rhs: T) {
		for i in 0..N {
			self.0[i] /= rhs;
		}
	}
}

impl<T, const N: usize> Div<T> for V<T, N>
where
	T: ScalarPrimitive,
{
	type Output = Self;
	fn div(self, rhs: T) -> Self {
		Self(self.0.map(|x| x / rhs))
	}
}

impl<T, const N: usize> PartialOrd for V<T, N>
where
	T: ScalarPrimitive,
{
	/// `Some(Ord)` if and only if all item pairs compare `Ord`, `None` otherwise.
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		match (self.0.as_slice(), other.0.as_slice()) {
			([], []) => Some(Equal),
			([_, ..], []) | ([], [_, ..]) => unreachable!("self.len() == other.len()"),
			([head_l, tail_l @ ..], [head_r, tail_r @ ..]) => {
				let ord: Ordering = head_l.cmp(head_r);
				tail_l
					.iter()
					.zip(tail_r)
					.map(|(x, y)| x.cmp(y))
					.all(|o| o == ord)
					.then_some(ord)
			},
		}
	}
}

////////////////////////////////////////
// impl arithmetics for other types
////////////////////////////////////////

impl<const N: usize> AddAssign<Diff<N>> for Pos<N> {
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn add_assign(&mut self, rhs: Diff<N>) {
		for i in 0..N {
			self.0.0[i] = (self.0.0[i] as DiffT + rhs.0.0[i]) as PosT;
		}
	}
}

impl<const N: usize> Add<Diff<N>> for Pos<N> {
	type Output = Self;
	fn add(self, rhs: Diff<N>) -> Self {
		let mut res = self;
		res += rhs;
		res
	}
}

impl<const N: usize> SubAssign<Diff<N>> for Pos<N> {
	#[expect(clippy::indexing_slicing, reason = "known-len arrays")]
	fn sub_assign(&mut self, rhs: Diff<N>) {
		for i in 0..N {
			self.0.0[i] = (self.0.0[i] as DiffT - rhs.0.0[i]) as PosT;
		}
	}
}

impl<const N: usize> Sub<Diff<N>> for Pos<N> {
	type Output = Self;
	fn sub(self, rhs: Diff<N>) -> Self {
		let mut res = self;
		res -= rhs;
		res
	}
}

impl<const N: usize> Sub<Self> for Pos<N> {
	type Output = Diff<N>;
	fn sub(self, rhs: Self) -> Diff<N> {
		Diff(V(
			self.0.0
				.into_iter()
				.zip(rhs.0.0)
				.map(|(x, y)| x as DiffT - y as DiffT)
				.collect_array()
				.expect("lens are identical and unchanged")
		))
	}
}

impl<const N: usize> Mul<PosT> for Pos<N> {
	type Output = Self;
	fn mul(self, rhs: PosT) -> Self {
		Self(self.0 * rhs)
	}
}

impl<const N: usize> MulAssign<PosT> for Pos<N> {
	fn mul_assign(&mut self, rhs: PosT) {
		self.0 *= rhs;
	}
}

impl<const N: usize> Div<PosT> for Pos<N> {
	type Output = Self;
	fn div(self, rhs: PosT) -> Self {
		Self(self.0 / rhs)
	}
}

impl<const N: usize> DivAssign<PosT> for Pos<N> {
	fn div_assign(&mut self, rhs: PosT) {
		self.0 /= rhs;
	}
}

impl<const N: usize> Mul<DiffT> for Diff<N> {
	type Output = Self;
	fn mul(self, rhs: DiffT) -> Self {
		Self(self.0 * rhs)
	}
}

impl<const N: usize> MulAssign<DiffT> for Diff<N> {
	fn mul_assign(&mut self, rhs: DiffT) {
		self.0 *= rhs;
	}
}

impl<const N: usize> Div<DiffT> for Diff<N> {
	type Output = Self;
	fn div(self, rhs: DiffT) -> Self {
		Self(self.0 / rhs)
	}
}

impl<const N: usize> DivAssign<DiffT> for Diff<N> {
	fn div_assign(&mut self, rhs: DiffT) {
		self.0 /= rhs;
	}
}

////////////////////////////////////////
// impl From for *
////////////////////////////////////////

impl<T, const N: usize> From<[T; N]> for V<T, N>
where
	T: ScalarPrimitive,
{
	fn from(x: [T; N]) -> Self {
		Self(x)
	}
}

impl<const N: usize> From<[PosT; N]> for Pos<N> {
	fn from(x: [PosT; N]) -> Self {
		Self(V(x))
	}
}

impl<const N: usize> From<[DiffT; N]> for Diff<N> {
	fn from(x: [DiffT; N]) -> Self {
		Self(V(x))
	}
}

////////////////////////////////////////
// impl Display for *
////////////////////////////////////////

impl<T, const N: usize> fmt::Display for V<T, N>
where
	T: ScalarPrimitive + fmt::Display,
{
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self.0.as_slice() {
			[] => Ok(()),
			[head @ .., tail] => {
				for i in head {
					write!(f, "{i},")?;
				}
				write!(f, "{tail}")
			},
		}
	}
}

impl<const N: usize> fmt::Display for Pos<N> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}", self.0)
	}
}

impl<const N: usize> fmt::Display for Diff<N> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}", self.0)
	}
}

////////////////////////////////////////
// impl FromStr for *
////////////////////////////////////////

impl<T, const N: usize> FromStr for V<T, N>
where
	T: ScalarPrimitive + FromStr,
	T::Err: Error + Clone,
{
	type Err = VParseErr<T::Err>;
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let res_arr: [Result<T, _>; N] = s
			.split(',')
			.map(|n| n.parse())
			.collect_array()
			.ok_or(VParseErr::IncorrectFields { expected: N })?;

		// annoyingly, collect_array won't let us collect into
		// Result<[T; N], _>, so we check the result before mapping
		for i in &res_arr {
			if let Err(e) = i {
				return Err(e.clone().into());
			}
		}

		Ok(Self(
			res_arr.map(|x| x.expect("we just checked for errors")),
		))
	}
}

impl<const N: usize> FromStr for Pos<N> {
	type Err = VParseErr<<PosT as FromStr>::Err>;
	fn from_str(s: &str) -> Result<Self, VParseErr<<PosT as FromStr>::Err>> {
		Ok(Self(s.parse()?))
	}
}

impl<const N: usize> FromStr for Diff<N> {
	type Err = VParseErr<<DiffT as FromStr>::Err>;
	fn from_str(s: &str) -> Result<Self, VParseErr<<DiffT as FromStr>::Err>> {
		Ok(Self(s.parse()?))
	}
}
