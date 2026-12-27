use crate::{Error, MassProperties, Point, Polygon};

/// Uniform mass per unit area in grams per square metre.
#[derive(Debug, Clone, Copy)]
pub struct Grammage(f64);

impl Grammage {
    /// Validate a positive finite density in g/m².
    pub fn new(gsm: f64) -> Result<Self, Error> {
        if !gsm.is_finite() || gsm <= 0.0 {
            return Err(Error::InvalidGrammage);
        }
        Ok(Self(gsm))
    }

    /// One uniform layer balances at its geometric centroid.
    pub fn properties(self, panel: &Polygon<'_>) -> Result<MassProperties, Error> {
        MassProperties::new(panel.area_mm2() / 1_000_000.0 * self.0, panel.centroid())
    }
}

/// Rectangular stock with its front left corner at the origin.
#[derive(Debug)]
pub struct Sheet {
    corners: [Point; 4],
    /// Uniform paper density.
    pub grammage: Grammage,
}

impl Sheet {
    /// Construct stock from positive finite dimensions in millimetres.
    pub fn new(width_mm: f64, length_mm: f64, grammage: Grammage) -> Result<Self, Error> {
        if !width_mm.is_finite() || !length_mm.is_finite() || width_mm <= 0.0 || length_mm <= 0.0 {
            return Err(Error::InvalidDimensions);
        }
        Ok(Self {
            corners: [
                Point::new(0.0, 0.0),
                Point::new(width_mm, 0.0),
                Point::new(width_mm, length_mm),
                Point::new(0.0, length_mm),
            ],
            grammage,
        })
    }

    /// Full sheet outline in order from front left to front right and around.
    pub fn outline(&self) -> Result<Polygon<'_>, Error> {
        Polygon::new(&self.corners)
    }
}
