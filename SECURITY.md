# Security policy

## Reporting a vulnerability

Report privately through
[GitHub's private vulnerability reporting](https://github.com/hupe1980/rubo4e/security/advisories/new),
not in a public issue. Say which version, which features, what input, and what
happens; a payload that shows it helps most. Replace real market-location IDs,
names and addresses before you send one.

## Supported versions

The latest minor release receives fixes. Before 1.0, older ones do not.

## What counts as a vulnerability

BO4E documents come from other market participants. These are defects of this crate:

- a panic, stack overflow or undefined behaviour on any input (the crate is
  `#![forbid(unsafe_code)]`);
- a way around the limits of the JSON reader (`Bo4eJsonExt::from_json`, `JsonOptions`);
- an identifier type holding a value its constructor would reject.

## What it does not protect against

- **Plain `serde_json::from_str` has only serde_json's own recursion limit.** For
  input you do not trust, use `Bo4eJsonExt::from_json`, and cap the size of the
  request before you read it into memory.
- **Decoding is lenient by default.** Unknown enum values and unknown fields are
  accepted; use `Bo4eStrict` where that matters.
- **A valid check digit is not proof that an identifier exists** or belongs to
  the sender.
- **Payloads hold personal data.** Errors and `Debug` output can contain the
  values that were decoded; treat logs of them accordingly.

## Dependencies

`thiserror` is the only dependency that is always on. CI checks both lock files
against the RustSec advisory database with every feature enabled.
