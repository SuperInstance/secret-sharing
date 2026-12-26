//! A share count and threshold chosen once.

use crate::error::Error;
use crate::reconstruct::Reconstructor;
use crate::shamir::{ShamirScheme, Share};

/// A `(t, n)` configuration with `t >= 2`.
#[derive(Debug, Clone, Copy)]
pub struct ThresholdScheme {
    n: usize,
    threshold: usize,
}

impl ThresholdScheme {
    /// `n` shares, any `t` of which rebuild the secret.
    pub fn new(n: usize, t: usize) -> Result<Self, Error> {
        if t < 2 || t > n || n > 255 {
            return Err(Error::BadParameters);
        }
        Ok(Self { n, threshold: t })
    }

    /// The threshold is half of `n`, rounded up.
    pub fn majority(n: usize) -> Result<Self, Error> {
        Self::new(n, ShamirScheme::min_threshold(n))
    }

    /// Any two of `n`.
    pub fn any_two(n: usize) -> Result<Self, Error> {
        Self::new(n, 2)
    }

    /// Total shares.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Shares needed.
    pub fn threshold(&self) -> usize {
        self.threshold
    }

    /// Split a secret.
    pub fn split(&self, secret: &[u8]) -> Result<Vec<Share>, Error> {
        ShamirScheme::split(secret, self.n, self.threshold)
    }

    /// Rebuild a secret split with this threshold.
    pub fn reconstruct(&self, shares: &[Share]) -> Result<Vec<u8>, Error> {
        if shares
            .iter()
            .any(|s| s.threshold as usize != self.threshold)
        {
            return Err(Error::InconsistentShares);
        }
        Reconstructor::reconstruct(shares)
    }

    /// Whether this many shares are enough.
    pub fn is_sufficient(&self, share_count: usize) -> bool {
        share_count >= self.threshold
    }
}
