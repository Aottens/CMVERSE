//! Where a route puts its screen on an output (OUT-01): in the output's pixels, without changing the screen's shape,
//! and scaled once more when the display is not the size the routes were made for.

#![allow(clippy::unwrap_used)]

use cmverse_core::{Rect, Route};
use cmverse_output::gpu::{Area, Route as Placed};

const SCREEN: (u32, u32) = (1920, 1080);

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
    Area { x, y, w, h }
}

fn route(part: Option<Rect>, place: Option<Rect>) -> Route {
    Route {
        screen: "room".into(),
        part,
        place,
    }
}

#[test]
fn out_01_a_route_without_a_place_takes_the_whole_output_and_keeps_the_shape() {
    let placed = Placed::of(&route(None, None), SCREEN, (3840, 1080), (3840, 1080));
    assert_eq!(placed.screen, SCREEN);
    assert_eq!(placed.part, area(0.0, 0.0, 1920.0, 1080.0));
    assert_eq!(placed.place, area(960.0, 0.0, 1920.0, 1080.0));
}

#[test]
fn out_01_a_route_puts_its_screen_at_its_place_in_pixels() {
    let place = rect(1920.0, 0.0, 1920.0, 1080.0);
    let placed = Placed::of(
        &route(None, Some(place)),
        SCREEN,
        (3840, 1080),
        (3840, 1080),
    );
    assert_eq!(placed.place, area(1920.0, 0.0, 1920.0, 1080.0));
    // A place of another shape: the screen fits in its middle.
    let tall = rect(0.0, 0.0, 240.0, 270.0);
    let placed = Placed::of(&route(None, Some(tall)), SCREEN, (480, 270), (480, 270));
    assert_eq!(placed.place, area(0.0, 68.0, 240.0, 135.0));
}

#[test]
fn out_01_a_route_can_take_a_part_of_its_screen() {
    let right_half = rect(0.5, 0.0, 0.5, 1.0);
    let place = rect(1920.0, 0.0, 1920.0, 1080.0);
    let placed = Placed::of(
        &route(Some(right_half), Some(place)),
        SCREEN,
        (3840, 1080),
        (3840, 1080),
    );
    assert_eq!(placed.part, area(960.0, 0.0, 960.0, 1080.0));
    assert_eq!(placed.place, area(2400.0, 0.0, 960.0, 1080.0));
}

#[test]
fn out_01_a_display_of_another_size_scales_all_its_routes_once() {
    let place = rect(1920.0, 0.0, 1920.0, 1080.0);
    let placed = Placed::of(&route(None, Some(place)), SCREEN, (3840, 1080), (1920, 540));
    assert_eq!(placed.place, area(960.0, 0.0, 960.0, 540.0));
    // An output that says no size has the size of its display.
    let placed = Placed::of(&route(None, None), SCREEN, (0, 0), (480, 270));
    assert_eq!(placed.place, area(0.0, 0.0, 480.0, 270.0));
}

/// FIX-76: a display of another proportion shows the whole output in its middle, in its shape, with black around it.
#[test]
fn out_01_a_display_of_another_proportion_keeps_the_shape_of_all_its_routes() {
    let on = |x: f32, declared, actual| {
        let place = rect(x, 0.0, 1920.0, 1080.0);
        Placed::of(&route(None, Some(place)), SCREEN, declared, actual).place
    };
    // Lower than the display: two halves side by side, black above and below.
    let wide = (3840, 1080);
    assert_eq!(on(0.0, wide, (2560, 1440)), area(0.0, 360.0, 1280.0, 720.0));
    let right = on(1920.0, wide, (2560, 1440));
    assert_eq!(right, area(1280.0, 360.0, 1280.0, 720.0));
    // Narrower than the display: black at the left and the right.
    assert_eq!(
        on(0.0, (1920, 1080), (3840, 1080)),
        area(960.0, 0.0, 1920.0, 1080.0)
    );
}
