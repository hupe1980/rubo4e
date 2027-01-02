+++
title = "Documentation"
description = "Guides to rubo4e, the BO4E library for Rust: identifiers, JSON, validation, time series, schema versions and integrations."
sort_by = "weight"
template = "section.html"
page_template = "page.html"
insert_anchor_links = "left"
+++

These guides explain the concepts and the domain rules. For signatures, see the
[API reference](https://docs.rs/rubo4e).

| You want to | Read |
|---|---|
| check a MaLo-ID, EIC or OBIS code | [Identifiers](@/docs/identifiers.md) |
| read and write BO4E JSON | [Serialization](@/docs/serialization.md) |
| check a document against BO4E's rules | [Validation](@/docs/validation.md) |
| total a load profile or a meter register | [Time Series & Units](@/docs/timeseries.md) |
| carry a fact BO4E has no field for | [Beyond the Schema](@/docs/beyond-the-schema.md) |
| choose Cargo features | [Architecture](@/docs/architecture.md#feature-gate-reference) |

## Status

Released and in use, and before 1.0: a minor release may change the API, as the
[changelog](https://github.com/hupe1980/rubo4e/blob/main/CHANGELOG.md) states.

**Proven**, by tests that run on every change:

- Output of BO4E-python, go-bo4e and BO4E-dotnet is read, with a pinned result for
  each document.
- BO4E-python reads every type as rubo4e writes it, and finds the same values.
- Unknown fields and enum values are written back unchanged.
- Every rule of `.validate()` quotes a sentence that is in the schema.
- Every accepted identifier matches the pattern published for it.

**Not proven:**

- That go-bo4e or BO4E-dotnet read what rubo4e writes. Both implement an older model
  than the published schema.
- A second schema series next to `v202607`. BO4E has not published one.
