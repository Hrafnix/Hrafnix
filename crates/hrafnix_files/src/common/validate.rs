use crate::data::component::ComponentFile;
use crate::data::component_instance::ComponentInstance;
use crate::data::connection::Connection;
use crate::data::decoration_foreground::ForegroundDecoration;
use crate::data::graphics::{Dimension, Position, Rotation};
use crate::data::interface_component::InterfaceComponent;
use crate::data::model::ModelFile;
use crate::data::port::Port;
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

/// Checks a component file's semantic and canvas invariants, returning all errors if any exist.
pub(crate) fn validate_component_file(component: &ComponentFile) -> Result<(), Vec<Message>> {
    let errors = collect_component_errors(component);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Checks a model file's semantic and canvas invariants, returning all errors if any exist.
pub(crate) fn validate_model_file(model: &ModelFile) -> Result<(), Vec<Message>> {
    let errors = collect_model_errors(model);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Collects all semantic and canvas validation errors for a component file.
pub(crate) fn collect_component_errors(component: &ComponentFile) -> Vec<Message> {
    let mut errors = Vec::new();
    collect_component_interface_errors(
        component.interface_components(),
        component.components(),
        component.ports(),
        &mut errors,
    );
    collect_canvas_overlap_errors(
        component.foreground_decorations(),
        component.components(),
        component.interface_components(),
        component.connections(),
        &mut errors,
    );
    errors
}

/// Collects all semantic and canvas validation errors for a model file.
pub(crate) fn collect_model_errors(model: &ModelFile) -> Vec<Message> {
    let mut errors = collect_component_instance_errors(model.components());
    collect_canvas_overlap_errors(
        model.foreground_decorations(),
        model.components(),
        &[],
        model.connections(),
        &mut errors,
    );
    errors
}

/// Appends semantic validation errors for a component's ports, nested instances,
/// and interface components.
fn collect_component_interface_errors(
    interfaces: &[InterfaceComponent],
    components: &[ComponentInstance],
    ports: &[Port],
    errors: &mut Vec<Message>,
) {
    collect_duplicate_keys(
        ports.iter().map(Port::id),
        "files_duplicate_port_id",
        errors,
    );
    for component in components {
        collect_duplicate_keys(
            component.ports().iter().map(Port::id),
            "files_duplicate_port_id",
            errors,
        );
    }
    collect_duplicate_keys(
        components
            .iter()
            .map(ComponentInstance::id)
            .chain(interfaces.iter().map(InterfaceComponent::id)),
        "files_duplicate_component_id",
        errors,
    );
    let declared_ports: BTreeSet<_> = ports.iter().map(Port::id).collect();
    for interface in interfaces {
        if !declared_ports.contains(interface.port()) {
            errors.push(Message::error_with_param(
                MessageCategory::File,
                "files_interface_component_unknown_port",
                "key",
                interface.port().as_str(),
            ));
        }
    }
    collect_duplicate_keys(
        interfaces.iter().map(InterfaceComponent::port),
        "files_duplicate_interface_component_port",
        errors,
    );
}

/// Collects all semantic validation errors for component instances: repeated
/// component identifiers and repeated port identifiers within snapshots.
fn collect_component_instance_errors(components: &[ComponentInstance]) -> Vec<Message> {
    let mut errors = Vec::new();
    collect_duplicate_keys(
        components.iter().map(ComponentInstance::id),
        "files_duplicate_component_id",
        &mut errors,
    );
    for component in components {
        collect_duplicate_keys(
            component.ports().iter().map(Port::id),
            "files_duplicate_port_id",
            &mut errors,
        );
    }
    errors
}

/// Axis-aligned bounding box in doubled integer coordinates so half-unit
/// centers from odd-dimension quarter-turn rotations remain exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CanvasBounds {
    /// Minimum X coordinate multiplied by 2.
    min_x2: i64,
    /// Maximum X coordinate multiplied by 2.
    max_x2: i64,
    /// Minimum Y coordinate multiplied by 2.
    min_y2: i64,
    /// Maximum Y coordinate multiplied by 2.
    max_y2: i64,
}

impl CanvasBounds {
    /// Creates a zero-area point bound.
    fn point(position: Position) -> Self {
        let left = i64::from(position.x()).saturating_mul(2);
        let top = i64::from(position.y()).saturating_mul(2);
        Self {
            min_x2: left,
            max_x2: left,
            min_y2: top,
            max_y2: top,
        }
    }

    /// Creates a bounding box from a top-left position, unrotated dimensions,
    /// and clockwise quarter-turn rotation about the center.
    fn rect(position: Position, dimensions: Dimension, rotation: Rotation) -> Self {
        let left = i64::from(position.x()).saturating_mul(2);
        let top = i64::from(position.y()).saturating_mul(2);
        let width = i64::from(dimensions.width());
        let height = i64::from(dimensions.height());
        match rotation {
            Rotation::Degrees0 | Rotation::Degrees180 => Self {
                min_x2: left,
                max_x2: left.saturating_add(width.saturating_mul(2)),
                min_y2: top,
                max_y2: top.saturating_add(height.saturating_mul(2)),
            },
            Rotation::Degrees90 | Rotation::Degrees270 => {
                let horizontal_center = left.saturating_add(width);
                let vertical_center = top.saturating_add(height);
                Self {
                    min_x2: horizontal_center.saturating_sub(height),
                    max_x2: horizontal_center.saturating_add(height),
                    min_y2: vertical_center.saturating_sub(width),
                    max_y2: vertical_center.saturating_add(width),
                }
            }
        }
    }

    /// Returns whether two bounds overlap (touching edges are allowed;
    /// points strictly inside a box or equal to another point overlap).
    const fn overlaps(self, other: Self) -> bool {
        axes_overlap(self.min_x2, self.max_x2, other.min_x2, other.max_x2)
            && axes_overlap(self.min_y2, self.max_y2, other.min_y2, other.max_y2)
    }
}

/// Checks 1D overlap where touching endpoints do not overlap, but two equal
/// zero-length points do.
const fn axes_overlap(a_min: i64, a_max: i64, b_min: i64, b_max: i64) -> bool {
    if a_min == a_max && b_min == b_max {
        a_min == b_min
    } else {
        a_min < b_max && b_min < a_max
    }
}

/// A labeled canvas element with its axis-aligned bounds.
struct CanvasItem {
    /// Human-readable identifier used in overlap diagnostics.
    label: String,
    /// Axis-aligned bounds in doubled coordinates.
    bounds: CanvasBounds,
}

/// Appends an error for each overlapping pair among foreground decorations,
/// component instances, interface components, and connection midpoints.
fn collect_canvas_overlap_errors(
    foreground_decorations: &[ForegroundDecoration],
    components: &[ComponentInstance],
    interface_components: &[InterfaceComponent],
    connections: &[Connection],
    errors: &mut Vec<Message>,
) {
    let mut items = Vec::with_capacity(
        foreground_decorations
            .len()
            .saturating_add(components.len())
            .saturating_add(interface_components.len()),
    );
    for decoration in foreground_decorations {
        items.push(CanvasItem {
            label: format!("foreground_decoration:{}", decoration.id()),
            bounds: CanvasBounds::rect(
                decoration.position(),
                decoration.dimensions(),
                Rotation::Degrees0,
            ),
        });
    }
    for component in components {
        items.push(CanvasItem {
            label: format!("component:{}", component.id()),
            bounds: CanvasBounds::rect(
                component.position(),
                component.gui_metadata().dimensions(),
                component.gui_metadata().rotation(),
            ),
        });
    }
    for interface in interface_components {
        items.push(CanvasItem {
            label: format!("interface_component:{}", interface.id()),
            bounds: CanvasBounds::point(interface.position()),
        });
    }
    for connection in connections {
        for (midpoint_index, midpoint) in connection.line().midpoints().iter().enumerate() {
            items.push(CanvasItem {
                label: format!(
                    "connection:{}.{}-{}.{}[{midpoint_index}]",
                    connection.from_component(),
                    connection.from_port(),
                    connection.to_component(),
                    connection.to_port(),
                ),
                bounds: CanvasBounds::point(*midpoint),
            });
        }
    }
    for (index, first) in items.iter().enumerate() {
        if let Some(rest) = items.get(index.saturating_add(1)..) {
            for second in rest {
                if first.bounds.overlaps(second.bounds) {
                    errors.push(Message::new_with_params(
                        MessageLevel::Error,
                        MessageCategory::File,
                        "files_canvas_overlap".into(),
                        [
                            ("first".into(), first.label.clone().into()),
                            ("second".into(), second.label.clone().into()),
                        ]
                        .into(),
                        None,
                    ));
                }
            }
        }
    }
}

/// Appends a localized error for each key that repeats an earlier key, in iteration order.
fn collect_duplicate_keys<'a, K: Ord + Display + 'a>(
    keys: impl IntoIterator<Item = &'a K>,
    message_key: &'static str,
    errors: &mut Vec<Message>,
) {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            errors.push(duplicate_key_error(message_key, key));
        }
    }
}

