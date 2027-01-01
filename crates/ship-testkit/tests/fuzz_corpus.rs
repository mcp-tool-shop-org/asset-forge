use ship_export::{export_glb, AssetManifest};
use ship_hull::curves::{ControlPoint, EndpointConfig, LongitudinalCurve};
use ship_hull::generate::generate_ship;
use ship_schema::spec::{
    BowStyle, BulwarkStyle, CamberStyle, HullProfile, SloopAssetSpec, SloopVariantArchetype,
    SternStyle,
};
use ship_schema::{migrate_to_current, validate_spec};

/// Deterministic PRNG for corpus regression tests (no external crate needed).
struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_byte(&mut self) -> u8 {
        (self.next_u64() & 0xff) as u8
    }

    fn fill_bytes(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            *b = self.next_byte();
        }
    }
}

fn assert_valid_glb(glb: &[u8]) {
    assert!(glb.len() >= 28, "GLB too short: {}", glb.len());
    assert_eq!(&glb[0..4], b"glTF", "GLB magic mismatch");
    assert_eq!(
        u32::from_le_bytes(glb[4..8].try_into().unwrap()),
        2,
        "GLB version mismatch"
    );
    let total_len = u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize;
    assert_eq!(total_len, glb.len(), "GLB total length header mismatch");
    assert_eq!(glb.len() % 4, 0, "GLB not 4-byte aligned");

    let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    assert_eq!(&glb[16..20], b"JSON", "missing JSON chunk");
    assert!(20 + json_len + 8 <= glb.len(), "JSON chunk overruns buffer");
    let json_val: serde_json::Value =
        serde_json::from_slice(&glb[20..20 + json_len]).expect("GLB JSON chunk must be valid JSON");
    assert_eq!(json_val["asset"]["version"], "2.0");

    let bin_hdr = 20 + json_len;
    let bin_len = u32::from_le_bytes(glb[bin_hdr..bin_hdr + 4].try_into().unwrap()) as usize;
    assert_eq!(
        &glb[bin_hdr + 4..bin_hdr + 8],
        b"BIN\0",
        "missing BIN chunk"
    );
    assert_eq!(
        bin_hdr + 8 + bin_len,
        total_len,
        "BIN chunk length mismatch"
    );
}

#[test]
fn corpus_malformed_json_specs_and_manifests_never_panic() {
    let mut nested = String::with_capacity(512);
    for _ in 0..128 {
        nested.push_str("{\"a\":");
    }
    nested.push('0');
    for _ in 0..128 {
        nested.push('}');
    }

    let cases: Vec<&[u8]> = vec![
        b"",
        b"{}",
        b"null",
        b"[]",
        b"{\"version\": 1}",
        b"{\"version\": 999999999999}",
        b"{\"kind\": \"ship\", \"version\": -1}",
        b"\xff\xfe\x00\x01invalid-utf8",
        b"{\"name\": \"\\u0000\", \"version\": 2}",
        nested.as_bytes(),
    ];

    for input in cases {
        let _ = serde_json::from_slice::<SloopAssetSpec>(input);
        let _ = serde_json::from_slice::<AssetManifest>(input);
    }

    // Seeded random byte slices against both JSON entry points.
    let mut rng = XorShift64(0xA55E_7F09_E001_CAFE);
    let mut buf = [0u8; 96];
    for len in 0..=buf.len() {
        rng.fill_bytes(&mut buf[..len]);
        let _ = serde_json::from_slice::<SloopAssetSpec>(&buf[..len]);
        let _ = serde_json::from_slice::<AssetManifest>(&buf[..len]);
    }
}

