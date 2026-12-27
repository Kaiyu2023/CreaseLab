use crate::{Error, Grammage, MassProperties, Point, Polygon, Sheet};

/// Measurements for one finished sheet.
#[derive(Debug)]
pub struct Configuration {
    /// Area seen from above, counting each location once.
    pub projected_mm2: f64,
    /// Paper area summed across layers.
    pub material_mm2: f64,
    /// Combined mass and centre of mass of all retained paper.
    pub mass: MassProperties,
}

/// Compare the original, cut and folded landscape A4 sheets, in that order.
/// Each rear corner has two 70 mm legs. The flat folds lie entirely inside
/// the cut outline, so no general polygon union is needed.
pub fn a4_experiment() -> Result<[Configuration; 3], Error> {
    let (w, l, leg) = (297.0, 210.0, 70.0);
    let sheet = Sheet::new(w, l, Grammage::new(80.0)?)?;
    let single_layer = |panel: &Polygon<'_>| -> Result<Configuration, Error> {
        Ok(Configuration {
            projected_mm2: panel.area_mm2(),
            material_mm2: panel.area_mm2(),
            mass: sheet.grammage.properties(panel)?,
        })
    };
    let original = single_layer(&sheet.outline()?)?;
    let left_side = Point::new(0.0, l - leg);
    let left_rear = Point::new(leg, l);
    let right_rear = Point::new(w - leg, l);
    let right_side = Point::new(w, l - leg);
    let cut = single_layer(&Polygon::new(&[
        Point::new(0.0, 0.0),
        Point::new(w, 0.0),
        right_side,
        right_rear,
        left_rear,
        left_side,
    ])?)?;

    // Both crease endpoints stay fixed. Only the right-angle vertex moves.
    let flap = |a, b, corner: Point| single_layer(&Polygon::new(&[a, b, corner.reflected(a, b)?])?);
    let left = flap(left_side, left_rear, Point::new(0.0, l))?;
    let right = flap(right_side, right_rear, Point::new(w, l))?;
    let folded = Configuration {
        projected_mm2: cut.projected_mm2,
        material_mm2: cut.material_mm2 + left.material_mm2 + right.material_mm2,
        mass: MassProperties::combine(&[cut.mass, left.mass, right.mass])?,
    };
    Ok([original, cut, folded])
}
