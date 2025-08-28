use std::collections::HashMap;
use crate::triangle::{Triangle, TriangleId, Point, PublicKey};

// Define a custom error for geometry-related issues.
#[derive(Debug)]
pub enum GeometryError {
    TriangleNotFound,
    MaxSubdivisionReached,
}

pub struct SierpinskiSpace {
    pub root_triangle: Triangle,
    pub max_subdivision_level: u8,
    pub triangle_registry: HashMap<TriangleId, Triangle>,
}

impl SierpinskiSpace {
    /// Create new fractal space with initial triangle
    pub fn new(vertices: [Point; 3], max_level: u8) -> Self {
        let root = Triangle::new(vertices, 0, None);
        let mut registry = HashMap::new();
        registry.insert(root.id, root.clone());

        Self {
            root_triangle: root,
            max_subdivision_level: max_level,
            triangle_registry: registry,
        }
    }

    /// Subdivide triangle and register new triangles
    pub fn subdivide_triangle(&mut self, triangle_id: &TriangleId) -> Result<Vec<TriangleId>, GeometryError> {
        let triangle = self.triangle_registry.get(triangle_id)
            .ok_or(GeometryError::TriangleNotFound)?;

        if triangle.subdivision_level >= self.max_subdivision_level {
            return Err(GeometryError::MaxSubdivisionReached);
        }

        let subdivisions = triangle.sierpinski_subdivide();
        let mut new_ids = Vec::new();

        for sub_triangle in subdivisions {
            let mut sub_triangle_mut = sub_triangle.clone();
            sub_triangle_mut.id = TriangleId::generate();
            new_ids.push(sub_triangle_mut.id);
            self.triangle_registry.insert(sub_triangle_mut.id, sub_triangle_mut);
        }

        // Update parent triangle
        let mut parent = self.triangle_registry.get_mut(triangle_id).unwrap();
        parent.children = new_ids.clone();

        Ok(new_ids)
    }

    /// Calculate total triangles at given subdivision level
    pub fn triangles_at_level(&self, level: u8) -> u64 {
        3_u64.pow(level as u32)
    }

    /// Get all triangles owned by a specific public key
    pub fn get_owned_triangles(&self, owner: &PublicKey) -> Vec<&Triangle> {
        self.triangle_registry.values()
            .filter(|triangle| triangle.owner.as_ref() == Some(owner))
            .collect()
    }
}

// A simple trait for generating triangle IDs. In a real implementation, this would be more robust.
pub trait GenerateId {
    fn generate() -> Self;
}

impl GenerateId for TriangleId {
    fn generate() -> Self {
        // For simplicity, using a timestamp. In a real system, this would be a more complex, unique ID generation scheme.
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64
    }
}
