#![no_main]

use libfuzzer_sys::fuzz_target;
use ship_export::{export_glb, AssetManifest};
use ship_hull::generate::generate_ship;
use ship_schema::spec::{
    BowStyle, BulwarkStyle, CamberStyle, HullProfile, SloopVariantArchetype, SternStyle,
};
use ship_schema::{migrate_to_current, validate_spec};

fn unit_f64(byte: u8) -> f64 {
    f64::from(byte) / 255.0
}

fn lerp(min: f64, max: f64, byte: u8) -> f64 {
    min + (max - min) * unit_f64(byte)
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 24 {
        return;
    }

    let archetypes = SloopVariantArchetype::all();
    let mut spec = archetypes[(data[0] as usize) % archetypes.len()].default_spec();
    spec.version = if data[1] & 1 == 0 { 1 } else { 2 };

    // Fuzz ship name (exercises slug generation & JSON escaping).
    if let Ok(name) = std::str::from_utf8(&data[24..data.len().min(88)]) {
        if !name.is_empty() {
            spec.name = name.to_string();
        }
    }

    spec.dimensions.overall_length = lerp(3.0, 40.0, data[2]);
    spec.dimensions.beam = lerp(0.8, 12.0, data[3]);
    spec.dimensions.draft_visual = lerp(0.2, 4.0, data[4]);
    spec.dimensions.freeboard = lerp(0.3, 4.0, data[5]);
    spec.dimensions.mast_height = lerp(2.0, 25.0, data[6]);
    spec.dimensions.bowsprit_length = lerp(0.0, 10.0, data[7]);

    spec.hull.profile = match data[8] % 4 {
        0 => HullProfile::Swift,
        1 => HullProfile::Balanced,
        2 => HullProfile::CargoLight,
        _ => HullProfile::NavyLight,
    };
    spec.hull.bow_style = match data[9] % 4 {
        0 => BowStyle::Needle,
        1 => BowStyle::Raked,
        2 => BowStyle::Rounded,
        _ => BowStyle::Reinforced,
    };
    spec.hull.stern_style = match data[10] % 4 {
        0 => SternStyle::Simple,
        1 => SternStyle::Rounded,
        2 => SternStyle::Square,
        _ => SternStyle::OrnateLight,
    };
    spec.hull.keel_depth = lerp(0.0, 2.0, data[11]);
    spec.hull.tumblehome = unit_f64(data[12]);
    spec.hull.sheer = unit_f64(data[13]);
    spec.hull.fullness = unit_f64(data[14]);
    spec.hull.rake = unit_f64(data[15]);
    spec.hull.quarterdeck_height = lerp(0.0, 2.5, data[16]);
    spec.hull.transom_width = unit_f64(data[17]);

    spec.deck.cabin = (data[18] & 1) != 0;
    if spec.deck.cabin && spec.deck.cabin_length <= 0.0 {
        spec.deck.cabin_length = 1.5;
    }
    spec.deck.wheel = (data[18] & 2) != 0;
    spec.deck.tiller = (data[18] & 4) != 0;
    spec.deck.hatch_count = data[19] % 8;
    spec.deck.bulwark_style = match data[20] % 3 {
        0 => BulwarkStyle::OpenRail,
        1 => BulwarkStyle::SolidLow,
        _ => BulwarkStyle::SolidMedium,
    };

    spec.sails.reefed = (data[21] & 1) != 0;
    spec.sails.furled_jib = (data[21] & 2) != 0;
    spec.sails.camber_style = match data[21] % 3 {
        0 => CamberStyle::Flat,
        1 => CamberStyle::LightBillow,
        _ => CamberStyle::Full,
    };
    spec.style.detail_density = unit_f64(data[22]);
    spec.style.edge_chunkiness = unit_f64(data[23]);

    let spec = migrate_to_current(spec);
    if !validate_spec(&spec).is_empty() {
        return;
    }

    if let Ok(ship) = generate_ship(&spec) {
        let (glb, manifest) = export_glb(&spec, &ship).expect("valid ship should export GLB");
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(u32::from_le_bytes(glb[4..8].try_into().unwrap()), 2);
        let total_len = u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize;
        assert_eq!(total_len, glb.len());

        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        assert_eq!(&glb[16..20], b"JSON");
        let json_slice = &glb[20..20 + json_len];
        let parsed: serde_json::Value =
            serde_json::from_slice(json_slice).expect("GLB JSON chunk must parse");
        assert_eq!(parsed["asset"]["version"], "2.0");

        let bin_header = 20 + json_len;
        let bin_len = u32::from_le_bytes(glb[bin_header..bin_header + 4].try_into().unwrap()) as usize;
        assert_eq!(&glb[bin_header + 4..bin_header + 8], b"BIN\0");
        assert_eq!(bin_header + 8 + bin_len, total_len);

        let roundtrip: AssetManifest =
            serde_json::from_str(&serde_json::to_string(&manifest).unwrap()).unwrap();
        assert_eq!(roundtrip.name, manifest.name);
        assert_eq!(roundtrip.vertex_count, manifest.vertex_count);
    }
});
