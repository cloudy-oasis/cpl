//! Generic mathematical constructs.

use core::hash::Hash;
use core::ops::{
	Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// A scalar primitive. Implemented for integer types.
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
	/// A neutral scalar (e.g., `0` by addition).
	fn neutral() -> Self;
}

/// An identifier for a variable (such as in an equation).
///
/// This can be implemented for your own types, and is implemented by [`&str`].
pub trait Identifier: Copy + Clone + Eq + PartialEq + Hash {}

////////////////////////////////////////
// blanket implementations
////////////////////////////////////////

impl<T> Scalar for T
where
	T: Copy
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
		+ Default,
{
	fn neutral() -> Self {
		Self::default()
	}
}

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
	if y == Sc::neutral() { x } else { gcd(y, x % y) }
}

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Sc> Ratio<Sc>
where
	Sc: Scalar + Ord,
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

		let zero = Sc::neutral();
		match (self.0.cmp(&zero), self.1.cmp(&zero)) {
			// invalid
			(_, Equal) => self,
			(Equal, Greater) => self,
			(Equal, Less) => Ratio(self.0, -self.1),
			(Greater, Greater) | (Less, Greater) => self,
			(Less, Less) | (Greater, Less) => Ratio(-self.0, -self.1),
		}
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Sc> PartialEq for Ratio<Sc>
where
	Sc: Scalar + Ord,
{
	fn eq(&self, other: &Self) -> bool {
		let Ratio(s_n, s_d) = self.simplify();
		let Ratio(o_n, o_d) = other.simplify();
		s_n == o_n && s_d == o_d
	}
}

impl<Sc> Eq for Ratio<Sc> where Sc: Scalar + Ord {}
