//! Integration tests for the built-in translation catalog.

use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use hrafnix_translation::generate_translation_map;
use std::collections::{BTreeSet, HashMap};

const LANGUAGES: [&str; 7] = ["en", "zh", "de", "es", "fr", "ja", "ko"];

const TRANSLATION_KEYS: [&str; 243] = [
    "built_in_registry_minimum_angle_exceeds_maximum_angle",
    "built_in_registry_minimum_position_exceeds_maximum_position",
    "built_in_registry_ball_screw_zero_lead",
    "datastore_index_not_found",
    "datastore_key_conflict",
    "datastore_key_not_found",
    "datastore_map_value_set_not_supported",
    "datastore_missing_schema",
    "datastore_schema_mismatch",
    "datastore_tab_or_separator_value_set_not_supported",
    "design_component_background_decoration_not_found",
    "design_component_connection_not_found",
    "design_component_foreground_decoration_not_found",
    "design_component_instance_not_found",
    "design_component_interface_component_not_found",
    "design_component_no_saved_snapshot",
    "design_component_port_not_found",
    "design_instance_builtin_source_missing",
    "design_instance_external_source_unresolved",
    "design_instance_source_stale",
    "design_model_background_decoration_not_found",
    "design_model_component_not_found",
    "design_model_connection_not_found",
    "design_model_foreground_decoration_not_found",
    "design_model_no_saved_snapshot",
    "design_project_create_manifest_check_failed",
    "design_project_create_manifest_exists",
    "design_project_create_working_directory_failed",
    "design_project_self_dependency",
    "design_project_version_invalid_format",
    "design_project_working_directory_resolve_failed",
    "expression_engine_evaluation_add_requires_numeric_arguments",
    "expression_engine_evaluation_custom_function_failed",
    "expression_engine_evaluation_division_by_zero",
    "expression_engine_evaluation_expected_definition_value",
    "expression_engine_evaluation_expected_number_with_units_definition",
    "expression_engine_evaluation_expected_table_cell_number",
    "expression_engine_evaluation_expected_table_field_index",
    "expression_engine_evaluation_expected_table_for_indexing",
    "expression_engine_evaluation_expected_table_parameter",
    "expression_engine_evaluation_expected_table_row_index",
    "expression_engine_evaluation_expected_unit_value",
    "expression_engine_evaluation_floating_point_not_finite",
    "expression_engine_evaluation_function_name_empty",
    "expression_engine_evaluation_function_not_defined",
    "expression_engine_evaluation_function_wrong_argument_count_exact",
    "expression_engine_evaluation_function_wrong_argument_count_maximum",
    "expression_engine_evaluation_function_wrong_argument_count_minimum",
    "expression_engine_evaluation_function_wrong_argument_count_range",
    "expression_engine_evaluation_incompatible_units",
    "expression_engine_evaluation_integer_overflow",
    "expression_engine_evaluation_invalid_choice",
    "expression_engine_evaluation_invalid_index_count",
    "expression_engine_evaluation_invalid_integer_exponent",
    "expression_engine_evaluation_invalid_unary_operation",
    "expression_engine_evaluation_invalid_unit_for_family",
    "expression_engine_evaluation_invalid_unit_id",
    "expression_engine_evaluation_missing_first_index",
    "expression_engine_evaluation_missing_required_function",
    "expression_engine_evaluation_missing_required_global",
    "expression_engine_evaluation_missing_required_parameter",
    "expression_engine_evaluation_missing_required_variable",
    "expression_engine_evaluation_missing_second_index",
    "expression_engine_evaluation_modulus_by_zero",
    "expression_engine_evaluation_offset_temperature_arithmetic",
    "expression_engine_evaluation_sum_requires_numeric_arguments",
    "expression_engine_evaluation_table_cell_missing_column_definition",
    "expression_engine_evaluation_table_cell_missing_unit",
    "expression_engine_evaluation_table_column_count_mismatch",
    "expression_engine_evaluation_table_column_index_out_of_bounds",
    "expression_engine_evaluation_table_column_requirement_failed_constant",
    "expression_engine_evaluation_table_column_requirement_failed_constant_or_decreasing",
    "expression_engine_evaluation_table_column_requirement_failed_constant_or_increasing",
    "expression_engine_evaluation_table_column_requirement_failed_decreasing",
    "expression_engine_evaluation_table_column_requirement_failed_increasing",
    "expression_engine_evaluation_table_column_requirement_missing_cell",
    "expression_engine_evaluation_table_field_not_found",
    "expression_engine_evaluation_table_index_count",
    "expression_engine_evaluation_table_missing_column_definition",
    "expression_engine_evaluation_table_row_index_out_of_bounds",
    "expression_engine_evaluation_table_unit_conversion_failed",
    "expression_engine_evaluation_table_unit_count_mismatch",
    "expression_engine_evaluation_table_value_above_maximum",
    "expression_engine_evaluation_table_value_below_minimum",
    "expression_engine_evaluation_unit_conversion_failed",
    "expression_engine_evaluation_unknown_unit",
    "expression_engine_evaluation_unsupported_operator",
    "expression_engine_evaluation_value_above_maximum",
    "expression_engine_evaluation_value_below_minimum",
    "expression_engine_evaluation_variable_not_found",
    "expression_engine_function_argument_float_conversion_failed",
    "expression_engine_function_argument_float_precision_loss",
    "expression_engine_function_argument_integer_conversion_failed",
    "expression_engine_function_argument_must_be_finite",
    "expression_engine_function_argument_must_be_float",
    "expression_engine_function_argument_must_be_number",
    "expression_engine_function_argument_must_be_string",
    "expression_engine_function_argument_out_of_integer_range",
    "expression_engine_function_arguments_mixed_numeric_types",
    "expression_engine_function_clamp_minimum_exceeds_maximum",
    "expression_engine_function_if_condition_must_be_boolean",
    "expression_engine_function_incompatible_units",
    "expression_engine_function_length_result_too_large",
    "expression_engine_function_missing_expected_argument",
    "expression_engine_lexer_invalid_character",
    "expression_engine_lexer_invalid_number",
    "expression_engine_lexer_invalid_operator",
    "expression_engine_lexer_invalid_string",
    "expression_engine_lexer_unterminated_string_literal",
    "expression_engine_parser_expected_end_of_input",
    "expression_engine_parser_expected_expression",
    "expression_engine_parser_expected_operator",
    "expression_engine_parser_expected_specific_operator",
    "expression_engine_parser_function_name_required_expression",
    "expression_engine_parser_function_name_required_number",
    "expression_engine_parser_function_name_required_text",
    "expression_engine_parser_invalid_prefix_operator",
    "expression_engine_translator_binary_missing_left_operand",
    "expression_engine_translator_binary_missing_right_operand",
    "expression_engine_translator_index_missing_index",
    "expression_engine_translator_index_missing_target",
    "expression_engine_translator_index_target_must_be_identifier",
    "expression_engine_translator_invalid_numeric_literal",
    "expression_engine_translator_unary_missing_operand",
    "expression_engine_translator_unary_plus_missing_operand",
    "expression_engine_translator_unsupported_operator",
    "files_canvas_overlap",
    "files_component_builtin_icon",
    "files_component_dimensions_too_small",
    "files_component_instance_builtin_icon",
    "files_component_instance_dimensions_too_small",
    "files_component_multi_port",
    "files_component_source_mismatch",
    "files_connection_duplicate",
    "files_connection_incompatible_ports",
    "files_connection_self",
    "files_connection_unknown_component",
    "files_connection_unknown_port",
    "files_duplicate_column_key",
    "files_duplicate_component_id",
    "files_duplicate_dependency_key",
    "files_duplicate_document_id",
    "files_duplicate_global_key",
    "files_duplicate_interface_component_port",
    "files_duplicate_map_entry_key",
    "files_duplicate_map_item_key",
    "files_duplicate_parameter_key",
    "files_duplicate_port_id",
    "files_duplicate_translation_key",
    "files_duplicate_translation_language",
    "files_duplicate_variable_key",
    "files_incomplete_utf8",
    "files_interface_component_unknown_port",
    "files_invalid_component_icon_path",
    "files_invalid_component_instance_icon_path",
    "files_invalid_component_source_path",
    "files_invalid_file_name",
    "files_invalid_port_kind",
    "files_invalid_required_port_group",
    "files_invalid_utf8",
    "files_io_address_in_use",
    "files_io_address_not_available",
    "files_io_already_exists",
    "files_io_argument_list_too_long",
    "files_io_broken_pipe",
    "files_io_connection_aborted",
    "files_io_connection_refused",
    "files_io_connection_reset",
    "files_io_crosses_devices",
    "files_io_deadlock",
    "files_io_directory_not_empty",
    "files_io_error",
    "files_io_executable_file_busy",
    "files_io_file_too_large",
    "files_io_host_unreachable",
    "files_io_interrupted",
    "files_io_invalid_data",
    "files_io_invalid_filename",
    "files_io_invalid_input",
    "files_io_network_down",
    "files_io_network_unreachable",
    "files_io_not_a_directory",
    "files_io_not_a_file",
    "files_io_not_connected",
    "files_io_not_found",
    "files_io_not_seekable",
    "files_io_other",
    "files_io_out_of_memory",
    "files_io_path_not_absolute",
    "files_io_permission_denied",
    "files_io_quota_exceeded",
    "files_io_read_only_filesystem",
    "files_io_replaced_sync_failed",
    "files_io_resource_busy",
    "files_io_stale_network_file_handle",
    "files_io_storage_full",
    "files_io_timed_out",
    "files_io_too_many_links",
    "files_io_unexpected_eof",
    "files_io_unsupported",
    "files_io_would_block",
    "files_io_write_zero",
    "files_json_data",
    "files_json_serialization",
    "files_json_syntax",
    "files_json_unexpected_eof",
    "files_required_port_expansion_limit",
    "files_required_ports_exposed_type_mismatch",
    "files_required_ports_unconnected",
    "files_requires_newer_hrafnix",
    "files_table_default_row_width",
    "files_table_unit_count_mismatch",
    "files_toml_parse",
    "files_toml_serialization",
    "files_unknown_port_type",
    "hrafnix_about",
    "hrafnix_arguments",
    "hrafnix_commands",
    "hrafnix_error",
    "hrafnix_error_invalid_input",
    "hrafnix_error_invalid_value",
    "hrafnix_error_similar_argument",
    "hrafnix_error_similar_subcommand",
    "hrafnix_error_unexpected_argument",
    "hrafnix_error_unrecognized_subcommand",
    "hrafnix_error_value_required",
    "hrafnix_format",
    "hrafnix_help",
    "hrafnix_language",
    "hrafnix_more_information",
    "hrafnix_new",
    "hrafnix_options",
    "hrafnix_simulate",
    "hrafnix_supported_languages",
    "hrafnix_tip",
    "hrafnix_usage",
    "hrafnix_version",
    "keys_identifier_empty",
    "keys_identifier_invalid_character",
    "keys_identifier_invalid_prefix",
    "keys_identifier_reserved",
    "keys_project_key_empty",
    "keys_project_key_invalid_format",
];