#[test]
fn corpus_curve_eval_handles_adversarial_inputs() {
    // Rejection cases: too few, unsorted, duplicate u, non-finite.
    assert!(LongitudinalCurve::new(vec![], EndpointConfig::default()).is_err());
    assert!(LongitudinalCurve::new(
        vec![ControlPoint { u: 0.0, value: 1.0 }],
        EndpointConfig::default(),
    )
    .is_err());
    assert!(LongitudinalCurve::new(
        vec![
            ControlPoint { u: 0.5, value: 1.0 },
            ControlPoint { u: 0.5, value: 2.0 },
        ],
        EndpointConfig::default(),
    )
    .is_err());
    assert!(LongitudinalCurve::new(
        vec![
            ControlPoint {
                u: 0.0,
                value: f64::INFINITY
            },
            ControlPoint { u: 1.0, value: 1.0 },
        ],
        EndpointConfig::default(),
    )
    .is_err());

    // Valid degenerate & steep curves must evaluate without panicking.
    let edge_curves = vec![
        vec![
            ControlPoint { u: 0.0, value: 0.0 },
            ControlPoint {
                u: 1e-13,
                value: 1.0,
            },
            ControlPoint {
                u: 1.0,
                value: -1e6,
            },
        ],
        vec![
            ControlPoint {
                u: -100.0,
                value: 1e12,
            },
            ControlPoint { u: 0.0, value: 0.0 },
            ControlPoint {
                u: 100.0,
                value: -1e12,
            },
        ],
    ];
    for pts in edge_curves {
        let curve = LongitudinalCurve::new(pts, EndpointConfig::default()).unwrap();
        for q in [
            -1e9,
            -1.0,
            0.0,
            0.5e-13,
            0.5,
            1.0,
            1e9,
            f64::NAN,
            f64::INFINITY,
        ] {
            let _ = curve.eval(q);
        }
    }

    // Seeded random curves.
    let mut rng = XorShift64(0xC09E_F022_1337_BEEF);
    for _ in 0..100 {
        let n = 2 + (rng.next_byte() as usize % 12);
        let mut u = 0.0f64;
        let mut pts = Vec::with_capacity(n);
        for _ in 0..n {
            u += 0.01 + (f64::from(rng.next_byte()) / 255.0);
            let val = (f64::from(rng.next_byte()) - 127.5) * 0.1;
            pts.push(ControlPoint { u, value: val });
        }
        let curve = LongitudinalCurve::new(pts, EndpointConfig::default()).unwrap();
        for step in 0..=10 {
            let q = u * (step as f64 / 10.0);
            let v = curve.eval(q);
            assert!(
                v.is_finite(),
                "finite curve produced non-finite value at q={q}"
            );
        }
    }
}

#[test]
fn corpus_mutated_specs_generate_and_export_valid_glb() {
    let archetypes = SloopVariantArchetype::all();
    let edge_names = [
        "Sloop / Classic Runner",
        "   ---   ",
        "Ship #42 (Ümlaut & 日本語)",
        "a",
        "!!!@@@###",
    ];

    let mut rng = XorShift64(0x5100_9F09_6E20_26AA);
    let mut data = [0u8; 24];

    for case in 0..120 {
        rng.fill_bytes(&mut data);
        let mut spec = archetypes[(data[0] as usize) % archetypes.len()].default_spec();
        spec.version = if data[1] & 1 == 0 { 1 } else { 2 };
        spec.name = edge_names[case % edge_names.len()].to_string();

        let lerp = |min: f64, max: f64, b: u8| min + (max - min) * (f64::from(b) / 255.0);

        spec.dimensions.overall_length = lerp(4.0, 30.0, data[2]);
        spec.dimensions.beam = lerp(1.0, 10.0, data[3]);
        spec.dimensions.draft_visual = lerp(0.3, 3.0, data[4]);
        spec.dimensions.freeboard = lerp(0.4, 3.0, data[5]);
        spec.dimensions.mast_height = lerp(3.0, 20.0, data[6]);
        spec.dimensions.bowsprit_length = lerp(0.0, 8.0, data[7]);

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
        spec.hull.keel_depth = lerp(0.1, 2.0, data[11]);
        spec.hull.tumblehome = f64::from(data[12]) / 255.0;
        spec.hull.sheer = f64::from(data[13]) / 255.0;
        spec.hull.fullness = f64::from(data[14]) / 255.0;
        spec.hull.rake = f64::from(data[15]) / 255.0;
        spec.hull.quarterdeck_height = lerp(0.0, 2.0, data[16]);
        spec.hull.transom_width = f64::from(data[17]) / 255.0;

        spec.deck.cabin = (data[18] & 1) != 0;
        if spec.deck.cabin && spec.deck.cabin_length <= 0.0 {
            spec.deck.cabin_length = 1.5;
        }
        spec.deck.wheel = (data[18] & 2) != 0;
        spec.deck.tiller = (data[18] & 4) != 0;
        spec.deck.hatch_count = data[19] % 6;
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
        spec.style.detail_density = f64::from(data[22]) / 255.0;
        spec.style.edge_chunkiness = f64::from(data[23]) / 255.0;

        let migrated = migrate_to_current(spec);
        let errors = validate_spec(&migrated);
        assert!(
            errors.is_empty(),
            "case {case} unexpectedly invalid: {errors:?}"
        );

        let ship = generate_ship(&migrated)
            .unwrap_or_else(|e| panic!("case {case} generation failed: {e}"));
        let (glb, manifest) = export_glb(&migrated, &ship)
            .unwrap_or_else(|e| panic!("case {case} export failed: {e}"));

        assert_valid_glb(&glb);
        assert!(manifest.vertex_count > 0);
        assert!(manifest.triangle_count > 0);

        // Verify manifest round-trips cleanly through serde_json.
        let json = serde_json::to_string(&manifest).unwrap();
        let roundtrip: AssetManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(roundtrip.name, manifest.name);
        assert_eq!(roundtrip.vertex_count, manifest.vertex_count);
    }
}
