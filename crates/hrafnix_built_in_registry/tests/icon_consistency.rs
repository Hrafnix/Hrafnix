//! Ensures every built-in component icon follows the shared icon style.

use hrafnix_built_in_registry::registry::definitions;
use std::collections::{BTreeMap, BTreeSet};

/// Returns the exact root element every icon must start with.
fn expected_root(width: u16, height: u16) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#
    )
}

#[test]
fn icons_use_themeable_single_line_svg() {
    for definition in definitions() {
        let key = definition.key();
        let icon = definition.icon();
        let svg = icon.svg_image();
        let dimensions = icon.dimensions();

        assert!(
            svg.starts_with(&expected_root(dimensions.width(), dimensions.height())),
            "{key}: icon root element or viewBox does not match the icon style and dimensions"
        );
        assert!(svg.ends_with("</svg>"), "{key}: icon must end with </svg>");
        assert!(
            !svg.contains(['\n', '\r']),
            "{key}: icon must be a single line"
        );
        assert!(
            !svg.contains('#') && !svg.contains("rgb("),
            "{key}: icon must use currentColor instead of hard-coded colours"
        );
    }
}

#[test]
fn ports_lie_on_icon_boundary_at_unique_locations() {
    for definition in definitions() {
        let key = definition.key();
        let dimensions = definition.icon().dimensions();
        let (width, height) = (dimensions.width(), dimensions.height());
        let mut locations = BTreeSet::new();

        for port in definition.ports() {
            let location = port.gui_metadata().location();
            let (x, y) = (location.x(), location.y());
            assert!(
                x <= width && y <= height,
                "{key}: port {} at ({x}, {y}) lies outside the {width}x{height} icon",
                port.id()
            );
            assert!(
                x == 0 || y == 0 || x == width || y == height,
                "{key}: port {} at ({x}, {y}) is not on the icon boundary",
                port.id()
            );
            assert!(
                locations.insert((x, y)),
                "{key}: port {} shares location ({x}, {y}) with another port",
                port.id()
            );
        }
    }
}

#[test]
fn icons_are_distinct_within_each_plugin() {
    let mut seen = BTreeMap::new();
    for definition in definitions() {
        let key = definition.key();
        let entry = (key.plugin().as_str(), definition.icon().svg_image());
        if let Some(previous) = seen.insert(entry, key.to_string()) {
            panic!("{key}: icon is identical to {previous}");
        }
    }
}
