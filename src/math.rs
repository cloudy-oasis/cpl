//! Generic mathematical constructs.

use core::ops::{
	Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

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
