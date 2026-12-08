#![no_main]

use libfuzzer_sys::fuzz_target;
use ship_hull::curves::{ControlPoint, EndpointConfig, LongitudinalCurve};

fn read_f64(bytes: &[u8]) -> f64 {
    let arr: [u8; 8] = bytes.try_into().unwrap();
    f64::from_le_bytes(arr)
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 32 {
        return;
    }

    let config = EndpointConfig {
        stern_tangent_scale: read_f64(&data[0..8]),
        stern_slope_cap: read_f64(&data[8..16]),
        bow_tangent_scale: read_f64(&data[16..24]),
        bow_slope_cap: read_f64(&data[24..32]),
    };

    let rest = &data[32..];
    let pair_count = (rest.len() / 16).min(64);
    let mut points = Vec::with_capacity(pair_count);
    for i in 0..pair_count {
        let base = i * 16;
        points.push(ControlPoint {
            u: read_f64(&rest[base..base + 8]),
            value: read_f64(&rest[base + 8..base + 16]),
        });
    }

    if let Ok(curve) = LongitudinalCurve::new(points, config) {
        let first_u = curve.points()[0].u;
        let last_u = curve.points()[curve.len() - 1].u;
        let _ = curve.eval(first_u);
        let _ = curve.eval(last_u);
        let _ = curve.eval(first_u - 1.0);
        let _ = curve.eval(last_u + 1.0);
        let _ = curve.eval(0.5 * (first_u + last_u));
        let _ = curve.eval(f64::NAN);

        for chunk in rest.chunks_exact(8).take(16) {
            let _ = curve.eval(read_f64(chunk));
        }
    }
});
