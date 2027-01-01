#![no_main]

use libfuzzer_sys::fuzz_target;
use rubo4e::current::AnyBo;
use rubo4e::json::{Bo4eExtensions, Bo4eJsonExt, JsonOptions};
use rubo4e::prelude::Validate;
use rubo4e::Bo4eStrict;

// Any document of any type: reading and validating must not panic, and writing
// must not change what was read.
fuzz_target!(|data: &[u8]| {
    let read = AnyBo::from_json(data);
    // Plain serde goes through `serde_json::Value` instead of the text.
    let plain = serde_json::from_slice::<AnyBo>(data);
    let Ok(bo) = read else { return };
    assert_eq!(plain.expect("plain serde is the more lenient reader"), bo);

    let _ = bo.validate();
    if let AnyBo::Bilanzierung(v) = &bo {
        let _ = v.bilanzkreis_checked();
    }
    let _ = bo.ensure_known_enums();
    let _ = bo.extension_paths();
    let _ = AnyBo::from_json_with(data, &JsonOptions::new().max_depth(8).max_containers(64));

    // A timestamp can be read that RFC 3339 cannot write.
    let Ok(text) = bo.to_json() else { return };
    let canonical = bo.to_json_canonical().expect("same content");
    assert_eq!(AnyBo::from_json(&text).expect("own output"), bo);
    let again = AnyBo::from_json(&canonical).expect("own canonical output");
    assert_eq!(again, bo);
    assert_eq!(again.to_json_canonical().expect("same content"), canonical);
});
