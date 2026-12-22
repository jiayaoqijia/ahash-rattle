# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**aHash is not a cryptographic hash.** It is meant to keep the keys of a hash map from being chosen to collide, when
its seeds are secret. Nothing here proves how well it does that, and the proofs say nothing about collisions.

**Nothing is proved about time.** The code branches on the number of bytes in a write, and on nothing else, but
whether the compiled code takes the same time for every seed and message is neither proved nor measured.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/ahash-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the seeds, the bytes or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or a number that the Rust crate's fallback hasher doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Differences in time between seeds or messages.
- `RandomState::new` and `AHasher::default` end the program if the system gives no random bytes, as the crate does.
- Numbers written with `write_u8` to `write_u64` and `write_usize` depend on the first two seeds only, as in the crate.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org)'s advisory database has no advisory for the Rust crate `ahash` (looked up on
2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
