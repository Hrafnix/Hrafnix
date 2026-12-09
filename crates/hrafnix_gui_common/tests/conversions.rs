//! Public conversions between immutable snapshots and editable drawing values.

use hrafnix_gui_common::{constant, editable};
use std::ops::Div;

#[test]
fn positions_preserve_coordinates_and_edit_independently() {
    for (x, y) in [(0, 0), (i32::MIN, i32::MAX), (123, -456)] {
        let original = constant::Position::new(x, y);
        let mut edited = editable::Position::from(original);
        assert_eq!((edited.x(), edited.y()), (x, y));
        assert_eq!(constant::Position::from(edited), original);

        edited.set_x(y);
        edited.set_y(x);
        let updated = constant::Position::from(edited);
        assert_eq!((updated.x(), updated.y()), (y, x));
        assert_eq!((original.x(), original.y()), (x, y));
    }
}

#[test]
fn dimensions_preserve_bounds_and_edit_independently() {
    for (width, height) in [(0, 0), (0, u16::MAX), (u16::MAX, 0), (123, 456)] {
        let original = constant::Dimension::new(width, height);
        let mut edited = editable::Dimension::from(original);
        assert_eq!((edited.width(), edited.height()), (width, height));
        assert_eq!(constant::Dimension::from(edited), original);

        edited.set_width(height);
        edited.set_height(width);
        let updated = constant::Dimension::from(edited);
        assert_eq!((updated.width(), updated.height()), (height, width));
        assert_eq!((original.width(), original.height()), (width, height));
    }
}

#[test]
fn port_locations_preserve_bounds_and_edit_independently() {
    for (x, y) in [(0, 0), (0, u16::MAX), (u16::MAX, 0), (123, 456)] {
        let original = constant::PortLocation::new(x, y);
        let mut edited = editable::PortLocation::from(original);
        assert_eq!((edited.x(), edited.y()), (x, y));
        assert_eq!(constant::PortLocation::from(edited), original);

        edited.set_x(y);
        edited.set_y(x);
        let updated = constant::PortLocation::from(edited);
        assert_eq!((updated.x(), updated.y()), (y, x));
        assert_eq!((original.x(), original.y()), (x, y));
    }
}

#[test]
fn all_font_sizes_preserve_hundredths_and_decimal_values() {
    for size in 0..=u16::MAX {
        let original = constant::FontSize::new(size);
        let edited = editable::FontSize::from(original);
        assert_eq!(edited.size(), size);
        assert_eq!(constant::FontSize::from(edited), original);
        let expected = Div::div(f32::from(size), 100.0).to_bits();
        assert_eq!(original.to_float().to_bits(), expected);
        assert_eq!(edited.to_float().to_bits(), expected);
    }
}

#[test]
fn font_size_edits_round_and_clamp_without_changing_the_original() {
    let original = constant::FontSize::new(1200);
    for (value, expected) in [
        (12.345, 1235),
        (-1.0, 0),
        (655.36, u16::MAX),
        (f32::NAN, 0),
        (f32::NEG_INFINITY, 0),
        (f32::INFINITY, u16::MAX),
    ] {
        let mut edited = editable::FontSize::from(original);
        edited.set_from_float(value);
        assert_eq!(constant::FontSize::from(edited).size(), expected);
        assert_eq!(original.size(), 1200);
    }
}

#[test]
fn every_rotation_converts_in_both_directions() {
    assert_eq!(constant::Rotation::default().degrees(), 0);
    assert_eq!(editable::Rotation::default().degrees(), 0);
    for (original, edited, degrees) in [
        (
            constant::Rotation::Degrees0,
            editable::Rotation::Degrees0,
            0,
        ),
        (
            constant::Rotation::Degrees90,
            editable::Rotation::Degrees90,
            90,
        ),
        (
            constant::Rotation::Degrees180,
            editable::Rotation::Degrees180,
            180,
        ),
        (
            constant::Rotation::Degrees270,
            editable::Rotation::Degrees270,
            270,
        ),
    ] {
        assert_eq!(editable::Rotation::from(original), edited);
        assert_eq!(constant::Rotation::from(edited), original);
        assert_eq!(original.degrees(), degrees);
        assert_eq!(edited.degrees(), degrees);
    }
}

#[test]
fn connection_lines_preserve_midpoints_and_normalization_in_both_directions() {
    let first = constant::Position::new(i32::MIN, i32::MAX);
    let second = constant::Position::new(10, -10);
    for points in [
        vec![],
        vec![first],
        vec![first, first, second, second, first],
    ] {
        let original = constant::ConnectionLine::new(points.clone());
        let edited = editable::ConnectionLine::from(original.clone());
        let expected = points.into_iter().map(Into::into).collect();
        assert_eq!(edited, editable::ConnectionLine::new(expected));
        assert_eq!(constant::ConnectionLine::from(edited), original);
    }
    let line = constant::ConnectionLine::new(vec![first, first, second, second, first]);
    assert_eq!(line.midpoints(), &[first, second, first]);
}

#[test]
fn connection_line_edits_do_not_change_the_original_snapshot() {
    let original = constant::ConnectionLine::new(vec![
        constant::Position::new(0, 0),
        constant::Position::new(10, 10),
    ]);
    let mut edited = editable::ConnectionLine::from(original.clone());
    let point = editable::Position::new(20, 0);
    edited.set_midpoints(vec![point, point, editable::Position::new(10, 10), point]);

    let updated = constant::ConnectionLine::from(edited);
    assert_eq!(
        updated.midpoints(),
        &[
            constant::Position::new(20, 0),
            constant::Position::new(10, 10),
            constant::Position::new(20, 0),
        ],
    );
    assert_eq!(
        original.midpoints(),
        &[
            constant::Position::new(0, 0),
            constant::Position::new(10, 10),
        ],
    );
}
