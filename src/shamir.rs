//! Splitting a secret into shares.
//!
//! The secret is cut into blocks of [`BLOCK_LEN`] bytes, so every block is
//! below the field modulus. Each block is shared with its own random
//! polynomial of degree `t - 1`, with coefficients drawn uniformly from the
//! field.

use crate::error::Error;
use crate::field::FiniteField;
use rand::rngs::OsRng;
use rand::RngCore;
use std::fmt;

/// Secret bytes per field element.
pub const BLOCK_LEN: usize = 15;
/// Longest secret that can be split.
pub const MAX_SECRET_LEN: usize = 1 << 16;

/// One share. Anyone holding `threshold` of them can rebuild the secret.
///
/// Shares are not authenticated: a changed share can lead to a wrong secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Share {
    /// The x-coordinate, `1..=n`.
    pub x: u8,
    /// Shares needed to rebuild.
    pub threshold: u8,
    /// Length of the secret in bytes.
    pub secret_len: usize,
    /// One value per block of the secret.
    pub y: Vec<FiniteField>,
}

/// Does not print the share values.
impl fmt::Debug for Share {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Share")
            .field("x", &self.x)
            .field("threshold", &self.threshold)
            .field("secret_len", &self.secret_len)
            .finish_non_exhaustive()
    }
}

/// A uniform field element from the operating system.
fn random_element() -> Result<FiniteField, Error> {
    loop {
        let mut bytes = [0u8; 16];
        OsRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| Error::Randomness)?;
        // 127 random bits; only the value PRIME itself is rejected.
        if let Some(e) = FiniteField::new(u128::from_le_bytes(bytes) >> 1) {
            return Ok(e);
        }
    }
}

/// Shamir's secret sharing scheme.
pub struct ShamirScheme;

impl ShamirScheme {
    /// Split `secret` into `n` shares of which any `t` rebuild it.
    pub fn split(secret: &[u8], n: usize, t: usize) -> Result<Vec<Share>, Error> {
        if t < 1 || t > n || n > 255 {
            return Err(Error::BadParameters);
        }
        if secret.is_empty() || secret.len() > MAX_SECRET_LEN {
            return Err(Error::BadSecretLength);
        }
        let mut shares: Vec<Share> = (1..=n)
            .map(|x| Share {
                x: x as u8,
                threshold: t as u8,
                secret_len: secret.len(),
                y: Vec::new(),
            })
            .collect();
        for block in secret.chunks(BLOCK_LEN) {
            let mut bytes = [0u8; 16];
            bytes[..block.len()].copy_from_slice(block);
            let constant = FiniteField::new(u128::from_le_bytes(bytes));
            let mut coeffs = vec![constant.ok_or(Error::BadSecretLength)?];
            for _ in 1..t {
                coeffs.push(random_element()?);
            }
            for share in &mut shares {
                let x = FiniteField::from_u64(share.x as u64);
                // Horner's rule.
                let y = coeffs
                    .iter()
                    .rev()
                    .fold(FiniteField::ZERO, |acc, &c| acc.mul(x).add(c));
                share.y.push(y);
            }
        }
        Ok(shares)
    }

    /// The majority threshold for `n` shares.
    pub fn min_threshold(n: usize) -> usize {
        n.div_ceil(2)
    }
}
