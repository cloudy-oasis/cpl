//! Generic mathematical constructs.

mod ratio;

pub use ratio::Ratio;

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

	/// Compare to [`Self::ADD_IDENTITY`] (i.e. "get this scalar's sign").
	///
	/// While it's not part of the mathematical definition, it is needed for
	/// some operations and expecting it to be available is reasonable. I
	/// will attempt to relax this requirement later.
	fn cmp_add_identity(self) -> Ordering;

	/// Absolute value of this scalar.
	///
	/// Again, not part of the math. definition, but needed for some stuff
	/// and reasonable to expect.
	fn abs(self) -> Self;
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

/// Least common multiple.
pub fn lcm<Sc>(x: Sc, y: Sc) -> Sc
where
	Sc: Scalar,
{
	(Ratio(y.abs(), gcd(x, y)) * x.abs())
		.as_int()
		.expect("LCM is always an integer")
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl Scalar for i8 {
	const ADD_IDENTITY: i8 = 0;
	const MUL_IDENTITY: i8 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}

impl Scalar for i16 {
	const ADD_IDENTITY: i16 = 0;
	const MUL_IDENTITY: i16 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}

impl Scalar for i32 {
	const ADD_IDENTITY: i32 = 0;
	const MUL_IDENTITY: i32 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}

impl Scalar for i64 {
	const ADD_IDENTITY: i64 = 0;
	const MUL_IDENTITY: i64 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}

impl Scalar for i128 {
	const ADD_IDENTITY: i128 = 0;
	const MUL_IDENTITY: i128 = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}

impl Scalar for isize {
	const ADD_IDENTITY: isize = 0;
	const MUL_IDENTITY: isize = 1;
	fn cmp_add_identity(self) -> Ordering {
		self.cmp(&0)
	}
	fn abs(self) -> Self {
		self.abs()
	}
}
