# Cross-Implementation Compatibility Vectors

This directory holds JSON payloads that represent the wire format produced by
different BO4E implementations. The Rust test suite deserializes all of them to
verify rubo4e can read what other implementations emit.

That covers the **inbound** direction. The `outbound_tests` module in
`tests/compat.rs` checks that JSON rubo4e *produces* carries `_typ` and
`_version` on both BOs and COMs, as other implementations emit.

## Directory layout

```
compat/
├── python/        — Payloads representing BO4E-python output format
│   ├── marktlokation.json
│   ├── messlokation.json
│   ├── vertrag.json
│   └── rechnung.json
└── go/            — Payloads representing go-bo4e output format
    ├── marktlokation.json
    ├── messlokation.json
    ├── vertrag.json
    └── rechnung.json
```

## How to regenerate vectors

### Python (BO4E-python ≥ v202607.0.0)

```bash
pip install bo4e
python - <<'EOF'
import json
from bo4e import Marktlokation, Sparte, Energierichtung, Bilanzierungsmethode, Netzebene, Adresse

malo = Marktlokation(
    marktlokations_id="51238696781",
    sparte=Sparte.GAS,
    energierichtung=Energierichtung.EINSP,
    bilanzierungsmethode=Bilanzierungsmethode.PAUSCHAL,
    netzebene=Netzebene.NSP,
    lokationsadresse=Adresse(postleitzahl="10115", ort="Berlin", strasse="Unter den Linden", hausnummer="1"),
)
print(malo.model_dump_json(by_alias=True, exclude_none=True, indent=2))
EOF
```

Update `python/marktlokation.json` with the printed output.

Repeat for the other types (`Messlokation`, `Vertrag`, `Rechnung`).

### Go (go-bo4e)

Instantiate the structs in a small Go program and use `json.MarshalIndent`.
Note that go-bo4e writes decimals as JSON numbers where BO4E-python writes
strings; the vectors keep both spellings on purpose.

## Running the tests

```bash
cargo test --features json,versioned --test compat
```

## When to update

Update these vectors whenever:
- A new BO4E schema version is adopted (update `_typ` / `_version` strings)
- A field is renamed or retyped upstream