const TRANSLATION_TEXTS: [&str; 111] = [
    "A flexible geared shaft connecting two rotational mechanical attachment points.",
    "A flexible shaft connecting two rotational mechanical attachment points.",
    "A linear spring connecting two translational mechanical attachment points.",
    "A linear spring that becomes slack when its attachment points separate beyond the free length.",
    "A rotational inertia coupled between two shafts with a configured gear ratio.",
    "A rotational inertia with multi-port rotational mechanical attachment points.",
    "A rotational inertia with static and kinetic Coulomb friction.",
    "A rotational inertia with two rotational mechanical attachment points.",
    "A stationary boundary for multiple translational mechanical connections.",
    "A stationary boundary for translational mechanical motion.",
    "A stationary wall with a stop position and viscous friction.",
    "A torsional spring connecting two rotational mechanical attachment points.",
    "A translating mass coupled through a lever with two configured arm lengths.",
    "A translating mass with multi-port mechanical attachment points.",
    "A translating mass with static and kinetic Coulomb friction.",
    "A translating mass with two mechanical attachment points.",
    "Angle",
    "Angle sensor",
    "Angle source",
    "Angular velocity",
    "Angular velocity sensor",
    "Angular velocity source",
    "Applies a configured force to a translational mechanical attachment point.",
    "Applies a configured torque to a rotational mechanical attachment point.",
    "Attachment",
    "Ball screw",
    "Connects two translational mechanical attachment points without adding dynamics.",
    "Controls a rotational mechanical attachment point to follow a speed reference with an internal PID controller.",
    "Converts between translational and rotational motion with a ball screw.",
    "Converts between translational and rotational motion with a rack and pinion.",
    "Couples two rotational mechanical attachment points through a geared friction clutch.",
    "Couples two rotational mechanical attachment points through a worm gear drive.",
    "Couples two translational mechanical attachment points through a pulley with viscous friction.",
    "Derivative gain",
    "Fixed position",
    "Fixed support",
    "Force",
    "Force sensor",
    "Force source",
    "Free-length wall",
    "Friction speed",
    "Gain",
    "Gear clutch",
    "Gear friction coefficient",
    "Gear ratio",
    "Gear shaft",
    "Imposes a configured angle and angular velocity on a rotational mechanical attachment point.",
    "Imposes a configured angular velocity on a rotational mechanical attachment point.",
    "Imposes a configured velocity on a translational mechanical attachment point.",
    "Initial position",
    "Initial velocity",
    "Input",
    "Integral gain",
    "Kinetic friction",
    "Left attachment",
    "Left end",
    "Lever arm 1",
    "Lever arm 2",
    "Linear spring",
    "Mass",
    "Mass with Coulomb friction",
    "Mass with lever",
    "Maximum angle",
    "Maximum position",
    "Maximum torque",
    "Measures the angle of a rotational mechanical attachment point.",
    "Measures the angular velocity of a rotational mechanical attachment point.",
    "Measures the force at a translational mechanical attachment point.",
    "Measures the position of a translational mechanical attachment point.",
    "Measures the torque at a rotational mechanical attachment point.",
    "Measures the velocity of a translational mechanical attachment point.",
    "Minimum angle",
    "Minimum position",
    "Moment of inertia",
    "Motor",
    "Multi-port fixed support",
    "Multi-port mass",
    "Multi-port rotational inertia",
    "Multiplies a scalar input by a constant gain.",
    "Numerical damping",
    "Output",
    "Position",
    "Position sensor",
    "Proportional gain",
    "Pulley",
    "Rack and pinion",
    "Reverse efficiency",
    "Right attachment",
    "Right end",
    "Rotational inertia",
    "Rotational inertia with Coulomb friction",
    "Rotational inertia with gear ratio",
    "Rotational shaft",
    "Screw efficiency",
    "Screw lead",
    "Speed reference",
    "Speed sensor",
    "Spring with slack",
    "Static friction",
    "Stiffness",
    "Stop position",
    "Torque",
    "Torque sensor",
    "Torque source",
    "Torsional spring",
    "Translational lossless connector",
    "Unstretched length",
    "Velocity",
    "Velocity source",
    "Viscous friction",
    "Worm drive",
];

