//! The error type.

use std::fmt;

/// Why an operation was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The threshold and share count must satisfy `1 <= t <= n <= 255`.
    BadParameters,
    /// The secret must hold 1 to [`crate::shamir::MAX_SECRET_LEN`] bytes.
    BadSecretLength,
    /// Fewer shares than the threshold.
    NotEnoughShares,
    /// Two shares have the same index.
    DuplicateShare,
    /// The shares are malformed or do not belong to one split.
    InconsistentShares,
    /// The operating system gave no random bytes.
    Randomness,
    /// This crate does not implement the operation.
    NotSupported,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::BadParameters => "need 1 <= threshold <= shares <= 255",
            Error::BadSecretLength => "secret is empty or too long",
            Error::NotEnoughShares => "fewer shares than the threshold",
            Error::DuplicateShare => "two shares have the same index",
            Error::InconsistentShares => "shares do not fit together",
            Error::Randomness => "no randomness from the operating system",
            Error::NotSupported => "not supported",
        })
    }
}

impl std::error::Error for Error {}
