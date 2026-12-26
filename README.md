# si-secret-sharing: a teaching toy that must not protect anything

Shamir's secret sharing over a finite field, in Rust.

**Written for learning. Not audited. It must not protect anything.**

## Features

- **Finite field arithmetic** — modulo the prime `2^127 - 1`
- **Shamir's secret sharing** — (t, n) threshold scheme for byte strings
- **Lagrange reconstruction** — recover secrets from any qualifying subset
- **Threshold utilities** — majority, any-two, and custom configurations

Verifiable secret sharing (Feldman VSS) is **not supported**: `FeldmanVSS`
returns an error.

Shares are not authenticated. With exactly `t` shares, a changed share gives a
wrong secret without an error.

## Install

```sh
cargo add si-secret-sharing
```

## Usage

```rust
use si_secret_sharing::{Reconstructor, ShamirScheme};

fn main() -> Result<(), si_secret_sharing::Error> {
    let shares = ShamirScheme::split(b"attack at dawn", 5, 3)?; // 5 shares, threshold 3
    let recovered = Reconstructor::reconstruct(&shares[1..4])?;
    assert_eq!(recovered, b"attack at dawn");
    Ok(())
}
```

## Version history

See [CHANGELOG.md](CHANGELOG.md). Releases: see crates.io.

## License

MIT