#[test]
fn generated_map_contains_every_translation_key() {
    let map = generate_translation_map(&SharedStringStore::new());
    assert_eq!(map.len(), TRANSLATION_KEYS.len() + TRANSLATION_TEXTS.len());

    for key in TRANSLATION_KEYS.into_iter().chain(TRANSLATION_TEXTS) {
        assert!(map.contains_key(key), "missing translation key {key}");

        for language in LANGUAGES {
            assert!(
                map.languages_for_key(key)
                    .is_some_and(|languages| { languages.iter().any(|value| value == language) }),
                "missing {language} translation for {key}"
            );
            assert!(
                map.get_translation(key, language, None)
                    .is_some_and(|value| !value.as_str().is_empty()),
                "empty {language} translation for {key}"
            );
        }
    }
}

/// Extracts placeholder names, rejecting malformed catalog templates.
#[expect(
    clippy::panic,
    reason = "clippy does not treat integration-test helpers as tests; a malformed template must fail the test"
)]
fn placeholders(template: &str) -> BTreeSet<&str> {
    template
        .split("%{")
        .skip(1)
        .map(|part| {
            let (name, _) = part
                .split_once('}')
                .unwrap_or_else(|| panic!("unterminated placeholder in {template:?}"));
            assert!(!name.is_empty(), "empty placeholder in {template:?}");
            name
        })
        .collect()
}

