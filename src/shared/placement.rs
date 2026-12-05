use super::Point;

/// A virtual icon exposed by a game that opts into placement.
#[derive(Clone, Copy)]
pub struct MovableIcon {
    pub id: usize,
    pub center: Point,
    pub radius: f32,
}
/// Shared drag state; games retain ownership of positions and placement constraints.
pub struct Placement {
    pub id: usize,
    pub original: Point,
    offset: Point,
}
impl Placement {
    pub fn begin(icons: &[MovableIcon], pointer: Point) -> Option<Self> {
        let icon = icons
            .iter()
            .rev()
            .find(|icon| pointer.distance(icon.center) <= icon.radius)?;
        Some(Self {
            id: icon.id,
            original: icon.center,
            offset: Point::new(pointer.x - icon.center.x, pointer.y - icon.center.y),
        })
    }
    pub fn position(&self, pointer: Point) -> Point {
        Point::new(pointer.x - self.offset.x, pointer.y - self.offset.y)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_preserves_grab_offset_and_original() {
        let icons = [MovableIcon {
            id: 4,
            center: Point::new(100.0, 100.0),
            radius: 20.0,
        }];
        let drag = Placement::begin(&icons, Point::new(108.0, 95.0)).unwrap();
        assert_eq!(
            drag.position(Point::new(208.0, 195.0)),
            Point::new(200.0, 200.0)
        );
        assert_eq!(drag.original, Point::new(100.0, 100.0));
        assert_eq!(drag.id, 4);
        assert!(Placement::begin(&icons, Point::default()).is_none());
    }
}
