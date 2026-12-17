//! See the [`Ratio`] type.

use crate::math::{Scalar, gcd};

use core::cmp::Ordering::{self, *};
use core::fmt;
use core::ops::{
	Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

////////////////////////////////////////
// type definitions
////////////////////////////////////////

/// An exact rational scalar.
///
/// It is represented as `Ratio(numerator, denominator)`. You can create one
/// in multiple ways:
///
/// 1. With a literal: `Ratio(2, 1)`;
/// 2. From a numerator, if it is an integer: `Ratio::from(2)`, or `2.into()`
///    when type inference allows.
///
/// To create a ratio from a division, using a literal is the preferred
/// method. `Ratio(1, 3)` is clearer than a hypothetical
/// `Ratio::from_div(1, 3)` would be, and `1 / 3` does not work since it would
/// need a second possible output type for `impl Div<Scalar> for Scalar`.
///
/// Arithmetic
/// ----------
///
/// Arithmetic is implemented between two ratios, and between a ratio and a
/// scalar. Comparison is properly implemented, so you don't need to worry
/// about simplifying ratios before comparing them.
///
/// Division of ratios is exact, and as a consequence remainder methods will
/// always return zero.
///
/// Some convenience methods are available, like [`Self::mul_inv()`].
///
/// Representation
/// --------------
///
/// Simplification and normalization is handled automatically only when
/// needed, so you don't need to manually do it. However, simplification is
/// not done pre-emptively, to avoid performance issues. This means you might
/// wish to do it yourself when handling large numbers of operations:
///
/// ```
/// # use cpl::math::Ratio;
/// let ratio = Ratio(3, 9);
/// let simplified = Ratio(1, 3);
///
/// // simplification isn't needed for comparison...
/// assert_eq!(ratio, simplified);
/// // ...but you can do it manually
/// assert!(matches!(ratio.simplify(), Ratio(1, 3)));
/// ```
///
/// ### Division by zero
///
/// Zero-valued denominators are not prevented by this type for performance
/// reasons. Results of arithmetic on such ratios are unspecified. However,
/// they are guaranteed not to cause divisions by zero on the underlying
/// scalar type.
///
/// Conversion
/// ----------
///
/// Ratios implement [`Scalar`], so you can have recursive ratios. If
/// necessary, you can flatten them using [`Self::flatten()`]:
///
/// ```
/// # use cpl::math::Ratio;
/// let ratio = Ratio(Ratio(1, 2), Ratio(4, 1)).flatten();
/// assert_eq!(ratio, Ratio(1, 8));
/// ```
///
/// Ratios can be converted back to an integer using [`Self::as_int()`]:
///
/// ```
/// # use cpl::math::Ratio;
/// let ratio = Ratio(6, 2);
/// assert_eq!(ratio.as_int(), Some(3));
///
/// let ratio = Ratio(3, 2);
/// assert_eq!(ratio.as_int(), None);
/// ```
#[expect(clippy::exhaustive_structs, reason = "this struct is exhaustive")]
#[derive(Clone, Copy)]
pub struct Ratio<Sc>(pub Sc, pub Sc)
where
	Sc: Scalar;

////////////////////////////////////////
// type implementations
////////////////////////////////////////

impl<Sc> Ratio<Sc>
where
	Sc: Scalar,
{
	/// Get this ratio's multiplicative inverse (`1 / x`).
	pub const fn mul_inv(self) -> Self {
		Self(self.1, self.0)
	}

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
		// prevent divisions by zero
		let gcd = if gcd != Sc::ADD_IDENTITY {
			gcd
		} else {
			Sc::MUL_IDENTITY
		};
		Self(normed.0 / gcd, normed.1 / gcd)
	}

	/// Normalize this rational.
	///
	/// `pos / pos`, or `neg / pos`.
	pub fn normalize_sign(self) -> Self {
		match (self.0.cmp_add_identity(), self.1.cmp_add_identity()) {
			// invalid
			(_, Equal) => self,
			(Equal, Greater) => self,
			(Equal, Less) => Ratio(self.0, -self.1),
			(Greater, Greater) | (Less, Greater) => self,
			(Less, Less) | (Greater, Less) => Ratio(-self.0, -self.1),
		}
	}

	/// Convert fractions to the same denominator.
	pub fn as_same_denom(self, rhs: Self) -> (Self, Self) {
		let denom = self.1 * rhs.1;
		(Self(self.0 * rhs.1, denom), Self(rhs.0 * self.1, denom))
	}

	/// Convert to an integer scalar, if possible.
	pub fn as_int(self) -> Option<Sc> {
		let x = self.simplify();
		(x.1 == Sc::MUL_IDENTITY).then_some(x.0)
	}
}

impl<Sc> Ratio<Ratio<Sc>>
where
	Sc: Scalar,
{
	/// Flatten a ratio of ratios into a ratio.
	pub fn flatten(self) -> Ratio<Sc> {
		Ratio(self.0.0 * self.1.1, self.0.1 * self.1.0)
	}
}

////////////////////////////////////////
// trait implementations
////////////////////////////////////////

impl<Sc> Scalar for Ratio<Sc>
where
	Sc: Scalar,
{
	const ADD_IDENTITY: Self = Ratio(Sc::ADD_IDENTITY, Sc::MUL_IDENTITY);
	const MUL_IDENTITY: Self = Ratio(Sc::MUL_IDENTITY, Sc::MUL_IDENTITY);

	/// Result is undefined if `denom == ADD_IDENTITY`.
	fn cmp_add_identity(self) -> Ordering {
		self.normalize_sign().0.cmp_add_identity()
	}

	fn abs(self) -> Self {
		Self(self.0.abs(), self.1.abs())
	}
}

