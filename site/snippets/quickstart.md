```rust
use rubo4e::current::Marktlokation;
use rubo4e::json::Bo4eJsonExt;
use rubo4e::Bo4eStrict;

// Limits on size and depth apply while reading; an error names the field.
let malo = Marktlokation::from_json(&body)?;

// An enum value from a newer schema is kept, not refused.
// Ask where that is not good enough.
malo.ensure_known_enums()?;

// From here it is ordinary Rust: the ID already verified its own check digit.
if let Some(id) = &malo.marktlokations_id {
    println!("{id}");
}
```
