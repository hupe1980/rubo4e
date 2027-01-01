+++
title = "Schema Versioning"
description = "How BO4E schema releases map to Rust modules, what rubo4e::current and rubo4e::v202607 guarantee, and how to dispatch on _version."
weight = 50
+++

Each BO4E schema series is one Rust module behind the feature `versioned`. There is
one today:

| Series | Module | Built from | `_version` in a payload |
|---|---|---|---|
| v202607 | `rubo4e::v202607` | BO4E release v202607.1.0 | `202607.1.0` |

`rubo4e::current` is the newest series.

The Git tag of a BO4E release starts with `v`; the `_version` inside a payload does
not. Both facts are constants on every BO and COM:

```rust
use rubo4e::{current::Rechnung, Bo4eTyped};

assert_eq!(Rechnung::SCHEMA_VERSION, "202607.1.0");   // equals a payload's `_version`
assert_eq!(Rechnung::SCHEMA_SERIES,  "202607");       // what to dispatch on
```

## Multi-version Dispatch

If you store the version next to the payload, match on the **series**:

```rust
use rubo4e::v202607;

fn process_rechnung(json: &str, version: &str) -> Result<(), Box<dyn std::error::Error>> {
    // "202607.1.0" → "202607"
    match version.split('.').next() {
        Some("202607") => handle_v202607(serde_json::from_str::<v202607::Rechnung>(json)?),
        _ => Err(format!("unsupported schema version: {version}").into()),
    }
}
```

**Do not match on the full `_version`.** BO4E publishes releases inside a series. A
sender one release ahead writes another `_version`, and the `v202607` types still
read its payload.

Two series have different fields, and mapping between them is a decision about your
data, so rubo4e has no migration API.

## `rubo4e::current` — Moving Alias

```rust
use rubo4e::current::Vertrag;   // the newest series, moves with crate updates
use rubo4e::v202607::Vertrag;   // stays on this series
```

### What pinning does, and does not, buy you

| Path                   | What a **minor `rubo4e` bump** can do to it |
|------------------------|---------------------------------------------|
| `rubo4e::v202607::Foo` | Keep the **series**. Field names stay put; a field's Rust type changes only as a breaking fix listed in the CHANGELOG. Enum membership can still move, because BO4E itself moves it inside a series. |
| `rubo4e::current::Foo` | Anything the above can do, **plus jump to a new series** — renamed fields, retyped fields, whole types added or removed. |

The module path pins the series. Only the crate version pins the values: BO4E adds
and removes enum values, and even types, inside a series. If a set of values must
not change under you, pin the crate (`rubo4e = "=0.17.0"`) and upgrade deliberately.

A test can guard a list you keep elsewhere, such as a SQL `CHECK`:

```rust
use rubo4e::{Bo4eEnum, v202607::Zaehlertyp};

#[test]
fn sql_check_list_matches_the_schema() {
    let mut sql: Vec<&str> = load_check_list();     // your migration's CHECK list
    let mut schema: Vec<&str> = Zaehlertyp::VARIANTS.iter().map(|v| v.as_wire()).collect();
    sql.sort_unstable();
    schema.sort_unstable();
    assert_eq!(sql, schema);
}
```

The [changelog](https://github.com/hupe1980/rubo4e/blob/main/CHANGELOG.md) lists
every enum value a release adds or removes under **Schema deltas**.

## Upgrading within a series

For maintainers. The module path stays the same:

```bash
just download-schemas <new tag>          # into generator/schemas/
git rm -r generator/schemas/<old tag>    # one snapshot per series
just generate
just ci
```

The generator also deletes the files of types BO4E removed. Workflows, tests and the
site read the tag from the directory name, so the only manual edits are the table at
the top of this page, the one in the README, `schema_version` in `site/zola.toml`
(a test compares it), and the changelog's **Schema deltas**.

## Adding a New Schema Series

For maintainers:

1. `just download-schemas v202701.0.0`, then `just generate v202701.0.0`. This
   writes `src/generated/v202701/`.
2. In `src/lib.rs`, add `pub mod v202701` beside `v202607`, and point `current` at
   it.
3. In `src/validation/mod.rs`, advance `impl_validators!` and `validation::current`.
   Every other hand-written module uses `crate::current`, and
   [a test](https://github.com/hupe1980/rubo4e/blob/main/tests/current_series_alignment.rs)
   fails if one names a series.
4. Fix what no longer compiles: a field BO4E renamed or retyped is a compile error.
5. Update the tables and record the **Schema deltas**.
