# Changelog

## 0.2.0

Rewritten to the textbook construction. Shares made by 0.1 cannot be read.

- Secrets are byte strings, cut into 15-byte blocks, each shared with fresh
  coefficients drawn uniformly from the field by the operating system.
- Bad input is an error, not a panic or a silently reduced or wrong value.
- Feldman VSS returns "not supported".
- The modulus is fixed at `2^127 - 1`; `num-bigint` is gone.
- Licence: MIT.
