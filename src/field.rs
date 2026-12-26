//! Arithmetic modulo the Mersenne prime `2^127 - 1`.
//!
//! The operations use no branch that depends on the values. The compiler is
//! free to change that, so this is not a guarantee of constant time.

use std::fmt;

/// The prime modulus, `2^127 - 1`.
pub const PRIME: u128 = (1 << 127) - 1;

/// An element of the field, always below [`PRIME`].
#[derive(Clone, Copy)]
pub struct FiniteField(u128);

/// Reduce any `u128` to `[0, PRIME)`.
fn reduce(x: u128) -> u128 {
    let y = (x & PRIME) + (x >> 127); // at most PRIME + 1
    let (z, borrow) = y.overflowing_sub(PRIME);
    let keep = 0u128.wrapping_sub(borrow as u128);
    (y & keep) | (z & !keep)
}

// Named methods, not operator traits: the older releases used these names.
#[allow(clippy::should_implement_trait)]
impl FiniteField {
    /// Zero.
    pub const ZERO: Self = Self(0);
    /// One.
    pub const ONE: Self = Self(1);

    /// An element from an integer below [`PRIME`]; `None` otherwise.
    pub fn new(value: u128) -> Option<Self> {
        (value < PRIME).then_some(Self(value))
    }

    /// An element from a small integer.
    pub fn from_u64(value: u64) -> Self {
        Self(value as u128)
    }

    /// The value, in `[0, PRIME)`.
    pub fn value(self) -> u128 {
        self.0
    }

    /// Sum.
    pub fn add(self, other: Self) -> Self {
        Self(reduce(self.0 + other.0))
    }

    /// Difference.
    pub fn sub(self, other: Self) -> Self {
        Self(reduce(self.0 + (PRIME - other.0)))
    }

    /// Product.
    pub fn mul(self, other: Self) -> Self {
        const LOW: u128 = u64::MAX as u128;
        let (a1, a0) = (self.0 >> 64, self.0 & LOW);
        let (b1, b0) = (other.0 >> 64, other.0 & LOW);
        // 2^127 = 1, so 2^128 = 2.
        let high = reduce((a1 * b1) << 1);
        let mid = a1 * b0 + a0 * b1; // each term is below 2^127
        let mid = reduce((mid >> 63) + ((mid & ((1 << 63) - 1)) << 64));
        let low = reduce(a0 * b0);
        Self(reduce(reduce(high + mid) + low))
    }

    /// Multiplicative inverse; `None` for zero.
    pub fn inv(self) -> Option<Self> {
        if self.0 == 0 {
            return None;
        }
        // Fermat: a^(p-2).
        let (mut result, mut base, mut e) = (Self::ONE, self, PRIME - 2);
        while e > 0 {
            if e & 1 == 1 {
                result = result.mul(base);
            }
            base = base.mul(base);
            e >>= 1;
        }
        Some(result)
    }
}

/// Compares in time that does not depend on the values.
impl PartialEq for FiniteField {
    fn eq(&self, other: &Self) -> bool {
        std::hint::black_box(self.0 ^ other.0) == 0
    }
}

impl Eq for FiniteField {}

/// Does not print the value.
impl fmt::Debug for FiniteField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FiniteField(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Double-and-add: slow and obvious.
    fn slow_mul(a: u128, mut b: u128) -> u128 {
        let add = |x: u128, y: u128| (x + y) % PRIME;
        let (mut result, mut base) = (0, a);
        while b > 0 {
            if b & 1 == 1 {
                result = add(result, base);
            }
            base = add(base, base);
            b >>= 1;
        }
        result
    }

    #[test]
    fn agrees_with_slow_arithmetic() {
        let mut s = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let edges = [0, 1, 2, PRIME - 1, PRIME - 2, 1 << 64, (1 << 64) - 1];
        let mut values = edges.to_vec();
        for _ in 0..200 {
            values.push((((next() as u128) << 64) | next() as u128) % PRIME);
        }
        for &a in &values {
            for &b in &values {
                let (x, y) = (FiniteField(a), FiniteField(b));
                assert_eq!(x.mul(y).0, slow_mul(a, b), "{a} * {b}");
                assert_eq!(x.add(y).0, (a + b) % PRIME);
                assert_eq!(x.sub(y).add(y).0, a);
            }
            match FiniteField(a).inv() {
                Some(i) => assert_eq!(slow_mul(a, i.0), 1),
                None => assert_eq!(a, 0),
            }
        }
        assert!(FiniteField::new(PRIME).is_none());
        assert_eq!(reduce(u128::MAX), u128::MAX % PRIME);
    }
}
