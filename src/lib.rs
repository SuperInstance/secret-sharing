//! # si-secret-sharing
//!
//! Shamir's secret sharing over the prime field of order `2^127 - 1`.
//!
//! Written for learning. It has not been audited. Do not protect real secrets
//! with it.

pub mod error;
pub mod feldman;
pub mod field;
pub mod reconstruct;
pub mod shamir;
pub mod threshold;

pub use error::Error;
pub use feldman::FeldmanVSS;
pub use field::FiniteField;
pub use reconstruct::Reconstructor;
pub use shamir::{ShamirScheme, Share};
pub use threshold::ThresholdScheme;

/// Runs the README examples as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
