//! Rebuilding a secret by Lagrange interpolation.

use crate::error::Error;
use crate::field::FiniteField;
use crate::shamir::{Share, BLOCK_LEN, MAX_SECRET_LEN};

/// Secret reconstructor.
pub struct Reconstructor;

/// Weights `w` with `f(at) = sum(w[i] * f(x[i]))` for degree below `x.len()`.
fn weights(xs: &[u8], at: u8) -> Result<Vec<FiniteField>, Error> {
    let f = |v: u8| FiniteField::from_u64(v as u64);
    xs.iter()
        .map(|&xi| {
            let (mut num, mut den) = (FiniteField::ONE, FiniteField::ONE);
            for &xj in xs.iter().filter(|&&xj| xj != xi) {
                num = num.mul(f(at).sub(f(xj)));
                den = den.mul(f(xi).sub(f(xj)));
            }
            Ok(num.mul(den.inv().ok_or(Error::DuplicateShare)?))
        })
        .collect()
}

fn apply(w: &[FiniteField], shares: &[Share], block: usize) -> FiniteField {
    w.iter()
        .zip(shares)
        .fold(FiniteField::ZERO, |acc, (&w, s)| acc.add(w.mul(s.y[block])))
}

impl Reconstructor {
    /// Rebuild the secret from at least `threshold` shares of one split.
    ///
    /// Shares beyond the threshold must lie on the same polynomials, or the
    /// call fails. With exactly `threshold` shares a changed value cannot be
    /// noticed.
    pub fn reconstruct(shares: &[Share]) -> Result<Vec<u8>, Error> {
        let first = shares.first().ok_or(Error::NotEnoughShares)?;
        let (t, len) = (first.threshold as usize, first.secret_len);
        if t == 0 || len == 0 || len > MAX_SECRET_LEN {
            return Err(Error::InconsistentShares);
        }
        let blocks = len.div_ceil(BLOCK_LEN);
        let mut seen = [false; 256];
        for s in shares {
            if s.x == 0 || s.threshold as usize != t || s.secret_len != len || s.y.len() != blocks {
                return Err(Error::InconsistentShares);
            }
            if std::mem::replace(&mut seen[s.x as usize], true) {
                return Err(Error::DuplicateShare);
            }
        }
        if shares.len() < t {
            return Err(Error::NotEnoughShares);
        }
        let (base, extra) = shares.split_at(t);
        let xs: Vec<u8> = base.iter().map(|s| s.x).collect();
        let mut consistent = true;
        for s in extra {
            let w = weights(&xs, s.x)?;
            for (block, &y) in s.y.iter().enumerate() {
                consistent &= apply(&w, base, block) == y;
            }
        }
        let w = weights(&xs, 0)?;
        let mut secret = Vec::with_capacity(blocks * BLOCK_LEN);
        for block in 0..blocks {
            let bytes = apply(&w, base, block).value().to_le_bytes();
            let used = (len - block * BLOCK_LEN).min(BLOCK_LEN);
            consistent &= bytes[used..].iter().all(|&b| b == 0);
            secret.extend_from_slice(&bytes[..used]);
        }
        if !consistent {
            return Err(Error::InconsistentShares);
        }
        Ok(secret)
    }

    /// Whether the shares rebuild to `expected`. The bytes are compared
    /// without stopping at the first difference; lengths are not hidden.
    pub fn verify(shares: &[Share], expected: &[u8]) -> bool {
        match Self::reconstruct(shares) {
            Ok(secret) if secret.len() == expected.len() => {
                let diff = secret.iter().zip(expected).fold(0, |d, (a, b)| d | (a ^ b));
                std::hint::black_box(diff) == 0
            }
            _ => false,
        }
    }
}
