use super::*;

#[test]
fn test_radians_degrees() {
    assert!((radians(180.0) - K_PI).abs() < 1e-15);
    assert!((degrees(K_PI) - 180.0).abs() < 1e-12);
    assert!((radians(90.0) - K_HALF_PI).abs() < 1e-15);
}

#[test]
fn test_smoothstep() {
    assert_eq!(smoothstep(0.0, 1.0, 0.0), 0.0);
    assert_eq!(smoothstep(0.0, 1.0, 1.0), 1.0);
    let mid = smoothstep(0.0, 1.0, 0.5);
    assert!((mid - 0.5).abs() < 1e-15);
}

#[test]
fn test_sind_cosd() {
    assert!((sind(0.0)).abs() < 1e-15);
    assert!((sind(90.0) - 1.0).abs() < 1e-15);
    assert!((sind(180.0)).abs() < 1e-15);
    assert!((sind(270.0) + 1.0).abs() < 1e-15);
    assert!((sind(360.0)).abs() < 1e-15);
    assert!((cosd(0.0) - 1.0).abs() < 1e-15);
    assert!((cosd(90.0)).abs() < 1e-15);
    assert!((cosd(180.0) + 1.0).abs() < 1e-15);
}

#[test]
fn test_box_default() {
    let b = Box::new();
    assert!(b.min.x.is_infinite() && b.min.x > 0.0);
    assert!(b.max.x.is_infinite() && b.max.x < 0.0);
}