/// Rejects the first key that repeats an earlier key, in iteration order.
///
/// `message_key` is the localized diagnostic, which receives the repeated key as `key`.
pub(crate) fn ensure_unique_keys<'a, K: Ord + Display + 'a>(
    keys: impl IntoIterator<Item = &'a K>,
    message_key: &'static str,
) -> Result<(), Message> {
    let mut seen = BTreeSet::new();
    for key in keys {
        if !seen.insert(key) {
            return Err(duplicate_key_error(message_key, key));
        }
    }
    Ok(())
}

/// Collects entries read in file order, rejecting the first repeated key.
pub(crate) fn unique_entries<K: Ord + Display, T>(
    entries: impl IntoIterator<Item = (K, T)>,
    message_key: &'static str,
) -> Result<BTreeMap<K, T>, Message> {
    let mut map = BTreeMap::new();
    for (key, value) in entries {
        if map.contains_key(&key) {
            return Err(duplicate_key_error(message_key, &key));
        }
        map.insert(key, value);
    }
    Ok(map)
}

/// Reports a repeated key with the given localized diagnostic.
fn duplicate_key_error(message_key: &'static str, key: &impl Display) -> Message {
    Message::error_with_param(MessageCategory::File, message_key, "key", key.to_string())
}

/// Rejects the first default row whose width differs from the table's column count.
pub(crate) fn validate_default_rows(
    rows: &[Vec<String>],
    column_count: usize,
) -> Result<(), Message> {
    rows.iter()
        .enumerate()
        .find(|(_, row)| row.len() != column_count)
        .map_or(Ok(()), |(index, row)| {
            Err(Message::new_with_params(
                MessageLevel::Error,
                MessageCategory::File,
                "files_table_default_row_width".into(),
                [
                    ("row".into(), index.to_string().into()),
                    ("values".into(), row.len().to_string().into()),
                    ("columns".into(), column_count.to_string().into()),
                ]
                .into(),
                None,
            ))
        })
}

