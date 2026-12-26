use si_secret_sharing::{Error, FeldmanVSS, Reconstructor, ShamirScheme, Share, ThresholdScheme};

/// Every subset of the shares: it rebuilds exactly when it holds `t` or more.
#[test]
fn all_subsets() {
    for (len, n, t) in [(1, 1, 1), (15, 4, 2), (16, 5, 3), (47, 6, 6), (32, 6, 1)] {
        let secret: Vec<u8> = (0..len).map(|i| 255 - i as u8).collect();
        let shares = ShamirScheme::split(&secret, n, t).unwrap();
        for mask in 0u32..1 << n {
            let subset: Vec<Share> = (0..n)
                .filter(|i| mask >> i & 1 == 1)
                .map(|i| shares[i].clone())
                .collect();
            let got = Reconstructor::reconstruct(&subset);
            if subset.len() >= t {
                assert_eq!(got.as_deref(), Ok(&secret[..]));
            } else {
                assert_eq!(got, Err(Error::NotEnoughShares));
            }
        }
    }
}

/// A share must not carry bytes of the secret.
#[test]
fn a_share_does_not_show_the_secret() {
    let secret = [0x55u8; 15];
    for _ in 0..50 {
        let shares = ShamirScheme::split(&secret, 3, 2).unwrap();
        let top = shares[0].y[0].value() >> 64;
        let secret_top =
            u128::from_le_bytes([[0x55; 15].as_slice(), &[0]].concat().try_into().unwrap()) >> 64;
        assert_ne!(top, secret_top);
    }
}

#[test]
fn bad_input_is_an_error() {
    let split = ShamirScheme::split;
    assert_eq!(split(b"x", 2, 3), Err(Error::BadParameters));
    assert_eq!(split(b"x", 3, 0), Err(Error::BadParameters));
    assert_eq!(split(b"x", 256, 2), Err(Error::BadParameters));
    assert_eq!(split(b"", 3, 2), Err(Error::BadSecretLength));
    assert_eq!(split(&[0; 70_000], 3, 2), Err(Error::BadSecretLength));
    let s = split(b"hello", 3, 2).unwrap();
    let dup = [s[0].clone(), s[0].clone()];
    assert_eq!(Reconstructor::reconstruct(&dup), Err(Error::DuplicateShare));
    let mut changed = s.clone();
    changed[2].y[0] = changed[2].y[0].add(si_secret_sharing::FiniteField::ONE);
    assert_eq!(
        Reconstructor::reconstruct(&changed),
        Err(Error::InconsistentShares)
    );
    let mut long = s.clone();
    long[0].secret_len = usize::MAX;
    assert!(Reconstructor::reconstruct(&long).is_err());
    assert!(Reconstructor::verify(&s, b"hello"));
    assert!(!Reconstructor::verify(&s, b"hellp"));
    assert!(ThresholdScheme::new(5, 1).is_err());
    assert!(ThresholdScheme::majority(0).is_err());
    assert_eq!(FeldmanVSS::split(b"x", 3, 2), Err(Error::NotSupported));
}
