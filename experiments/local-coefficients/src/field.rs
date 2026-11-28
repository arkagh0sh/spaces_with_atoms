//! Fields: the prime fields F_p and the field Q of rational numbers.
//! A small deterministic random number generator, so that every run can be
//! repeated from its seed.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};
use std::fmt::{Debug, Display, Formatter, Result};

/// A deterministic random number generator (xorshift64*).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    /// A generator with the given seed. The seed 0 is replaced by a fixed
    /// non-zero value, because the state must not be zero.
    pub fn new(seed : u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in 0..n. The bias is negligible for the small n used here.
    pub fn below(&mut self, n : usize) -> usize {
        assert!(n > 0, "the range is empty");
        ((self.next_u64() >> 11) % (n as u64)) as usize
    }

    pub fn coin(&mut self) -> bool {
        (self.next_u64() >> 33) & 1 == 1
    }
}

/// A field. The elements are values, and the operations take references.
pub trait Field : Clone + PartialEq + Eq + Debug + Display + Send + Sync + 'static {
    fn zero() -> Self;
    fn one() -> Self;
    fn is_zero(&self) -> bool;
    fn add(&self, other : &Self) -> Self;
    fn sub(&self, other : &Self) -> Self;
    fn mul(&self, other : &Self) -> Self;
    fn neg(&self) -> Self;
    /// The inverse of a non-zero element. It panics on zero.
    fn inv(&self) -> Self;
    /// The image of an integer under the ring homomorphism from Z.
    fn from_int(x : i64) -> Self;
    /// A short name, such as `F_2` or `Q`.
    fn field_name() -> String;
    /// All the elements, if the field is finite.
    fn elements() -> Option<Vec<Self>>;
    /// A random element. For Q, an integer between -3 and 3.
    fn random(rng : &mut Rng) -> Self;
}

/// The field with P elements, for a prime P. Nothing checks that P is prime.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fp<const P : u32>(u32);

impl<const P : u32> Fp<P> {
    pub fn value(&self) -> u32 {
        self.0
    }
}

impl<const P : u32> Debug for Fp<P> {
    fn fmt(&self, f : &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}

impl<const P : u32> Display for Fp<P> {
    fn fmt(&self, f : &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}

impl<const P : u32> Field for Fp<P> {
    fn zero() -> Self {
        Fp(0)
    }

    fn one() -> Self {
        Fp(1 % P)
    }

    fn is_zero(&self) -> bool {
        self.0 == 0
    }

    fn add(&self, other : &Self) -> Self {
        Fp((self.0 + other.0) % P)
    }

    fn sub(&self, other : &Self) -> Self {
        Fp((self.0 + P - other.0) % P)
    }

    fn mul(&self, other : &Self) -> Self {
        Fp(((self.0 as u64 * other.0 as u64) % P as u64) as u32)
    }

    fn neg(&self) -> Self {
        Fp((P - self.0) % P)
    }

    /// By Fermat's little theorem, x^(P-2) is the inverse of x for a prime P.
    fn inv(&self) -> Self {
        assert!(self.0 != 0, "zero has no inverse");
        let mut result = 1u64;
        let mut base = self.0 as u64;
        let mut exponent = P - 2;
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result * base % P as u64;
            }
            base = base * base % P as u64;
            exponent >>= 1;
        }
        Fp(result as u32)
    }

    fn from_int(x : i64) -> Self {
        Fp(x.rem_euclid(P as i64) as u32)
    }

    fn field_name() -> String {
        format!("F_{P}")
    }

    fn elements() -> Option<Vec<Self>> {
        Some((0..P).map(Fp).collect())
    }

    fn random(rng : &mut Rng) -> Self {
        Fp(rng.below(P as usize) as u32)
    }
}

pub type F2 = Fp<2>;
pub type F3 = Fp<3>;
pub type F5 = Fp<5>;

/// The field of rational numbers, with exact arithmetic.
#[derive(Clone, PartialEq, Eq)]
pub struct Q(BigRational);

impl Debug for Q {
    fn fmt(&self, f : &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}

impl Display for Q {
    fn fmt(&self, f : &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}

impl Field for Q {
    fn zero() -> Self {
        Q(BigRational::zero())
    }

    fn one() -> Self {
        Q(BigRational::one())
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    fn add(&self, other : &Self) -> Self {
        Q(&self.0 + &other.0)
    }

    fn sub(&self, other : &Self) -> Self {
        Q(&self.0 - &other.0)
    }

    fn mul(&self, other : &Self) -> Self {
        Q(&self.0 * &other.0)
    }

    fn neg(&self) -> Self {
        Q(-&self.0)
    }

    fn inv(&self) -> Self {
        assert!(!self.0.is_zero(), "zero has no inverse");
        Q(self.0.recip())
    }

    fn from_int(x : i64) -> Self {
        Q(BigRational::from_integer(BigInt::from(x)))
    }

    fn field_name() -> String {
        "Q".to_string()
    }

    fn elements() -> Option<Vec<Self>> {
        None
    }

    fn random(rng : &mut Rng) -> Self {
        Q::from_int(rng.below(7) as i64 - 3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The field axioms that the code relies on, checked on all elements.
    fn check_finite<F : Field>() {
        let all = F::elements().unwrap();
        for a in &all {
            assert_eq!(a.add(&a.neg()), F::zero());
            assert_eq!(a.sub(a), F::zero());
            if !a.is_zero() {
                assert_eq!(a.mul(&a.inv()), F::one());
            }
            for b in &all {
                assert_eq!(a.add(b), b.add(a));
                assert_eq!(a.mul(b), b.mul(a));
                assert_eq!(a.sub(b), a.add(&b.neg()));
            }
        }
    }

    #[test]
    fn prime_fields() {
        check_finite::<F2>();
        check_finite::<F3>();
        check_finite::<F5>();
        assert_eq!(F5::from_int(-1), F5::from_int(4));
        assert_eq!(F2::one().add(&F2::one()), F2::zero());
    }

    #[test]
    fn rationals() {
        let half = Q::from_int(2).inv();
        assert_eq!(half.add(&half), Q::one());
        assert_eq!(Q::from_int(3).mul(&Q::from_int(3).inv()), Q::one());
        assert_eq!(Q::from_int(5).sub(&Q::from_int(7)), Q::from_int(-2));
    }

    #[test]
    fn generator_is_deterministic() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        assert!((0..1000).all(|_| a.below(5) < 5));
    }
}
