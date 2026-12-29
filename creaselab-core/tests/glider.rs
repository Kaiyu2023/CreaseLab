use creaselab_core::{
    Error, Point, Polygon,
    glider::{Design, Fold, Part},
};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{actual} differs from {expected}"
    );
}

#[test]
fn flat_cut_folds_and_finished_seams_agree() {
    let g = Design::default().build().unwrap();
    let [Fold::Centre(c), Fold::LeftRoot(l), Fold::RightRoot(r)] = g.folds else {
        panic!("expected centre fold before opening the two wings");
    };
    for (line, x) in [(l, 136.5), (c, 148.5), (r, 160.5)] {
        assert_eq!(line, [Point::new(x, 25.), Point::new(x, 185.)]);
    }
    assert_eq!(g.retained[0], Point::new(14.5, 120.));
    assert_eq!(g.retained[4], Point::new(282.5, 172.));
    for (pair, crease) in g.panels.windows(2).zip([l, c, r]) {
        for (i, j, point) in [(1, 0, crease[0]), (2, 3, crease[1])] {
            assert_eq!(pair[0].flat[i], point);
            assert_eq!(pair[1].flat[j], point);
            assert_eq!(pair[0].finished[i], pair[1].finished[j]);
        }
    }
    assert_eq!(
        g.panels.each_ref().map(|p| p.part),
        [
            Part::LeftWing,
            Part::LeftKeel,
            Part::RightKeel,
            Part::RightWing
        ]
    );
    for (left, right) in [(0, 3), (1, 2)] {
        let (a, b) = (&g.panels[left], &g.panels[right]);
        close(a.mass.grams(), b.mass.grams());
        close(a.flat_centroid.x + b.flat_centroid.x, 297.);
        for (u, v) in a.finished.iter().zip([1, 0, 3, 2].map(|i| b.finished[i])) {
            close(u.horizontal.x, -v.horizontal.x);
            close(u.horizontal.y, v.horizontal.y);
            close(u.depth_mm, v.depth_mm);
        }
    }
    let keel = &g.panels[1];
    assert_eq!(keel.finished.map(|v| v.depth_mm), [0., 12., 12., 0.]);
    assert!(keel.finished.iter().all(|v| v.horizontal.x == 0.));
    assert_eq!(g.panels[3].finished[2].horizontal, Point::new(122., 147.));
}

#[test]
fn the_cutout_and_scraps_account_for_one_sheet() {
    let g = Design::default().build().unwrap();
    let cutout = Polygon::new(&g.retained).unwrap();
    let before = g.sheet.grammage.properties(&cutout).unwrap();
    close(g.material_mm2, cutout.area_mm2());
    close(g.mass.grams(), before.grams());
    close(g.mass.centre().y, before.centre().y - 25.);
    close(g.material_mm2, 25864. + 2. * 12. * 160.);
    close(g.mass.grams(), 2.37632);
    close(g.waste_mm2, 32666.);
    close(g.waste_grams, 2.61328);
    close(g.waste_grams + g.mass.grams(), 4.9896);
    close(g.utilisation, 29704. / 62370.);
}

#[test]
fn two_triangles_per_wing_predict_the_balance_at_any_sweep() {
    // Split from the trailing root to the leading tip. The two bases
    // are the chords and both perpendicular heights are the half span.
    let a = 160. * 122. / 2.;
    let b = 52. * 122. / 2.;
    let keel = 12. * 160.;
    for sweep_mm in [0., 95., 158.] {
        let g = Design {
            sweep_mm,
            ..Design::default()
        }
        .build()
        .unwrap();
        let ya = (160. + sweep_mm) / 3.;
        let yb = (160. + sweep_mm + (sweep_mm + 52.)) / 3.;
        let wing_y = (a * ya + b * yb) / (a + b);
        let wing_x = (a * 122. / 3. + b * 244. / 3.) / (a + b);
        for (wing, sign) in [(&g.panels[0], -1.), (&g.panels[3], 1.)] {
            close(wing.mass.grams(), 1.03456);
            close(wing.mass.centre().x, sign * wing_x);
            close(wing.mass.centre().y, wing_y);
            close(wing.finished_centroid.depth_mm, 0.);
        }
        for strip in &g.panels[1..3] {
            close(strip.mass.grams(), 0.1536);
            close(strip.mass.centre().x, 0.);
            close(strip.mass.centre().y, 80.);
            close(strip.finished_centroid.depth_mm, 6.);
        }
        close(g.projected_mm2, 2. * (a + b));
        close(g.mass.centre().x, 0.);
        close(
            g.mass.centre().y,
            (a * ya + b * yb + keel * 80.) / (a + b + keel),
        );
    }
}

