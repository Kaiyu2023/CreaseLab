//! Symmetric landscape A4 glider. Cut one outline, then fold three creases.
//! Sheet coordinates start at the front left. Assembled coordinates start
//! where the two root leading edges meet. All lengths are in millimetres,
//! x points right, y aft and depth down from the wing plane.

use crate::{Error, Grammage, MassProperties, Point, Polygon, Sheet, finite};

const WIDTH: f64 = 297.0;
const LENGTH: f64 = 210.0;
const KEEL: f64 = 12.0;

/// Editable dimensions of the finished aircraft.
#[derive(Debug, Clone, Copy)]
pub struct Design {
    /// Tip to tip, excluding both vertical strips.
    pub span_mm: f64,
    /// Front to back at the centre, also the keel length.
    pub root_chord_mm: f64,
    /// Front to back at each tip.
    pub tip_chord_mm: f64,
    /// Rearward displacement of each tip leading edge from the root.
    pub sweep_mm: f64,
}

impl Default for Design {
    fn default() -> Self {
        Self {
            span_mm: 244.0,
            root_chord_mm: 160.0,
            tip_chord_mm: 52.0,
            sweep_mm: 95.0,
        }
    }
}

/// Ordered operations with crease endpoints in the original sheet frame,
/// front first. Hold the left keel fixed until orienting the finished model.
#[derive(Debug, Clone, Copy)]
pub enum Fold {
    /// Bring the right strip and wing up and over the left half (180°).
    Centre([Point; 2]),
    /// Turn just the lower wing away from the stack, down 90°.
    LeftRoot([Point; 2]),
    /// Turn just the upper wing away from the stack, up 90°.
    RightRoot([Point; 2]),
}

/// Identity survives cutting, folding and projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    LeftWing,
    LeftKeel,
    RightKeel,
    RightWing,
}

/// A finished position and its orthogonal projection onto the wing plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    /// Horizontal coordinates from the leading root, in mm.
    pub horizontal: Point,
    /// Distance below the wings in mm.
    pub depth_mm: f64,
}

/// One layer. Vertex i in each array describes the same material point.
#[derive(Debug)]
pub struct Panel {
    pub part: Part,
    /// Sheet coordinates, walking from front left towards front right.
    pub flat: [Point; 4],
    /// Assembled coordinates in the same vertex order as the flat panel.
    pub finished: [Position; 4],
    pub material_mm2: f64,
    pub flat_centroid: Point,
    pub finished_centroid: Position,
    /// Paper mass at the horizontal projection of the finished centroid.
    pub mass: MassProperties,
}

/// One evaluated recipe. Edit a Design and rebuild to obtain a new result.
#[derive(Debug)]
pub struct Glider {
    pub sheet: Sheet,
    /// Cut around this boundary in sheet coordinates and keep its interior.
    pub retained: [Point; 8],
    /// Execute in order after cutting the retained outline.
    pub folds: [Fold; 3],
    /// Left to right on the flat pattern.
    pub panels: [Panel; 4],
    /// All four panels, including both layers of the keel.
    pub material_mm2: f64,
    /// Horizontal area covered by the two wings.
    pub projected_mm2: f64,
    /// Combined mass and horizontal centre in the assembled frame.
    pub mass: MassProperties,
    /// Fraction of the original sheet retained, between zero and one.
    pub utilisation: f64,
    pub waste_mm2: f64,
    pub waste_grams: f64,
}