#[test]
fn test_box_from_points() {
    let b = Box::from_points(Vec3::new(1.0, 2.0, 3.0), Vec3::new(-1.0, -2.0, -3.0));
    assert_eq!(b.min, Vec3::new(-1.0, -2.0, -3.0));
    assert_eq!(b.max, Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn test_box_size_center() {
    let b = Box::from_points(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(b.size(), Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(b.center(), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn test_box_scale() {
    let b = Box::from_points(Vec3::new(-3.0, -1.0, -1.0), Vec3::new(2.0, 1.0, 1.0));
    assert_eq!(b.scale(), 3.0);
}

#[test]
fn test_box_contains() {
    let b = Box::from_points(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    assert!(b.contains_point(Vec3::new(0.5, 0.5, 0.5)));
    assert!(b.contains_point(Vec3::new(0.0, 0.0, 0.0)));
    assert!(!b.contains_point(Vec3::new(1.5, 0.5, 0.5)));
}

#[test]
fn test_box_union() {
    let mut b = Box::from_points(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    b.union_point(Vec3::new(2.0, 2.0, 2.0));
    assert_eq!(b.max, Vec3::new(2.0, 2.0, 2.0));
}

#[test]
fn test_box_overlap() {
    let a = Box::from_points(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    let b = Box::from_points(Vec3::new(0.5, 0.5, 0.5), Vec3::new(1.5, 1.5, 1.5));
    let c = Box::from_points(Vec3::new(2.0, 2.0, 2.0), Vec3::new(3.0, 3.0, 3.0));
    assert!(a.does_overlap_box(&b));
    assert!(!a.does_overlap_box(&c));
}

#[test]
fn test_rect_basic() {
    let r = Rect::from_points(Vec2::new(0.0, 0.0), Vec2::new(3.0, 4.0));
    assert_eq!(r.size(), Vec2::new(3.0, 4.0));
    assert!((r.area() - 12.0).abs() < 1e-15);
    assert_eq!(r.center(), Vec2::new(1.5, 2.0));
}

#[test]
fn test_next_halfedge() {
    assert_eq!(next_halfedge(0), 1);
    assert_eq!(next_halfedge(1), 2);
    assert_eq!(next_halfedge(2), 0);
    assert_eq!(next_halfedge(3), 4);
    assert_eq!(next_halfedge(5), 3);
}

#[test]
fn test_halfedge_forward() {
    let h = Halfedge {
        start_vert: 1,
        end_vert: 3,
        paired_halfedge: 0,
        prop_vert: 0,
    };
    assert!(h.is_forward());
    let h2 = Halfedge {
        start_vert: 3,
        end_vert: 1,
        paired_halfedge: 0,
        prop_vert: 0,
    };
    assert!(!h2.is_forward());
}

#[test]
fn test_tri_ref_same_face() {
    let a = TriRef {
        mesh_id: 1,
        original_id: 2,
        face_id: 3,
        coplanar_id: 4,
    };
    let b = TriRef {
        mesh_id: 1,
        original_id: 99,
        face_id: 3,
        coplanar_id: 4,
    };
    assert!(a.same_face(&b));
    let c = TriRef {
        mesh_id: 1,
        original_id: 2,
        face_id: 99,
        coplanar_id: 4,
    };
    assert!(!a.same_face(&c));
}

#[test]
fn test_tmp_edge_ordering() {
    // Verify min/max normalization
    let e1 = TmpEdge::new(5, 2, 0);
    assert_eq!(e1.first, 2);
    assert_eq!(e1.second, 5);
    // Ordering: only first/second matter for Ord, not halfedge_idx
    let e2 = TmpEdge::new(2, 5, 1);
    assert_eq!(e1.cmp(&e2), std::cmp::Ordering::Equal);
    // e1 < e3
    let e3 = TmpEdge::new(3, 5, 0);
    assert!(e1 < e3);
}

#[test]
fn test_quality_segments() {
    Quality::reset_to_defaults();
    // C++ formula: min(360/angle, 2πr/length) + 3, rounded down to multiple of 4
    // For radius=1.0: min(36, 6) + 3 = 9, rounded down = 8
    let n = Quality::get_circular_segments(1.0);
    assert_eq!(n, 8);
    assert_eq!(n % 4, 0);
    // For radius=50: min(36, 314) + 3 = 39, rounded down = 36
    let n50 = Quality::get_circular_segments(50.0);
    assert_eq!(n50, 36);
}

#[test]
fn test_error_display() {
    assert_eq!(Error::NoError.to_str(), "No Error");
    assert_eq!(Error::NotManifold.to_str(), "Not Manifold");
}

/// Huge angles used to break `sind` / `cosd`: the quotient `x / 90` was
/// cast to `i64` (saturating from ~8.3e20 on, then overflowing on the
/// `quo += 1` fix-up: a panic in debug, garbage in release), from 2^54 - 16
/// on the old `sind` was wrong whenever `quo * 90` rounded (about half the
/// time), and `cosd`'s `x + 90` rounded for odd x just under 2^53 and for
/// every x from 2^54 on, back to `x` itself in the end. Every double
/// from 2^52 on is an integer, so the true answer is the one for its residue
/// mod 360, which is what C++ `std::remquo` gives.
#[test]
fn test_sind_cosd_huge_angles_reduce_exactly() {
    // 10^21 is exact; 10^21 = 0 (mod 8) and 10 (mod 45), so 280 (mod 360).
    assert_eq!(1e21 % 360.0, 280.0);
    assert_eq!(sind(1e21).to_bits(), sind(280.0).to_bits());
    assert_eq!(cosd(1e21).to_bits(), cosd(280.0).to_bits());
    assert_eq!(sind(-1e21).to_bits(), (-sind(280.0)).to_bits());
    assert_eq!(cosd(-1e21).to_bits(), cosd(-280.0).to_bits());
    // 2^60 = 0 (mod 8) and 1 (mod 45, as 2^12 = 1 mod 45), so 136 (mod 360).
    let two_60 = 2f64.powi(60);
    assert_eq!(two_60 % 360.0, 136.0);
    assert_eq!(sind(two_60).to_bits(), sind(136.0).to_bits());
    assert_eq!(cosd(two_60).to_bits(), cosd(136.0).to_bits());
    assert_eq!(sind(-two_60).to_bits(), sind(-136.0).to_bits());
    assert_eq!(cosd(-two_60).to_bits(), cosd(-136.0).to_bits());
    // 2^53 - 1 is odd, so `x + 90` rounds to 2^53 + 88 and the old `cosd`
    // gave cos 30 degrees for an angle of 31 (mod 360). The residue is taken
    // with integer arithmetic so it does not lean on `%` on doubles. For the
    // negative, `x + 90` is exact and the plain path is kept.
    let odd = 9007199254740991u64;
    let odd_residue = (odd % 360) as f64;
    assert_eq!(odd_residue, 31.0);
    assert_eq!(cosd(odd as f64).to_bits(), cosd(odd_residue).to_bits());
    assert_eq!(cosd(-(odd as f64)).to_bits(), cosd(-odd_residue).to_bits());
    assert_eq!(sind(odd as f64).to_bits(), sind(odd_residue).to_bits());
    for x in [f64::MAX, -f64::MAX] {
        let r = x % 360.0;
        assert_eq!(r.fract(), 0.0, "{x:e} reduces to the integer {r}");
        for (v, want) in [(sind(x), sind(r)), (cosd(x), cosd(r))] {
            assert!(v.is_finite() && v.abs() <= 1.0, "{x:e} gave {v}");
            assert_eq!(v.to_bits(), want.to_bits(), "{x:e} (residue {r})");
        }
    }
}

/// The exact reduction must not move any angle below 2^53. Expected bits
/// were printed from `sind` / `cosd` before the reduction was added; the
/// list covers negatives, non-integers past 360 (where `x + 90` in `cosd`
/// rounds), the remquo ties at 45 (mod 90) on both quotient parities, and
/// integers just under 2^53.
#[test]
fn test_sind_cosd_output_unchanged_below_2_pow_53() {
    let pins: [(f64, u64, u64); 16] = [
        (30.0, 0x3fdfffffffffffff, 0x3febb67ae8584cab),
        (45.0, 0x3fe6a09e667f3bcc, 0x3fe6a09e667f3bcc),
        (-45.0, 0xbfe6a09e667f3bcc, 0x3fe6a09e667f3bcc),
        (135.0, 0x3fe6a09e667f3bcc, 0xbfe6a09e667f3bcc),
        (225.0, 0xbfe6a09e667f3bcc, 0xbfe6a09e667f3bcc),
        (405.0, 0x3fe6a09e667f3bcc, 0x3fe6a09e667f3bcc),
        (1000.1, 0xbfef810cd0198aea, 0x3fc6726ab8af92d0),
        (-12345.678, 0xbfeecf38ac55ffcc, 0xbfd14b76097b9194),
        (123456789.123, 0xbfc44b82f0e2308b, 0xbfef985f87004dad),
        (1e10 + 0.5, 0xbfef76d2fef3cc4b, 0x3fc7537e63143e2f),
        (7.5e15, 0x3febb67ae8584cab, 0xbfdfffffffffffff),
        (7500000000000015.0, 0x3fe6a09e667f3bcc, 0xbfe6a09e667f3bcc),
        (-7500000000000045.0, 0xbfd0907dc1930690, 0xbfeee8dd4748bf15),
        (-7500000000000105.0, 0x3fe6a09e667f3bcc, 0xbfe6a09e667f3bcc),
        (4503599627370495.5, 0x3fd11a6efd5f8138, 0x3feec2a7e35e7b80),
        (33.333333333333336, 0x3fe19593da358511, 0x3feabc50ef4734a7),
    ];
    for (x, s, c) in pins {
        assert_eq!(sind(x).to_bits(), s, "sind({x})");
        assert_eq!(cosd(x).to_bits(), c, "cosd({x})");
    }
}

/// `Manifold::rotate` takes its matrix from `sind` / `cosd`, so a huge angle
/// must give the mesh of its residue mod 360, bit for bit.
#[test]
fn test_manifold_rotate_by_huge_angle_matches_its_residue() {
    use crate::manifold::Manifold;
    let cube = Manifold::cube(Vec3::new(1.0, 2.0, 3.0), true);
    let two_60 = 2f64.powi(60);
    // MeshGL64 keeps the f64 positions, so a 1-ULP difference would show.
    let huge = cube.rotate(1e21, -1e21, two_60).get_mesh_gl64(-1);
    let small = cube.rotate(280.0, -280.0, 136.0).get_mesh_gl64(-1);
    let bits = |v: &[f64]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&huge.vert_properties), bits(&small.vert_properties));
    assert_eq!(huge.tri_verts, small.tri_verts);
}
