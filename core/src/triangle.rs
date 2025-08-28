use std::time::{SystemTime, UNIX_EPOCH};
// This file will contain the geometric primitives like Point and Triangle.

// Placeholder types to make the code compile.
// These will be replaced with actual implementations later.
pub type TriangleId = u64;
pub type PublicKey = Vec<u8>;
#[derive(Debug, Clone)]
pub struct TriangleMetadata {}

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: Option<f64>, // 3D support for AR/VR applications
}

impl Point {
    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn midpoint(&self, other: &Point) -> Point {
        Point {
            x: (self.x + other.x) / 2.0,
            y: (self.y + other.y) / 2.0,
            z: match (&self.z, &other.z) {
                (Some(z1), Some(z2)) => Some((z1 + z2) / 2.0),
                _ => None,
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Triangle {
    pub vertices: [Point; 3],
    pub id: TriangleId,
    pub owner: Option<PublicKey>,
    pub subdivision_level: u8,
    pub parent: Option<TriangleId>,
    pub children: Vec<TriangleId>,
    pub metadata: TriangleMetadata,
}

impl Triangle {
    // NOTE: A basic `new` function is added to make the code from the README compile.
    pub fn new(vertices: [Point; 3], subdivision_level: u8, parent: Option<TriangleId>) -> Self {
        Self {
            vertices,
            id: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(), // Placeholder ID
            owner: None,
            subdivision_level,
            parent,
            children: vec![],
            metadata: TriangleMetadata {},
        }
    }

    /// Calculate area using the shoelace formula
    pub fn area(&self) -> f64 {
        let [a, b, c] = &self.vertices;
        0.5 * ((a.x * (b.y - c.y)) + (b.x * (c.y - a.y)) + (c.x * (a.y - b.y))).abs()
    }

    /// Calculate perimeter as sum of edge lengths
    pub fn perimeter(&self) -> f64 {
        let [a, b, c] = &self.vertices;
        a.distance_to(b) + b.distance_to(c) + c.distance_to(a)
    }

    /// Calculate centroid (geometric center)
    pub fn centroid(&self) -> Point {
        let [a, b, c] = &self.vertices;
        Point {
            x: (a.x + b.x + c.x) / 3.0,
            y: (a.y + b.y + c.y) / 3.0,
            z: match (&a.z, &b.z, &c.z) {
                (Some(z1), Some(z2), Some(z3)) => Some((z1 + z2 + z3) / 3.0),
                _ => None,
            },
        }
    }

    /// Check if a point lies within the triangle using barycentric coordinates
    pub fn contains_point(&self, point: &Point) -> bool {
        let [a, b, c] = &self.vertices;
        let denom = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);

        if denom.abs() < f64::EPSILON {
            return false; // Degenerate triangle
        }

        let alpha = ((b.y - c.y) * (point.x - c.x) + (c.x - b.x) * (point.y - c.y)) / denom;
        let beta = ((c.y - a.y) * (point.x - c.x) + (a.x - c.x) * (point.y - c.y)) / denom;
        let gamma = 1.0 - alpha - beta;

        alpha >= 0.0 && beta >= 0.0 && gamma >= 0.0
    }

    /// Generate Sierpinski triangle subdivision
    pub fn sierpinski_subdivide(&self) -> [Triangle; 3] {
        let [a, b, c] = &self.vertices;
        let ab_mid = a.midpoint(b);
        let bc_mid = b.midpoint(c);
        let ca_mid = c.midpoint(a);

        [
            Triangle::new([a.clone(), ab_mid.clone(), ca_mid.clone()], self.subdivision_level + 1, Some(self.id)),
            Triangle::new([ab_mid, b.clone(), bc_mid.clone()], self.subdivision_level + 1, Some(self.id)),
            Triangle::new([ca_mid, bc_mid, c.clone()], self.subdivision_level + 1, Some(self.id)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests for Point struct
    #[test]
    fn test_point_distance() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 3.0, y: 4.0, z: None };
        assert_eq!(p1.distance_to(&p2), 5.0);
    }

    #[test]
    fn test_point_midpoint() {
        let p1 = Point { x: 0.0, y: 0.0, z: Some(0.0) };
        let p2 = Point { x: 10.0, y: 20.0, z: Some(30.0) };
        let midpoint = p1.midpoint(&p2);
        assert_eq!(midpoint.x, 5.0);
        assert_eq!(midpoint.y, 10.0);
        assert_eq!(midpoint.z, Some(15.0));
    }

    // Tests for Triangle struct
    #[test]
    fn test_triangle_area() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 5.0, y: 0.0, z: None };
        let p3 = Point { x: 2.5, y: 5.0, z: None };
        let triangle = Triangle::new([p1, p2, p3], 0, None);
        assert_eq!(triangle.area(), 12.5);
    }

    #[test]
    fn test_triangle_perimeter() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 3.0, y: 0.0, z: None };
        let p3 = Point { x: 0.0, y: 4.0, z: None };
        let triangle = Triangle::new([p1, p2, p3], 0, None);
        assert_eq!(triangle.perimeter(), 12.0); // 3 + 4 + 5
    }

    #[test]
    fn test_triangle_centroid() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 3.0, y: 0.0, z: None };
        let p3 = Point { x: 0.0, y: 3.0, z: None };
        let triangle = Triangle::new([p1, p2, p3], 0, None);
        let centroid = triangle.centroid();
        assert_eq!(centroid.x, 1.0);
        assert_eq!(centroid.y, 1.0);
        assert_eq!(centroid.z, None);
    }

    #[test]
    fn test_triangle_contains_point() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 5.0, y: 0.0, z: None };
        let p3 = Point { x: 2.5, y: 5.0, z: None };
        let triangle = Triangle::new([p1, p2, p3], 0, None);

        let inside_point = Point { x: 2.5, y: 2.5, z: None };
        let outside_point = Point { x: 6.0, y: 1.0, z: None };

        assert!(triangle.contains_point(&inside_point));
        assert!(!triangle.contains_point(&outside_point));
    }

    #[test]
    fn test_sierpinski_subdivide() {
        let p1 = Point { x: 0.0, y: 0.0, z: None };
        let p2 = Point { x: 8.0, y: 0.0, z: None };
        let p3 = Point { x: 4.0, y: 8.0, z: None };
        let triangle = Triangle::new([p1, p2, p3], 0, None);

        let subdivisions = triangle.sierpinski_subdivide();
        assert_eq!(subdivisions.len(), 3);

        // Check subdivision level
        for sub_triangle in &subdivisions {
            assert_eq!(sub_triangle.subdivision_level, 1);
        }

        // Check area (each sub-triangle should have 1/4 of the original area)
        let original_area = triangle.area();
        for sub_triangle in &subdivisions {
            assert!((sub_triangle.area() - original_area / 4.0).abs() < 1e-9);
        }
    }
}
