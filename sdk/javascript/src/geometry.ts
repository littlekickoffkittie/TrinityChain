// Represents a point in 2D or 3D space.
export class Point {
    constructor(public x: number, public y: number, public z?: number) {}
}

// Represents a triangle defined by three points.
export class Triangle {
    constructor(public vertices: [Point, Point, Point]) {}

    // Calculate the area of the triangle.
    public getArea(): number {
        const [a, b, c] = this.vertices;
        return 0.5 * Math.abs(a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    }
}