impl<Sc> From<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn from(x: Sc) -> Self {
		Self(x, Sc::MUL_IDENTITY)
	}
}

impl<Sc> fmt::Debug for Ratio<Sc>
where
	Sc: Scalar + fmt::Debug,
{
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "Ratio({:?}/{:?})", self.0, self.1)
	}
}

impl<Sc> fmt::Display for Ratio<Sc>
where
	Sc: Scalar + fmt::Display,
{
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}/{}", self.0, self.1)
	}
}

////////////////////////////////////////
// arithmetic for Self
////////////////////////////////////////

impl<Sc> Add<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn add(self, rhs: Self) -> Self {
		let num = (self.0 * rhs.1) + (rhs.0 * self.1);
		let denom = self.1 * rhs.1;
		Self(num, denom)
	}
}

impl<Sc> AddAssign<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn add_assign(&mut self, rhs: Self) {
		self.0 *= rhs.1;
		self.0 += rhs.0 * self.1;
		self.1 *= rhs.1;
	}
}

impl<Sc> Sub<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn sub(self, rhs: Self) -> Self {
		let num = (self.0 * rhs.1) - (rhs.0 * self.1);
		let denom = self.1 * rhs.1;
		Self(num, denom)
	}
}

impl<Sc> SubAssign<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn sub_assign(&mut self, rhs: Self) {
		self.0 *= rhs.1;
		self.0 -= rhs.0 * self.1;
		self.1 *= rhs.1;
	}
}

impl<Sc> Mul<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn mul(self, rhs: Self) -> Self {
		Self(self.0 * rhs.0, self.1 * rhs.1)
	}
}

impl<Sc> MulAssign<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn mul_assign(&mut self, rhs: Self) {
		self.0 *= rhs.0;
		self.1 *= rhs.1;
	}
}

impl<Sc> Div<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn div(self, rhs: Self) -> Self {
		Self(self.0 * rhs.1, self.1 * rhs.0)
	}
}

impl<Sc> DivAssign<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn div_assign(&mut self, rhs: Self) {
		self.0 *= rhs.1;
		self.1 *= rhs.0;
	}
}

impl<Sc> Rem<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn rem(self, _rhs: Self) -> Self {
		Self(Sc::ADD_IDENTITY, Sc::MUL_IDENTITY)
	}
}

impl<Sc> RemAssign<Self> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn rem_assign(&mut self, _rhs: Self) {
		self.0 = Sc::ADD_IDENTITY;
		self.1 = Sc::MUL_IDENTITY;
	}
}

impl<Sc> Neg for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn neg(self) -> Self {
		Self(-self.0, self.1)
	}
}

////////////////////////////////////////
// arithmetic for Scalar
////////////////////////////////////////

impl<Sc> Add<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn add(self, rhs: Sc) -> Self {
		Self(self.0 + (rhs * self.1), self.1)
	}
}

impl<Sc> AddAssign<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn add_assign(&mut self, rhs: Sc) {
		self.0 += rhs * self.1;
	}
}

impl<Sc> Sub<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn sub(self, rhs: Sc) -> Self {
		Self(self.0 - (rhs * self.1), self.1)
	}
}

impl<Sc> SubAssign<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn sub_assign(&mut self, rhs: Sc) {
		self.0 -= rhs * self.1;
	}
}

impl<Sc> Mul<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	fn mul(self, rhs: Sc) -> Self {
		Self(self.0 * rhs, self.1)
	}
}

impl<Sc> MulAssign<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	fn mul_assign(&mut self, rhs: Sc) {
		self.0 *= rhs;
	}
}

impl<Sc> Div<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	type Output = Self;
	#[expect(clippy::suspicious_arithmetic_impl, reason = "this is correct")]
	fn div(self, rhs: Sc) -> Self {
		Self(self.0, self.1 * rhs)
	}
}

impl<Sc> DivAssign<Sc> for Ratio<Sc>
where
	Sc: Scalar,
{
	#[expect(clippy::suspicious_op_assign_impl, reason = "this is correct")]
	fn div_assign(&mut self, rhs: Sc) {
		self.1 *= rhs;
	}
}

////////////////////////////////////////
// impl Ord
////////////////////////////////////////

impl<Sc> Ord for Ratio<Sc>
where
	Sc: Scalar + Ord,
{
	fn cmp(&self, other: &Self) -> Ordering {
		let (Ratio(l_n, l_d), Ratio(r_n, _)) = self.as_same_denom(*other);
		match l_d.cmp_add_identity() {
			Less => r_n.cmp(&l_n),
			// invalid ratio
			Equal => Equal,
			Greater => l_n.cmp(&r_n),
		}
	}
}

impl<Sc> PartialOrd for Ratio<Sc>
where
	Sc: Scalar + Ord,
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl<Sc> Eq for Ratio<Sc> where Sc: Scalar {}

impl<Sc> PartialEq for Ratio<Sc>
where
	Sc: Scalar,
{
	fn eq(&self, other: &Self) -> bool {
		let (Ratio(l_n, _), Ratio(r_n, _)) = self.as_same_denom(*other);
		l_n == r_n
	}
}
