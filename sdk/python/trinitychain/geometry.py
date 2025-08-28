from typing import List, Tuple

# Represents a point in 2D or 3D space.
class Point:
    def __init__(self, x: float, y: float, z: float = None):
        self.x = x
        self.y = y
        self.z = z

    def __repr__(self):
        return f"Point(x={self.x}, y={self.y}, z={self.z})"

# Represents a triangle defined by three points.
class Triangle:
    def __init__(self, vertices: List[Point]):
        if len(vertices) != 3:
            raise ValueError("A triangle must have exactly three vertices.")
        self.vertices = vertices

    def __repr__(self):
        return f"Triangle(vertices={self.vertices})"

    def area(self) -> float:
        """Calculates the area of the triangle using the shoelace formula."""
        (p1, p2, p3) = self.vertices
        return 0.5 * abs(p1.x * (p2.y - p3.y) + p2.x * (p3.y - p1.y) + p3.x * (p1.y - p2.y))