#[test]
fn sweep_moves_mass_aft_without_adding_paper() {
    let straight = Design {
        sweep_mm: 0.,
        ..Design::default()
    }
    .build()
    .unwrap();
    let swept = Design::default().build().unwrap();
    close(swept.material_mm2, straight.material_mm2);
    close(swept.projected_mm2, straight.projected_mm2);
    close(swept.mass.grams(), straight.mass.grams());
    // Chapter 2, “Predict the effect of any change in sweep”.
    close(
        swept.mass.centre().y - straight.mass.centre().y,
        3_059_760.0 / 89_112.0,
    );
}

#[test]
fn fore_aft_symmetry_places_the_balance_halfway_along_the_root() {
    let g = Design {
        sweep_mm: 54.0,
        ..Design::default()
    }
    .build()
    .unwrap();
    // Both chords and the keel share the same midpoint in the aircraft frame.
    // 160 / 2 = 54 + 52 / 2 = 80 mm aft of the leading root.
    close(g.mass.centre().x, 0.0);
    close(g.mass.centre().y, 80.0);
}

#[test]
fn rectangular_wings_can_use_the_entire_sheet() {
    let g = Design {
        span_mm: 273.,
        root_chord_mm: 210.,
        tip_chord_mm: 210.,
        sweep_mm: 0.,
    }
    .build()
    .unwrap();
    close(g.projected_mm2, 273. * 210.);
    close(g.material_mm2, 62370.);
    close(g.mass.grams(), 4.9896);
    close(g.mass.centre().x, 0.);
    close(g.mass.centre().y, 105.);
    close(g.waste_mm2, 0.);
    close(g.utilisation, 1.);
}

#[test]
fn fractional_chords_can_end_exactly_on_the_sheet_edge() {
    let g = Design {
        span_mm: 201.5,
        root_chord_mm: 180.,
        tip_chord_mm: 170.3,
        sweep_mm: 39.7,
    }
    .build()
    .unwrap();
    close(g.projected_mm2, 201.5 * (180. + 170.3) / 2.);
    close(g.retained[4].y, 210.);
    close(g.panels[3].finished[2].horizontal.x, 100.75);
    close(g.mass.centre().x, 0.);
}

#[test]
fn unsupported_shapes_and_sheet_overruns_are_distinct() {
    let d = Design::default();
    for (design, error) in [
        (Design { sweep_mm: -1., ..d }, Error::ForwardSweep),
        (
            Design {
                tip_chord_mm: 161.,
                sweep_mm: 0.,
                ..d
            },
            Error::ReverseTaper,
        ),
        (
            Design {
                span_mm: 273.01,
                ..d
            },
            Error::PatternTooWide,
        ),
        (
            Design {
                root_chord_mm: 210.01,
                ..d
            },
            Error::PatternTooLong,
        ),
        (
            Design {
                sweep_mm: 158.01,
                ..d
            },
            Error::PatternTooLong,
        ),
        (
            Design {
                span_mm: f64::EPSILON,
                ..d
            },
            Error::DegeneratePolygon,
        ),
        (
            Design {
                tip_chord_mm: f64::EPSILON,
                ..d
            },
            Error::DegeneratePolygon,
        ),
    ] {
        assert_eq!(design.build().unwrap_err(), error);
    }
    let edge = Design {
        sweep_mm: 158.,
        ..d
    }
    .build()
    .unwrap();
    assert_eq!(edge.retained[4].y, 210.);
}

#[test]
fn reject_invalid_inputs_before_constructing_panels() {
    let d = Design::default();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0., -1.] {
        for (design, field) in [
            (Design { span_mm: bad, ..d }, "span"),
            (
                Design {
                    root_chord_mm: bad,
                    ..d
                },
                "root chord",
            ),
            (
                Design {
                    tip_chord_mm: bad,
                    ..d
                },
                "tip chord",
            ),
        ] {
            let expected = if bad.is_finite() {
                Error::InvalidGliderDimension(field)
            } else {
                Error::NonFinite
            };
            assert_eq!(design.build().unwrap_err(), expected);
        }
        if !bad.is_finite() {
            assert_eq!(
                Design { sweep_mm: bad, ..d }.build().unwrap_err(),
                Error::NonFinite
            );
        }
    }
}
