use crate::{Error, finite};

/// Position in millimetres, x rightwards and y rearwards. The origin is
/// the front left on stock and the leading root on an assembled glider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Lateral coordinate.
    pub x: f64,
    /// Longitudinal coordinate.
    pub y: f64,
}

/// Displacement in millimetres in the same axes as a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector {
    /// Lateral displacement.
    pub x: f64,
    /// Longitudinal displacement.
    pub y: f64,
}

impl Point {
    /// Create a coordinate pair. Geometry operations validate the coordinates.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(crate) fn checked(self) -> Result<Self, Error> {
        finite(self.x)?;
        finite(self.y)?;
        Ok(self)
    }

    /// Mirror this point across the infinite line through a and b.
    pub fn reflected(self, a: Self, b: Self) -> Result<Self, Error> {
        let axis = b.checked()? - a.checked()?;
        let offset = self.checked()? - a;
        let length = finite(axis.x.hypot(axis.y))?;
        if length == 0.0 {
            return Err(Error::InvalidLine);
        }
        let unit = Vector {
            x: axis.x / length,
            y: axis.y / length,
        };
        let along = unit.dot(offset);
        let foot = a + unit * along;
        (foot + (foot - self)).checked()
    }
}

impl std::ops::Sub for Point {
    type Output = Vector;
    fn sub(self, rhs: Self) -> Vector {
        Vector {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Add<Vector> for Point {
    type Output = Point;
    fn add(self, rhs: Vector) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Mul<f64> for Vector {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Vector {
    /// Scalar product in square millimetres.
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y
    }

    /// Signed parallelogram area in square millimetres.
    pub fn cross(self, rhs: Self) -> f64 {
        self.x * rhs.y - self.y * rhs.x
    }
}

/// A simple polygon with one boundary and no holes.
#[derive(Debug)]
pub struct Polygon<'a> {
    vertices: &'a [Point],
    area: f64,
    centroid: Point,
}

impl<'a> Polygon<'a> {
    /// Borrow vertices in either winding, omitting the repeated closing point.
    /// Checks all edge pairs in O(n²) time with constant auxiliary storage.
    pub fn new(vertices: &'a [Point]) -> Result<Self, Error> {
        let n = vertices.len();
        if n < 3 {
            return Err(Error::DegeneratePolygon);
        }
        for &v in vertices {
            v.checked()?;
        }
        let at = |i: usize| vertices[i % n];
        let origin = at(0);
        let mut twice_area = 0.0;
        let mut moment = Vector { x: 0.0, y: 0.0 };
        for i in 0..n {
            let (a, b) = (at(i), at(i + 1));
            if a == b {
                return Err(Error::DegeneratePolygon);
            }
            let u = a - origin;
            let v = b - origin;
            let weight = finite(u.cross(v))?;
            twice_area += weight;
            moment.x += (u.x + v.x) * weight;
            moment.y += (u.y + v.y) * weight;
        }
        for i in 0..n {
            let (a, b, c) = (at(i), at(i + 1), at(i + 2));
            // Adjacent edges may continue straight but must never retrace.
            if finite((a - b).cross(c - b))? == 0.0 && finite((a - b).dot(c - b))? > 0.0 {
                return Err(Error::SelfIntersection);
            }
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                if intersects(a, b, at(j), at(j + 1))? {
                    return Err(Error::SelfIntersection);
                }
            }
        }
        let area = finite(twice_area.abs() / 2.0)?;
        if area == 0.0 {
            return Err(Error::DegeneratePolygon);
        }
        let centroid = (origin + moment * (1.0 / twice_area / 3.0)).checked()?;
        Ok(Self {
            vertices,
            area,
            centroid,
        })
    }

    /// Vertices in the supplied order.
    pub fn vertices(&self) -> &'a [Point] {
        self.vertices
    }

    /// Unsigned area in square millimetres.
    pub fn area_mm2(&self) -> f64 {
        self.area
    }

    /// Geometric centre of the filled region in millimetres.
    pub fn centroid(&self) -> Point {
        self.centroid
    }
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> Result<bool, Error> {
    // Overlapping bounding boxes also handle the collinear case.
    if a.x.max(b.x) < c.x.min(d.x)
        || c.x.max(d.x) < a.x.min(b.x)
        || a.y.max(b.y) < c.y.min(d.y)
        || c.y.max(d.y) < a.y.min(b.y)
    {
        return Ok(false);
    }
    let straddles = |p: Point, q: Point, r: Point, s: Point| -> Result<bool, Error> {
        let u = finite((q - p).cross(r - p))?;
        let v = finite((q - p).cross(s - p))?;
        Ok(u == 0.0 || v == 0.0 || u.is_sign_positive() != v.is_sign_positive())
    };
    Ok(straddles(a, b, c, d)? && straddles(c, d, a, b)?)
}
