//! Paper geometry and mass properties for CreaseLab.
#![forbid(unsafe_code)]

mod geometry;
pub mod glider;
mod mass;
mod paper;

pub use geometry::{Point, Polygon, Vector};
pub use mass::MassProperties;
pub use paper::{Grammage, Sheet};

/// Invalid geometry, material or arithmetic in a paper calculation.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// A coordinate or intermediate result exceeded the finite range.
    NonFinite,
    /// Width and length must both be positive and finite.
    InvalidDimensions,
    /// Named span or chord is zero or negative.
    InvalidGliderDimension(&'static str),
    /// The template only sweeps rearwards or straight out.
    ForwardSweep,
    /// The template supports conventional taper and equal chords.
    ReverseTaper,
    /// The span and both keel strips exceed landscape A4 width.
    PatternTooWide,
    /// The root or the swept tip exceeds landscape A4 length.
    PatternTooLong,
    /// Grammage must be positive and finite.
    InvalidGrammage,
    /// A reflection axis needs two distinct points.
    InvalidLine,
    /// Too few vertices, a collapsed edge or zero area.
    DegeneratePolygon,
    /// Edges cross, touch outside a shared endpoint or double back.
    SelfIntersection,
    /// A component or collection needs positive finite mass.
    InvalidMass,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "non-finite coordinate or calculation",
            Self::InvalidDimensions => "expected positive finite sheet dimensions in mm",
            Self::InvalidGliderDimension(name) => {
                return write!(f, "{name} must be positive in mm");
            }
            Self::ForwardSweep => "sweep offset must be at least 0 mm",
            Self::ReverseTaper => "tip chord must not exceed root chord in this template",
            Self::PatternTooWide => "span plus 24 mm of keel must fit within 297 mm",
            Self::PatternTooLong => {
                "root chord and sweep plus tip chord must each fit within 210 mm"
            }
            Self::InvalidGrammage => "expected positive finite grammage in g/m²",
            Self::InvalidLine => "reflection requires distinct line endpoints",
            Self::DegeneratePolygon => {
                "expected at least three vertices, non-zero edges and non-zero area"
            }
            Self::SelfIntersection => "polygon edges intersect or overlap",
            Self::InvalidMass => "expected positive finite mass in grams",
        })
    }
}

impl std::error::Error for Error {}

fn finite(value: f64) -> Result<f64, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NonFinite)
    }
}

mod experiment;
pub use experiment::{Configuration, a4_experiment};
