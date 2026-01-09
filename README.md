# solana-tut (Rust + Solana DX taste)

This repo contains a minimal Solana program written in Rust plus a fast test using the
Mollusk SVM harness.

## What’s included

- `programs/simple_counter`: a tiny Solana program that increments a `u64` counter stored in a
  program-owned account.
- `programs/simple_counter/tests/mollusk.rs`: runs the program as SBF/ELF via Mollusk (no local
  validator).

## Program behavior

Instruction set:

- `Increment` (`tag = 0`)
  - Accounts:
    1. `[writable]` counter account (must be owned by the program)
    2. `[signer]` authority
  - Effect: `count = count + 1` (checked; overflow errors)

## Running tests

From the repo root:

```bash
cargo make test
```

