use crate::{Error, Point};

/// Mass and balance point in a common horizontal frame.
#[derive(Debug, Clone, Copy)]
pub struct MassProperties {
    grams: f64,
    centre: Point,
}

impl MassProperties {
    /// Describe a positive finite mass at a finite position.
    pub fn new(grams: f64, centre: Point) -> Result<Self, Error> {
        if !grams.is_finite() || grams <= 0.0 {
            return Err(Error::InvalidMass);
        }
        Ok(Self {
            grams,
            centre: centre.checked()?,
        })
    }

    /// Combine a non-empty collection, counting every layer once.
    pub fn combine(parts: &[Self]) -> Result<Self, Error> {
        let mut grams = 0.0;
        let mut x = 0.0;
        let mut y = 0.0;
        for part in parts {
            grams += part.grams;
            x += part.grams * part.centre.x;
            y += part.grams * part.centre.y;
        }
        Self::new(grams, Point::new(x / grams, y / grams))
    }

    /// Total mass in grams.
    pub fn grams(self) -> f64 {
        self.grams
    }

    /// Centre of mass in millimetres.
    pub fn centre(self) -> Point {
        self.centre
    }
}