/// Rejects a table whose unit list does not have one entry per column.
pub(crate) fn validate_unit_count(unit_count: usize, column_count: usize) -> Result<(), Message> {
    if unit_count == column_count {
        return Ok(());
    }
    Err(Message::new_with_params(
        MessageLevel::Error,
        MessageCategory::File,
        "files_table_unit_count_mismatch".into(),
        [
            ("units".into(), unit_count.to_string().into()),
            ("columns".into(), column_count.to_string().into()),
        ]
        .into(),
        None,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::{ShareableString, SharedStringStore};
    use hrafnix_translation::generate_translation_map;

    /// Checks that every supported language substitutes all parameters.
    fn assert_translates_everywhere(message: &Message, english: &str) {
        let map = generate_translation_map(&SharedStringStore::new());
        let key = message.translate_data().message_key().as_str();
        assert_eq!(
            message
                .translated_message(&map, "en")
                .as_ref()
                .map(ShareableString::as_str),
            Some(english),
            "{key}"
        );
        for language in ["en", "zh", "de", "es", "fr", "ja", "ko"] {
            let translated = message.translated_message(&map, language).unwrap();
            assert!(!translated.as_str().contains("%{"), "{key}: {language}");
            for value in message.translate_data().message_params().values() {
                assert!(
                    translated.as_str().contains(value.as_str()),
                    "{key}: {language}: {value}"
                );
            }
            if language != "en" {
                assert_ne!(translated.as_str(), english, "{key}: {language}");
            }
        }
    }

    #[test]
    fn duplicate_keys_have_localized_diagnostics() {
        let cases = [
            ("files_duplicate_port_id", "Duplicate port ID 'pump'"),
            (
                "files_duplicate_interface_component_port",
                "Duplicate interface component for port 'pump'",
            ),
            (
                "files_duplicate_component_id",
                "Duplicate component ID 'pump'",
            ),
            (
                "files_duplicate_parameter_key",
                "Duplicate parameter key 'pump'",
            ),
            ("files_duplicate_global_key", "Duplicate global key 'pump'"),
            (
                "files_duplicate_variable_key",
                "Duplicate variable key 'pump'",
            ),
            ("files_duplicate_column_key", "Duplicate column key 'pump'"),
            (
                "files_duplicate_map_item_key",
                "Duplicate map item key 'pump'",
            ),
            (
                "files_duplicate_map_entry_key",
                "Duplicate map entry key 'pump'",
            ),
            (
                "files_duplicate_dependency_key",
                "Duplicate dependency name 'pump'",
            ),
            (
                "files_duplicate_translation_key",
                "Duplicate translation key 'pump'",
            ),
            (
                "files_duplicate_translation_language",
                "Duplicate translation language 'pump'",
            ),
        ];
        for (message_key, english) in cases {
            let keys = ["a", "pump", "b", "pump", "a"];
            let error = ensure_unique_keys(&keys, message_key).unwrap_err();
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::File);
            assert_eq!(error.translate_data().message_key().as_str(), message_key);
            assert_translates_everywhere(&error, english);

            let entries = keys.into_iter().map(|key| (key, ()));
            assert_eq!(unique_entries(entries, message_key).unwrap_err(), error);
        }
        assert!(ensure_unique_keys(&["a", "b"], "files_duplicate_column_key").is_ok());
        assert_eq!(
            unique_entries([("b", 2), ("a", 1)], "files_duplicate_column_key").unwrap(),
            BTreeMap::from([("a", 1), ("b", 2)])
        );
    }

    #[test]
    fn table_shape_errors_have_localized_diagnostics() {
        let rows = vec![vec!["1".to_owned(); 2], vec!["1".to_owned(); 3]];
        assert!(validate_default_rows(&rows[..1], 2).is_ok());
        let error = validate_default_rows(&rows, 2).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_table_default_row_width"
        );
        assert_translates_everywhere(
            &error,
            "Table default row 1 has 3 values but the table has 2 columns",
        );

        assert!(validate_unit_count(2, 2).is_ok());
        let error = validate_unit_count(1, 3).unwrap_err();
        assert_eq!(
            error.translate_data().message_key().as_str(),
            "files_table_unit_count_mismatch"
        );
        assert_translates_everywhere(
            &error,
            "Table unit count 1 does not match its column count 3",
        );
    }

    #[test]
    fn unknown_interface_ports_have_localized_diagnostics() {
        use crate::data::graphics::{Position, Rotation};
        use hrafnix_keys::{component_key, port_key};

        let interfaces = [InterfaceComponent::new(
            component_key!("inlet").into(),
            port_key!("flow").into(),
            Position::new(0, 0),
            Rotation::Degrees0,
        )];
        let mut errors = Vec::new();
        collect_component_interface_errors(&interfaces, &[], &[], &mut errors);
        assert_eq!(errors.len(), 1);
        assert_translates_everywhere(
            &errors[0],
            "Interface component references unknown port 'flow'",
        );
    }

    #[test]
    fn canvas_bounds_handles_touching_edges_points_rotations_and_extremes() {
        let a = CanvasBounds::rect(
            Position::new(0, 0),
            Dimension::new(100, 50),
            Rotation::Degrees0,
        );
        // Touching right and bottom edges do not overlap.
        let right_touch = CanvasBounds::rect(
            Position::new(100, 0),
            Dimension::new(20, 50),
            Rotation::Degrees0,
        );
        let bottom_touch = CanvasBounds::rect(
            Position::new(0, 50),
            Dimension::new(100, 20),
            Rotation::Degrees0,
        );
        assert!(!a.overlaps(right_touch));
        assert!(!a.overlaps(bottom_touch));
        // Point on edge does not overlap; point strictly inside does.
        assert!(!a.overlaps(CanvasBounds::point(Position::new(0, 0))));
        assert!(!a.overlaps(CanvasBounds::point(Position::new(100, 25))));
        assert!(a.overlaps(CanvasBounds::point(Position::new(50, 25))));
        // Equal points overlap; distinct points do not.
        assert!(
            CanvasBounds::point(Position::new(10, 20))
                .overlaps(CanvasBounds::point(Position::new(10, 20)))
        );
        assert!(
            !CanvasBounds::point(Position::new(10, 20))
                .overlaps(CanvasBounds::point(Position::new(11, 20)))
        );
        // 90-degree rotation of 100x50 at (0, 0) centers at (50, 25) -> x in [25, 75], y in [-25, 75].
        let rotated = CanvasBounds::rect(
            Position::new(0, 0),
            Dimension::new(100, 50),
            Rotation::Degrees90,
        );
        assert!(rotated.overlaps(CanvasBounds::point(Position::new(50, -10))));
        assert!(!rotated.overlaps(CanvasBounds::point(Position::new(10, 25))));
        assert!(!rotated.overlaps(CanvasBounds::point(Position::new(25, 0))));
        // Extreme i32 coordinates do not overflow.
        let max_box = CanvasBounds::rect(
            Position::new(i32::MAX, i32::MAX),
            Dimension::new(u16::MAX, u16::MAX),
            Rotation::Degrees90,
        );
        let min_box = CanvasBounds::rect(
            Position::new(i32::MIN, i32::MIN),
            Dimension::new(u16::MAX, u16::MAX),
            Rotation::Degrees270,
        );
        assert!(!max_box.overlaps(min_box));
    }

    #[test]
    fn canvas_overlap_errors_have_localized_diagnostics() {
        use crate::data::connection::ConnectionLine;
        use crate::data::decoration_foreground::{ForegroundDecorationKind, TextDecoration};
        use crate::data::graphics::FontSize;
        use hrafnix_keys::{component_key, port_key};

        let decorations = [ForegroundDecoration::new(
            "label".into(),
            Position::new(0, 0),
            Dimension::new(100, 50),
            ForegroundDecorationKind::Text(TextDecoration::new(
                "Title".into(),
                FontSize::new(1200),
            )),
        )];
        let connections = [Connection::new(
            component_key!("a").into(),
            port_key!("out").into(),
            component_key!("b").into(),
            port_key!("in_port").into(),
            ConnectionLine::new(vec![Position::new(50, 25)]),
        )];
        let mut errors = Vec::new();
        collect_canvas_overlap_errors(&decorations, &[], &[], &connections, &mut errors);
        assert_eq!(errors.len(), 1);
        assert_translates_everywhere(
            &errors[0],
            "Canvas elements 'foreground_decoration:label' and 'connection:a.out-b.in_port[0]' overlap",
        );
    }
}
