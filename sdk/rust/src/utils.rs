use crate::core::triangle::Point;

// A utility function to create an equilateral triangle.
pub fn create_equilateral_triangle(p1: [f64; 2], side_length: f64) -> [Point; 3] {
    let p2 = [p1[0] + side_length, p1[1]];
    let height = (side_length.powi(2) - (side_length / 2.0).powi(2)).sqrt();
    let p3 = [p1[0] + side_length / 2.0, p1[1] + height];

    [
        Point { x: p1[0], y: p1[1], z: None },
        Point { x: p2[0], y: p2[1], z: None },
        Point { x: p3[0], y: p3[1], z: None },
    ]
}

// A placeholder for a function to serialize a transaction for signing.
pub fn serialize_for_signing<T>(transaction: &T) -> Vec<u8> where T: serde::Serialize {
    bincode::serialize(transaction).unwrap_or_else(|_| vec![])
}
