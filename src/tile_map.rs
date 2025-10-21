pub struct Map();
impl Default for Map {
    fn default() -> Self {
        Map()
    }
}
#[derive(Debug)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

trait IsMatrix {
    fn size(&self) -> Point;
}

impl IsMatrix for Map {
    fn size(&self) -> Point {
        Point::new(12, 12)
    }
}
#[derive(Debug)]
pub struct LocationManager(Point);
impl Default for LocationManager {
    fn default() -> Self {
        LocationManager(Point::new(0, 0))
    }
}