#[test]
fn generated_map_uses_consistent_placeholders_in_every_language() {
    let map = generate_translation_map(&SharedStringStore::new());

    for key in TRANSLATION_KEYS.into_iter().chain(TRANSLATION_TEXTS) {
        let english = map
            .get_translation(key, "en", None)
            .unwrap_or_else(|| panic!("missing English translation for {key}"));
        let expected = placeholders(english.as_str());

        let languages = map
            .languages_for_key(key)
            .unwrap_or_else(|| panic!("missing translation key {key}"));
        for language in languages {
            let translation = map
                .get_translation(key, &language, None)
                .unwrap_or_else(|| panic!("missing {language} translation for {key}"));
            assert_eq!(
                placeholders(translation.as_str()),
                expected,
                "placeholder mismatch for {key}: {language}"
            );
        }
    }
}

#[test]
fn generated_map_selects_each_supported_language() {
    let map = generate_translation_map(&SharedStringStore::new());
    let expected = [
        ("en", "Invalid key: key cannot be empty"),
        ("zh", "无效键：键不能为空"),
        (
            "de",
            "Ungültiger Schlüssel: Der Schlüssel darf nicht leer sein",
        ),
        ("es", "Clave no válida: la clave no puede estar vacía"),
        ("fr", "Clé non valide : la clé ne peut pas être vide"),
        ("ja", "無効なキー: キーを空にすることはできません"),
        ("ko", "잘못된 키: 키는 비워둘 수 없습니다"),
    ];

    assert_eq!(
        expected.map(|(language, _)| language),
        LANGUAGES,
        "the locale fixture must cover every supported language"
    );
    for (language, expected_translation) in expected {
        let translation = map.get_translation("keys_identifier_empty", language, None);
        assert_eq!(
            translation.as_ref().map(ShareableString::as_str),
            Some(expected_translation),
            "incorrect {language} translation"
        );
    }
}

