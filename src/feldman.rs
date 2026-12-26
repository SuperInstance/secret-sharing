//! Verifiable secret sharing is **not supported**.
//!
//! Feldman's scheme needs a group of prime order equal to the field of the
//! shares, in which discrete logarithms are hard. This crate has none, so
//! both functions return [`Error::NotSupported`].

use crate::error::Error;
use crate::shamir::Share;

/// Placeholder that refuses both operations.
pub struct FeldmanVSS;

impl FeldmanVSS {
    /// Always [`Error::NotSupported`].
    pub fn split(_secret: &[u8], _n: usize, _t: usize) -> Result<Vec<Share>, Error> {
        Err(Error::NotSupported)
    }

    /// Always [`Error::NotSupported`]: no share is ever reported as verified.
    pub fn verify_share(_share: &Share) -> Result<(), Error> {
        Err(Error::NotSupported)
    }
}
