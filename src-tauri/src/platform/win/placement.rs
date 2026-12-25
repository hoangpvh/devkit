use crate::platform::{Point, Size};

const SCREEN_MARGIN: f64 = 8.0;
const POPOVER_MARGIN: f64 = 12.0;

#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub origin: Point,
    pub size: Size,
}

/// Top-left corner for a panel opening just below `point`, or above it when there is no room below.
pub fn origin_near(point: Point, panel: Size, area: Area, gap: Size, scale: f64) -> Point {
    let margin = SCREEN_MARGIN * scale;
    let below = point.y + gap.height * scale;
    let above = point.y - gap.height * scale - panel.height;
    let fits_below = below + panel.height + margin <= area.origin.y + area.size.height;
    let y = if fits_below { below } else { above };
    Point {
        x: clamp(point.x + gap.width * scale, area.origin.x, area.size.width, panel.width, margin),
        y: clamp(y, area.origin.y, area.size.height, panel.height, margin),
    }
}

/// Top-left corner for a panel in the corner of the work area closest to the tray icon.
pub fn corner_nearest(icon: Point, panel: Size, area: Area, scale: f64) -> Point {
    let margin = POPOVER_MARGIN * scale;
    let nearest = |value: f64, start: f64, length: f64, extent: f64| {
        let in_first_half = value < start + length / 2.0;
        clamp(if in_first_half { start } else { start + length }, start, length, extent, margin)
    };
    Point {
        x: nearest(icon.x, area.origin.x, area.size.width, panel.width),
        y: nearest(icon.y, area.origin.y, area.size.height, panel.height),
    }
}

fn clamp(value: f64, start: f64, length: f64, extent: f64, margin: f64) -> f64 {
    let min = start + margin;
    let max = start + length - extent - margin;
    if max < min { min } else { value.clamp(min, max) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Area = Area { origin: Point { x: 0.0, y: 0.0 }, size: Size { width: 1920.0, height: 1032.0 } };
    const PANEL: Size = Size { width: 360.0, height: 180.0 };
    const GAP: Size = Size { width: 0.0, height: 6.0 };

    fn place(x: f64, y: f64) -> (f64, f64) {
        let origin = origin_near(Point { x, y }, PANEL, AREA, GAP, 1.0);
        (origin.x, origin.y)
    }

    #[test]
    fn opens_below_the_point_when_there_is_room() {
        assert_eq!(place(300.0, 400.0), (300.0, 406.0));
    }

    #[test]
    fn flips_above_near_the_bottom_edge() {
        assert_eq!(place(300.0, 1000.0), (300.0, 1000.0 - 6.0 - 180.0));
    }

    #[test]
    fn stays_inside_the_right_edge() {
        assert_eq!(place(1915.0, 400.0).0, 1920.0 - 360.0 - 8.0);
    }

    #[test]
    fn points_past_the_screen_still_land_inside_it() {
        assert_eq!(place(300.0, 9000.0).1, 1032.0 - 180.0 - 8.0);
        assert_eq!(place(300.0, -9000.0).1, 8.0);
    }

    #[test]
    fn works_on_a_monitor_left_of_the_primary_one() {
        let left = Area { origin: Point { x: -1920.0, y: 0.0 }, ..AREA };
        let origin = origin_near(Point { x: -1919.0, y: 100.0 }, PANEL, left, GAP, 1.0);
        assert_eq!(origin, Point { x: -1912.0, y: 106.0 });
    }

    #[test]
    fn gap_and_margin_follow_the_display_scale() {
        let origin = origin_near(Point { x: 0.0, y: 100.0 }, PANEL, AREA, GAP, 2.0);
        assert_eq!(origin, Point { x: 16.0, y: 112.0 });
    }

    #[test]
    fn the_popover_opens_in_the_corner_next_to_the_tray() {
        let popover = Size { width: 440.0, height: 580.0 };
        let corner = |x, y| {
            let origin = corner_nearest(Point { x, y }, popover, AREA, 1.0);
            (origin.x, origin.y)
        };
        assert_eq!(corner(1700.0, 1060.0), (1920.0 - 440.0 - 12.0, 1032.0 - 580.0 - 12.0));
        assert_eq!(corner(1700.0, 10.0), (1468.0, 12.0));
        assert_eq!(corner(20.0, 1000.0), (12.0, 440.0));
    }

    #[test]
    fn a_popover_taller_than_the_screen_keeps_its_top_visible() {
        let origin = corner_nearest(Point { x: 1900.0, y: 1060.0 }, Size { width: 440.0, height: 1200.0 }, AREA, 1.0);
        assert_eq!(origin.y, 12.0);
    }
}
