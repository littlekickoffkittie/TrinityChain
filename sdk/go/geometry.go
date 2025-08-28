package main

import "math"

// Point represents a point in 2D or 3D space.
type Point struct {
	X float64
	Y float64
	Z float64
}

// Triangle represents a triangle defined by three points.
type Triangle struct {
	Vertices [3]Point
}

// Area calculates the area of the triangle.
func (t *Triangle) Area() float64 {
	p1 := t.Vertices[0]
	p2 := t.Vertices[1]
	p3 := t.Vertices[2]
	return 0.5 * math.Abs(p1.X*(p2.Y-p3.Y)+p2.X*(p3.Y-p1.Y)+p3.X*(p1.Y-p2.Y))
}
