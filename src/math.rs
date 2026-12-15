//! Generic mathematical constructs.

use core::cmp::Ordering;
use core::hash::Hash;
use core::ops::{
	Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// A scalar primitive. Implemented for signed integer types.
pub trait Scalar:
	Copy
	+ Add<Self, Output = Self>
	+ AddAssign<Self>
	+ Div<Self, Output = Self>
	+ DivAssign<Self>
	+ Mul<Self, Output = Self>
	+ MulAssign<Self>
	+ Sub<Self, Output = Self>
	+ SubAssign<Self>
	+ Rem<Self, Output = Self>
	+ RemAssign<Self>
	+ Neg<Output = Self>
	+ Eq
{
	/// A neutral scalar by addition (e.g., `0`).
	const ADD_IDENTITY: Self;

	/// A neutral scalar by multiplication (e.g., `1`).
	const MUL_IDENTITY: Self;

	/// Compare to `Self::ADD_IDENTITY` (i.e. "get this scalar's sign").
	fn cmp_add_identity(self) -> Ordering;
}

/// An identifier for a variable (such as in an equation).
///
/// This can be implemented for your own types, and is implemented by [`&str`].
pub trait Identifier: Copy + Clone + Eq + PartialEq + Hash {}

////////////////////////////////////////
// blanket implementations
////////////////////////////////////////

impl<T> Identifier for T where T: Copy + Clone + Eq + PartialEq + Hash {}

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// A rational scalar.
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Copy, Debug)]
pub struct Ratio<Sc>(pub Sc, pub Sc)
where
	Sc: Scalar;

////////////////////////////////////////
// functions
////////////////////////////////////////

/// Greatest common divisor.
pub fn gcd<Sc>(x: Sc, y: Sc) -> Sc
where
	Sc: Scalar,
{
	if y == Sc::ADD_IDENTITY {
		x
	} else {
		gcd(y, x % y)
	}
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Sc> Ratio<Sc>
where
	Sc: Scalar,
{
	/// Simplify this fraction.
	///
	/// ```
	/// use cpl::math::Ratio;
	///
	/// assert_eq!(
	///     Ratio(6, 3).simplify(),
	///     Ratio(2, 1)
	/// );
	/// ```
	pub fn simplify(self) -> Self {
		let normed = self.normalize_sign();
		let gcd = gcd(normed.0, normed.1);
		Self(normed.0 / gcd, normed.1 / gcd)
	}

	/// Normalize this rational.
	///
	/// `pos / pos`, or `neg / pos`.
	pub fn normalize_sign(self) -> Self {
		use core::cmp::Ordering::*;

		match (self.0.cmp_add_identity(), self.1.cmp_add_identity()) {
			// invalid
			(_, Equal) => self,
			(Equal, Greater) => self,
			(Equal, Less) => Ratio(self.0, -self.1),
			(Greater, Greater) | (Less, Greater) => self,
			(Less, Less) | (Greater, Less) => Ratio(-self.0, -self.1),
		}
	}

	/// Convert to an integer scalar, if possible.
	pub fn as_int(self) -> Option<Sc> {
		let x = self.simplify();
		(x.1 == Sc::MUL_IDENTITY).then_some(x.0)
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Sc> PartialEq for Ratio<Sc>
where
	Sc: Scalar,
{
	fn eq(&self, other: &Self) -> bool {
		let Ratio(s_n, s_d) = self.simplify();
		let Ratio(o_n, o_d) = other.simplify();
		s_n == o_n && s_d == o_d
	}
}

impl<Sc> Eq for Ratio<Sc> where Sc: Scalar {}

impl Scalar for i8 {
	const ADD_IDENTITY: i8 = 0;
	const MUL_IDENTITY: i8 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}

impl Scalar for i16 {
	const ADD_IDENTITY: i16 = 0;
	const MUL_IDENTITY: i16 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}

impl Scalar for i32 {
	const ADD_IDENTITY: i32 = 0;
	const MUL_IDENTITY: i32 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}

impl Scalar for i64 {
	const ADD_IDENTITY: i64 = 0;
	const MUL_IDENTITY: i64 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}

impl Scalar for i128 {
	const ADD_IDENTITY: i128 = 0;
	const MUL_IDENTITY: i128 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}

impl Scalar for isize {
	const ADD_IDENTITY: isize = 0;
	const MUL_IDENTITY: isize = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
}
