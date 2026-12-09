//! Geometry primitives.
//!
//! Notably: [`V`], [`Pos`], [`Diff`].

#![expect(clippy::indexing_slicing, reason = "known-len arrays")]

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

/// A difference between positions.
#[expect(clippy::exhaustive_structs, reason = "geometric primitive")]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd)]
pub struct Diff<const N: usize>(pub V<DiffT, N>);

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
// macros
////////////////////////////////////////

/// Shorthand to create a [`V`].
///
/// ```
/// use cpl::v;
/// use cpl::geometry::V;
///
/// let v = v![3, 5, 0];
///
/// assert_eq!(v, V::from([3, 5, 0]));
/// ```
#[macro_export]
macro_rules! v {
	() => {
		cpl::geometry::V([])
	};
	($($e:expr),+) => {
		cpl::geometry::V([$($e),+])
	}
}

/// Shorthand to create a [`Pos`].
///
/// ```
/// use cpl::{diff, pos};
/// use cpl::geometry::{Diff, Pos};
///
/// let origin = pos![0, 0];
/// let diff = diff![2, 3];
///
/// assert_eq!(origin + diff, Pos::from([2, 3]));
/// ```
#[macro_export]
macro_rules! pos {
	() => {
		cpl::geometry::Pos(cpl::geometry::V([]))
	};
	($($e:expr),+) => {
		cpl::geometry::Pos(cpl::geometry::V([$($e),+]))
	}
}

/// Shorthand to create a [`Diff`].
///
/// ```
/// use cpl::{diff, pos};
/// use cpl::geometry::{Diff, Pos};
///
/// let origin = pos![0, 0];
/// let diff = diff![2, 3];
///
/// assert_eq!(origin + diff, Pos::from([2, 3]));
/// ```
#[macro_export]
macro_rules! diff {
	() => {
		cpl::geometry::Diff(cpl::geometry::V([]))
	};
	($($e:expr),+) => {
		cpl::geometry::Diff(cpl::geometry::V([$($e),+]))
	}
}

////////////////////////////////////////
// constants
////////////////////////////////////////

/// Origin of a 3-dimensional space.
pub const ORIGIN_2D: Pos<2> = Pos(V([0, 0]));

/// Origin of a 3-dimensional space.
pub const ORIGIN_3D: Pos<3> = Pos(V([0, 0, 0]));

/// Null difference in a 2-dimensional space.
pub const NULL_2D: Diff<2> = Diff(V([0, 0]));

/// Null difference in a 3-dimensional space.
pub const NULL_3D: Diff<3> = Diff(V([0, 0, 0]));

////////////////////////////////////////
// impl *
////////////////////////////////////////

impl<T, const N: usize> V<T, N>
where
	T: ScalarPrimitive,
{
	/// Check whether `x <= self < y`.
	pub fn is_within(self, x: Self, y: Self) -> bool {
		x <= self && self < y
	}

	/// Loosely compare. Some dimensions may be identical.
	///
	/// Returns:
	///
	/// - `Some(Equal)` if ∀ dims, `x == y`;
	/// - `Some(Less)` if, ∀ dims, `x <= y`, and ∃ dim s.t. `x < y`;
	/// - `Some(Greater)` if, ∀ dims, `x >= y`, and ∃ dim s.t. `x > y`;
	/// - `None` otherwise.
	pub fn loose_cmp(&self, other: &Self) -> Option<Ordering> {
		self.iter()
			.zip(other.iter())
			.try_fold(Equal, |ord, (x, y)| match ord {
				Equal => Some(x.cmp(y)),
				Less => (x <= y).then_some(Less),
				Greater => (x >= y).then_some(Greater),
			})
	}
}

impl Diff<2> {
	/// Rotate this `Diff` clockwise.
	pub fn rotate_clockwise(self) -> Self {
		Self(V([-self[1], self[0]]))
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
	fn index(&self, index: usize) -> &T {
		&self.0[index]
	}
}

impl<const N: usize> Index<usize> for Pos<N> {
	type Output = PosT;
	fn index(&self, index: usize) -> &PosT {
		&self.0.0[index]
	}
}

impl<const N: usize> Index<usize> for Diff<N> {
	type Output = DiffT;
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
	/// Compare non-lexicologically.
	///
	/// Returns:
	///
	/// - `Some(Equal)` if ∀ dims, `x == y`;
	/// - `Some(Less)` if, ∀ dims, `x < y`;
	/// - `Some(Greater)` if, ∀ dims, `x > y`;
	/// - `None` otherwise.
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		self.iter()
			.zip(other.iter())
			.map(|(x, y)| x.cmp(y))
			.all_equal_value()
			.ok()
	}
}

////////////////////////////////////////
// impl arithmetics for other types
////////////////////////////////////////

impl<const N: usize> AddAssign<Diff<N>> for Pos<N> {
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
		Diff(V(self
			.0
			.0
			.into_iter()
			.zip(rhs.0.0)
			.map(|(x, y)| x as DiffT - y as DiffT)
			.collect_array()
			.expect("lens are identical and unchanged")))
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