impl Design {
    /// Check geometric fit and build on 80 g/m² stock. Does not check
    /// printer margins, physical construction or flight characteristics.
    pub fn build(self) -> Result<Glider, Error> {
        let Self {
            span_mm: span,
            root_chord_mm: root,
            tip_chord_mm: tip,
            sweep_mm: sweep,
        } = self;
        for (name, value) in [("span", span), ("root chord", root), ("tip chord", tip)] {
            if finite(value)? <= 0.0 {
                return Err(Error::InvalidGliderDimension(name));
            }
        }
        if finite(sweep)? < 0.0 {
            return Err(Error::ForwardSweep);
        }
        if tip > root {
            return Err(Error::ReverseTaper);
        }
        if span > WIDTH - 2.0 * KEEL {
            return Err(Error::PatternTooWide);
        }
        let extent = root.max(sweep + tip);
        if extent > LENGTH {
            return Err(Error::PatternTooLong);
        }

        // Five longitudinal segments partition one centred cutout.
        let sheet = Sheet::new(WIDTH, LENGTH, Grammage::new(80.0)?)?;
        let mid = WIDTH / 2.0;
        let front = (LENGTH - extent) / 2.0;
        let chord = |x, y, length| [Point::new(x, y), Point::new(x, y + length)];
        let left = chord(mid - KEEL, front, root);
        let centre = chord(mid, front, root);
        let right = chord(mid + KEEL, front, root);
        let left_tip = chord(left[0].x - span / 2.0, front + sweep, tip);
        let right_tip = chord(right[0].x + span / 2.0, front + sweep, tip);
        let retained = [
            left_tip[0],
            left[0],
            right[0],
            right_tip[0],
            right_tip[1],
            right[1],
            left[1],
            left_tip[1],
        ];
        let folds = [
            Fold::Centre(centre),
            Fold::LeftRoot(left),
            Fold::RightRoot(right),
        ];

        let panels = [
            Panel::new(Part::LeftWing, left_tip, left, sheet.grammage)?,
            Panel::new(Part::LeftKeel, left, centre, sheet.grammage)?,
            Panel::new(Part::RightKeel, centre, right, sheet.grammage)?,
            Panel::new(Part::RightWing, right, right_tip, sheet.grammage)?,
        ];
        // Horizontal wings meet only along an edge. The vertical layers
        // project to a line, so never pass their shadows to Polygon::new.
        let projected_mm2 = panels[0].material_mm2 + panels[3].material_mm2;
        let material_mm2 = panels.iter().map(|p| p.material_mm2).sum::<f64>();
        let mass = MassProperties::combine(&panels.each_ref().map(|p| p.mass))?;
        let stock = sheet.outline()?;
        Ok(Glider {
            retained,
            folds,
            panels,
            material_mm2,
            projected_mm2,
            mass,
            utilisation: material_mm2 / stock.area_mm2(),
            waste_mm2: stock.area_mm2() - material_mm2,
            waste_grams: sheet.grammage.properties(&stock)?.grams() - mass.grams(),
            sheet,
        })
    }
}

impl Panel {
    // Each final pose is relative to its own root crease. The two
    // outer creases coincide at depth zero after the centre fold.
    fn new(part: Part, a: [Point; 2], b: [Point; 2], paper_stock: Grammage) -> Result<Self, Error> {
        // A tiny positive width or chord can vanish when added to its
        // sheet coordinate. Diagnose the collapse before edge testing.
        if a[0].x == b[0].x || a[0] == a[1] || b[0] == b[1] {
            return Err(Error::DegeneratePolygon);
        }
        let crease = match part {
            Part::LeftWing | Part::RightKeel => b[0],
            Part::LeftKeel | Part::RightWing => a[0],
        };
        let flat = [a[0], b[0], b[1], a[1]];
        let polygon = Polygon::new(&flat)?;
        let paper = paper_stock.properties(&polygon)?;
        let place = |p: Point| {
            let offset = p - crease;
            let (x, depth_mm) = match part {
                Part::LeftWing | Part::RightWing => (offset.x, 0.0),
                Part::LeftKeel | Part::RightKeel => (0.0, offset.x.abs()),
            };
            Position {
                horizontal: Point::new(x, offset.y),
                depth_mm,
            }
        };
        let finished_centroid = place(paper.centre());
        Ok(Panel {
            part,
            flat,
            finished: flat.map(place),
            material_mm2: polygon.area_mm2(),
            flat_centroid: paper.centre(),
            finished_centroid,
            mass: MassProperties::new(paper.grams(), finished_centroid.horizontal)?,
        })
    }
}
