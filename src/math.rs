//! Generic mathematical constructs.

pub mod equation;

mod ratio;

pub use ratio::Ratio;

use core::cmp::Ordering::{self, Equal};
use core::fmt::Debug;
use core::hash::Hash;
use core::ops::{
	Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

////////////////////////////////////////
// trait definitions
////////////////////////////////////////

/// An identifier for a variable (such as in an equation).
///
/// This trait simply indicates that a specific type is suitable to uniquely
/// identify a variable (such as in an equation). Thus, its only bounds are
/// equality and hashing; [`Copy`] is also required for performance, and
/// [`Debug`] since... well, printing names is useful.
///
/// This is blanket-implemented for compatible types, notably [`&str`]. It is
/// intended to be as convenient as possible, so you shouldn't need to deal
/// with it directly.
///
/// It is used, e.g., by linear equation systems to identify your variables
/// when solving the equation, so that the solution can be in the form of a
/// map of your variables to their values.
pub trait Identifier: Copy + Clone + Eq + PartialEq + Hash + Debug {}

/// A scalar primitive. Implemented for signed integer types.
///
/// Effectively a "signed integer that can do arithmetics" trait. This mostly
/// follows the actual [mathematical definition] but requires a few
/// additional reasonable bounds for convenience.
///
/// [mathematical definition]: https://en.wikipedia.org/wiki/Scalar_(mathematics)
pub trait Scalar:
	Copy
	+ Clone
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
	+ Debug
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
	fn abs(self) -> Self {
		if self.cmp_add_identity() == Ordering::Less {
			-self
		} else {
			self
		}
	}
}

////////////////////////////////////////
// blanket implementations
////////////////////////////////////////

impl<T> Identifier for T where T: Copy + Clone + Eq + PartialEq + Hash + Debug {}

////////////////////////////////////////
// functions
////////////////////////////////////////

/// Greatest common divisor.
///
/// Calculates the [greatest common divisor] (GCD) of two numbers using the
/// [Euclidian algorithm]. The result is nonzero unless both numbers are
/// zero. The result will never be negative.
///
/// [greatest common divisor]: https://en.wikipedia.org/wiki/Greatest_common_divisor
/// [Euclidian algorithm]: https://en.wikipedia.org/wiki/Euclidean_algorithm
///
/// ```
/// # use cpl::math::gcd;
///
/// // result is only zero if both numbers are zero
/// assert_eq!(gcd(3, 5), 1);
/// assert_eq!(gcd(3, 0), 3);
/// assert_eq!(gcd(0, 5), 5);
/// assert_eq!(gcd(0, 0), 0);
///
/// // result will never be negative
/// assert_eq!(gcd( 35,  12), 1);
/// assert_eq!(gcd(-35,  12), 1);
/// assert_eq!(gcd( 35, -12), 1);
/// assert_eq!(gcd(-35, -12), 1);
/// ```
pub fn gcd<Sc>(x: Sc, y: Sc) -> Sc
where
	Sc: Scalar,
{
	if y == Sc::ADD_IDENTITY {
		x.abs()
	} else {
		gcd(y, x % y)
	}
}

/// Least common multiple.
///
/// Calculates the [least common multiple] (LCM) of two numbers using their
/// GCD (see [`gcd()`]). The result is nonzero unless both numbers are zero.
/// The result will never be negative.
///
/// [least common multiple]: https://en.wikipedia.org/wiki/Least_common_multiple
///
/// ```
/// # use cpl::math::lcm;
///
/// // result is only zero if both numbers are zero
/// assert_eq!(lcm(3, 5), 15);
/// assert_eq!(lcm(3, 0), 3);
/// assert_eq!(lcm(0, 5), 5);
/// assert_eq!(lcm(0, 0), 0);
///
/// // result will never be negative
/// assert_eq!(lcm( 35,  12), 420);
/// assert_eq!(lcm(-35,  12), 420);
/// assert_eq!(lcm( 35, -12), 420);
/// assert_eq!(lcm(-35, -12), 420);
/// ```
pub fn lcm<Sc>(x: Sc, y: Sc) -> Sc
where
	Sc: Scalar,
{
	match (x.cmp_add_identity(), y.cmp_add_identity()) {
		(Equal, Equal) => Sc::ADD_IDENTITY,
		(_, Equal) => x,
		(Equal, _) => y,
		(_, _) => (Ratio(y.abs(), gcd(x, y)) * x.abs())
			.as_int()
			.expect("LCM is always an integer"),
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

/// Implement Scalar for a built-in signed integer type.
macro_rules! impl_scalar_for {
	($t:ty) => {
		impl Scalar for $t {
			const ADD_IDENTITY: $t = 0;
			const MUL_IDENTITY: $t = 1;
			fn cmp_add_identity(self) -> Ordering {
				self.cmp(&Self::ADD_IDENTITY)
			}
			fn abs(self) -> Self {
				self.abs()
			}
		}
	};
}

impl_scalar_for!(i8);
impl_scalar_for!(i16);
impl_scalar_for!(i32);
impl_scalar_for!(i64);
impl_scalar_for!(i128);
impl_scalar_for!(isize);
