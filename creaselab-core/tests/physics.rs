use creaselab_core::{
    Error, Grammage, MassProperties, Point, Polygon, Sheet, Vector, a4_experiment,
};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn close(actual: f64, expected: f64) {
    let tolerance = 1e-12 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected}"
    );
}

fn same_point(actual: Point, expected: Point) {
    close(actual.x, expected.x);
    close(actual.y, expected.y);
}

#[test]
fn a4_matches_rectangle_minus_triangles() {
    let [original, cut, folded] = a4_experiment().unwrap();
    close(original.projected_mm2, 62370.0);
    close(original.material_mm2, 62370.0);
    close(original.mass.grams(), 4.9896);
    same_point(original.mass.centre(), p(148.5, 105.0));
    close(original.material_mm2 - cut.material_mm2, 4900.0);
    close(original.mass.grams() - cut.mass.grams(), 0.3920);
    close(cut.material_mm2, 57470.0);
    close(cut.mass.grams(), 4.5976);
    close(folded.mass.grams(), 4.9896);
    close(folded.mass.grams(), original.mass.grams());
    close(folded.material_mm2, original.material_mm2);
    for sheet in [&cut, &folded] {
        close(sheet.projected_mm2, 57470.0);
        close(sheet.mass.centre().x, 148.5);
    }

    // The two halves of each 70 mm square balance one and two thirds
    // of a leg from the rear edge. Subtract and restore their first moments.
    let cut_moment = 62370.0 * 105.0 - 4900.0 * (210.0 - 70.0 / 3.0);
    let folded_moment = cut_moment + 4900.0 * (210.0 - 140.0 / 3.0);
    close(cut.mass.centre().y, cut_moment / 57470.0);
    close(folded.mass.centre().y, folded_moment / 62370.0);
}

#[test]
fn concave_panel_survives_translation_and_reversed_winding() {
    let mut vertices = [
        p(0., 0.),
        p(3., 0.),
        p(3., 1.),
        p(1., 1.),
        p(1., 3.),
        p(0., 3.),
    ];
    let paper = Grammage::new(120.).unwrap();
    let panel = Polygon::new(&vertices).unwrap();
    let centre = p(1.1, 1.1);
    close(panel.area_mm2(), 5.);
    same_point(panel.centroid(), centre);
    let shift = Vector {
        x: -1000000.,
        y: 2000000.,
    };
    let translated = vertices.map(|p| p + shift);
    let moved = Polygon::new(&translated).unwrap();
    same_point(moved.centroid(), centre + shift);
    close(moved.area_mm2(), panel.area_mm2());
    close(
        paper.properties(&moved).unwrap().grams(),
        paper.properties(&panel).unwrap().grams(),
    );
    vertices.reverse();
    let reversed = Polygon::new(&vertices).unwrap();
    same_point(reversed.centroid(), centre);
    close(reversed.area_mm2(), 5.);
}

#[test]
fn oblique_reflection_preserves_area_and_is_its_own_inverse() {
    let (a, b) = (p(1., 2.), p(4., 6.));
    same_point(p(5., -1.).reflected(a, b).unwrap(), p(-3., 5.));
    let points = [p(2., 5.), p(3., -1.), p(7., 9.)];
    let mirrored = points.map(|p| {
        let q = p.reflected(a, b).unwrap();
        same_point(q.reflected(a, b).unwrap(), p);
        q
    });
    close(
        Polygon::new(&mirrored).unwrap().area_mm2(),
        Polygon::new(&points).unwrap().area_mm2(),
    );
}

#[test]
fn unequal_masses_weight_both_axes() {
    let parts = [
        MassProperties::new(1., p(-1., 4.)).unwrap(),
        MassProperties::new(3., p(3., 0.)).unwrap(),
    ];
    let total = MassProperties::combine(&parts).unwrap();
    close(total.grams(), 4.);
    same_point(total.centre(), p(2., 1.));
}

#[test]
fn invalid_physical_inputs_fail() {
    let paper = Grammage::new(80.).unwrap();
    for bad in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(Grammage::new(bad).unwrap_err(), Error::InvalidGrammage);
        assert_eq!(
            Sheet::new(bad, 1., paper).unwrap_err(),
            Error::InvalidDimensions
        );
        assert_eq!(
            Sheet::new(1., bad, paper).unwrap_err(),
            Error::InvalidDimensions
        );
        assert_eq!(
            MassProperties::new(bad, p(0., 0.)).unwrap_err(),
            Error::InvalidMass
        );
    }
    assert_eq!(
        MassProperties::combine(&[]).unwrap_err(),
        Error::InvalidMass
    );
    assert_eq!(
        MassProperties::new(1., p(0., f64::NAN)).unwrap_err(),
        Error::NonFinite
    );
}

#[test]
fn invalid_geometry_fails() {
    let (a, b, c) = (p(0., 0.), p(2., 0.), p(0., 2.));
    let bad = p(f64::INFINITY, 1.);
    assert_eq!(a.reflected(b, b), Err(Error::InvalidLine));
    assert_eq!(a.reflected(b, bad), Err(Error::NonFinite));
    assert_eq!(Polygon::new(&[a, b, bad]).unwrap_err(), Error::NonFinite);
    assert_eq!(Polygon::new(&[a, b]).unwrap_err(), Error::DegeneratePolygon);
    assert_eq!(
        Polygon::new(&[a, b, b, c]).unwrap_err(),
        Error::DegeneratePolygon
    );
    assert!(Polygon::new(&[a, b, p(4., 0.)]).is_err());
    for boundary in [
        &[a, p(2., 2.), b, c][..],        // crossing
        &[a, b, p(1., 0.), c],            // backtracking
        &[a, b, p(2., 2.), p(1., 0.), c], // non-adjacent touch
    ] {
        assert_eq!(Polygon::new(boundary).unwrap_err(), Error::SelfIntersection);
    }
}

#[test]
fn folding_only_the_left_rear_corner_shifts_both_coordinates() {
    let sheet = Sheet::new(297., 210., Grammage::new(80.).unwrap()).unwrap();
    let (a, b) = (p(0., 140.), p(70., 210.));
    let boundary = [p(0., 0.), p(297., 0.), p(297., 210.), b, a];
    let fixed = sheet
        .grammage
        .properties(&Polygon::new(&boundary).unwrap())
        .unwrap();
    let flap = [a, b, p(0., 210.).reflected(a, b).unwrap()];
    let moving = sheet
        .grammage
        .properties(&Polygon::new(&flap).unwrap())
        .unwrap();
    let folded = MassProperties::combine(&[fixed, moving]).unwrap();

    // The flap trades halves of a 70 mm square. In each axis the two
    // centroids are 1/3 and 2/3 of a leg from the outside corner.
    let q = p(70. / 3., 210. - 70. / 3.);
    let final_centre = p(140. / 3., 210. - 140. / 3.);
    let fraction = (70. * 70. / 2.) / (297. * 210.);
    close(folded.grams(), 4.9896);
    same_point(
        folded.centre(),
        p(148.5, 105.) + (final_centre - q) * fraction,
    );
}