#[test]
fn generated_map_translates_english_component_labels_directly() {
    let map = generate_translation_map(&SharedStringStore::new());
    for (label, german) in [
        ("Fixed support", "Festlager"),
        ("Fixed position", "Feste Position"),
        ("Attachment", "Anschluss"),
        ("Gain", "Verstärkung"),
        (
            "Multiplies a scalar input by a constant gain.",
            "Multipliziert einen skalaren Eingang mit einer konstanten Verstärkung.",
        ),
    ] {
        assert_eq!(
            map.get_translation(label, "de", None)
                .as_ref()
                .map(ShareableString::as_str),
            Some(german)
        );
        assert_eq!(
            map.get_translation(label, "unknown", None)
                .as_ref()
                .map(ShareableString::as_str),
            Some(label)
        );
    }
}

#[test]
fn generated_map_substitutes_parameters_in_localized_messages() {
    let store = SharedStringStore::new();
    let map = generate_translation_map(&store);
    let params = HashMap::from([
        (store.launder("function"), store.launder("sum")),
        (store.launder("expected"), store.launder("2")),
        (store.launder("actual"), store.launder("3")),
    ]);

    let translation = map.get_translation(
        "expression_engine_evaluation_function_wrong_argument_count_exact",
        "de",
        Some(&params),
    );

    assert_eq!(
        translation.as_ref().map(ShareableString::as_str),
        Some("Die Funktion „sum“ erfordert genau 2 Argumente, erhalten wurden 3.")
    );
}

#[test]
fn generated_map_falls_back_to_english_for_unknown_language() {
    let map = generate_translation_map(&SharedStringStore::new());

    assert_eq!(map.get_fallback_language().as_ref(), "en");
    assert_eq!(
        map.get_translation("datastore_key_not_found", "unknown", None)
            .as_ref()
            .map(ShareableString::as_str),
        Some("Key not found")
    );
}

#[test]
fn generated_map_returns_none_for_unknown_key() {
    let map = generate_translation_map(&SharedStringStore::new());

    assert!(
        map.get_translation("translation_key_that_does_not_exist", "en", None)
            .is_none()
    );
}
