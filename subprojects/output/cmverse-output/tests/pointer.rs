//! OUT-03: the pointer does not stay on an output. Moving it is the system's; where it goes is decided here.

use cmverse_output::display::pointer_home;
use cmverse_output::gpu::Area;

const DESK: Area = Area {
    x: 0.0,
    y: 0.0,
    w: 1470.0,
    h: 956.0,
};
const HALL: Area = Area {
    x: 1470.0,
    y: -100.0,
    w: 1920.0,
    h: 1080.0,
};

#[test]
fn out_03_a_pointer_on_the_output_goes_back_to_the_nearest_place_beside_it() {
    assert_eq!(
        pointer_home((1470.0, 500.0), &[HALL], &[DESK]),
        Some((1468.0, 500.0))
    );
    // Below the desk's own edge: the nearest corner.
    assert_eq!(
        pointer_home((2000.0, 970.0), &[HALL], &[DESK]),
        Some((1468.0, 954.0))
    );
    let far = Area { x: 3390.0, ..DESK };
    assert_eq!(
        pointer_home((3300.0, 10.0), &[HALL], &[DESK, far]),
        Some((3392.0, 10.0))
    );
}

#[test]
fn out_03_a_pointer_elsewhere_is_left_alone() {
    assert_eq!(pointer_home((700.0, 500.0), &[HALL], &[DESK]), None);
    assert_eq!(pointer_home((1469.9, 500.0), &[HALL], &[DESK]), None);
    // With one display there is nowhere else to go.
    assert_eq!(pointer_home((1500.0, 500.0), &[HALL], &[]), None);
}
