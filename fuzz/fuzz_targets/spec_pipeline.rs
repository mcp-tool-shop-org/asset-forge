#![no_main]

use libfuzzer_sys::fuzz_target;
use ship_export::{export_glb, AssetManifest};
use ship_hull::generate::generate_ship;
use ship_schema::{migrate_to_current, validate_spec, SloopAssetSpec};

fuzz_target!(|data: &[u8]| {
    // 1. Fuzz AssetManifest JSON deserialization directly.
    if let Ok(manifest) = serde_json::from_slice::<AssetManifest>(data) {
        let _ = serde_json::to_string(&manifest);
    }

    // 2. Fuzz SloopAssetSpec JSON deserialization -> migration -> validation -> geometry -> GLB.
    let Ok(spec) = serde_json::from_slice::<SloopAssetSpec>(data) else {
        return;
    };

    let migrated = migrate_to_current(spec);
    if !validate_spec(&migrated).is_empty() {
        return;
    }

    if let Ok(ship) = generate_ship(&migrated) {
        if let Ok((glb, manifest)) = export_glb(&migrated, &ship) {
            assert!(glb.len() >= 28);
            assert_eq!(&glb[0..4], b"glTF");
            assert_eq!(u32::from_le_bytes(glb[4..8].try_into().unwrap()), 2);
            let stated_len = u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize;
            assert_eq!(glb.len(), stated_len);
            assert_eq!(glb.len() % 4, 0);
            let _ = serde_json::to_string(&manifest);
        }
    }
});
