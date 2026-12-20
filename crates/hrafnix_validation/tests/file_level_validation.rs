//! Integration tests for file-backed model and component validation.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, NumberConstraint, NumberDefinition, NumberWithUnitsDefinition,
    ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen};
use hrafnix_domain::Icon;
use hrafnix_domain::constant::{
    Component, ComponentInstance, Dimension, GuiMetadata, Metadata, Model, Port, PortGuiMetadata,
    PortLocation, Position, Rotation, Translations,
};
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_domain::port::{PortType, SignalKind};
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::model::ModelFile;
use hrafnix_keys::{ConstComponentKey, component_key, parameter_key, port_key, variable_key};
use hrafnix_message::message::{MessageCategory, MessageLevel};
use hrafnix_model_settings::default_model_global_settings;
use hrafnix_units::UnitId;
use hrafnix_validation::file_level_validation::{
    FileValidationMode, validate_component_file, validate_component_snapshot, validate_model_file,
    validate_model_snapshot,
};
use std::collections::BTreeMap;

/// All validation modes in order for exhaustive mode checks.
const ALL_MODES: [FileValidationMode; 4] = [
    FileValidationMode::Save,
    FileValidationMode::Structure,
    FileValidationMode::Expression,
    FileValidationMode::Full,
];

/// Creates minimal valid document metadata.
fn metadata(name: &str) -> Metadata {
    Metadata::new(
        name.into(),
        "Description".into(),
        "Author".into(),
        MinimumVersion::CURRENT,
    )
}

/// Creates empty English translations.
fn translations() -> Translations {
    Translations::new("en".into(), BTreeMap::new())
}

/// Creates a file-backed child instance with optional ports, parameters, and variables.
fn child_instance(
    id: ConstComponentKey,
    position: Position,
    ports: Vec<Port>,
    parameters: ParameterObjectDefinition,
    variables: VariableObjectDefinition,
) -> ComponentInstance {
    ComponentInstance::new(
        id.into(),
        ComponentSource::File {
            path: "child.hxc".into(),
        },
        metadata("Child"),
        position,
        Rotation::Degrees0,
        GuiMetadata::new(Dimension::new(20, 20), Icon::File("child.svg".into())),
        ports,
        ParameterObjectFrozen::new(parameters),
        variables,
        ConstraintObjectDefinition::default(),
        Vec::new(),
    )
}

/// Creates a required scalar input port for testing required-connection validation.
fn required_input_port() -> Port {
    Port::new(
        port_key!("in_1").into(),
        "Input".into(),
        PortType::Input(SignalKind::Scalar),
        PortGuiMetadata::new(PortLocation::new(0, 10)),
        true,
    )
}

/// Returns canonical global settings with `g_stop_time` overridden to `expression`.
fn globals_with_stop_time(expression: &str) -> GlobalObjectFrozen {
    let mut globals = default_model_global_settings().thaw();
    globals
        .edit_item("g_stop_time", |item| {
            item.get_mut_number_with_units().unwrap().set(expression);
            Ok(())
        })
        .unwrap();
    globals.freeze()
}

/// Creates a model snapshot with the provided definitions, globals, and child instances.
fn make_model(
    parameters: ParameterObjectDefinition,
    variables: VariableObjectDefinition,
    globals: &GlobalObjectFrozen,
    components: Vec<ComponentInstance>,
) -> Model {
    Model::new(
        metadata("Example Model"),
        Vec::new(),
        Vec::new(),
        globals,
        components,
        Vec::new(),
        translations(),
        parameters,
        variables,
        ConstraintObjectDefinition::default(),
    )
}

/// Creates a component snapshot with the provided dimensions, definitions, and child instances.
fn make_component(
    dimension: Dimension,
    parameters: ParameterObjectDefinition,
    variables: VariableObjectDefinition,
    components: Vec<ComponentInstance>,
) -> Component {
    Component::new(
        metadata("Example Component"),
        ComponentSource::File {
            path: "example.hxc".into(),
        },
        GuiMetadata::new(dimension, Icon::File("example.svg".into())),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        components,
        Vec::new(),
        Vec::new(),
        translations(),
        parameters,
        variables,
        ConstraintObjectDefinition::default(),
    )
}

#[test]
fn model_file_modes_separate_and_combine_diagnostics() {
    let parameters = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_input"),
            NumberDefinition::new_with_default("Input", "2.0"),
        )
        .finish();
    let variables = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_output"),
            NumberDefinition::new_with_default("Output", "p_input * 2.0"),
        )
        .finish();
    let globals = globals_with_stop_time("v_output + 1.0");
    let valid_child = child_instance(
        component_key!("valid"),
        Position::new(50, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_scale"),
                NumberDefinition::new_with_default("Scale", "g_stop_time + v_output + p_input"),
            )
            .finish(),
        VariableObjectDefinition::default(),
    );

    let valid_file = ModelFile::from(&make_model(
        parameters.clone(),
        variables.clone(),
        &globals,
        vec![valid_child.clone()],
    ));
    for mode in ALL_MODES {
        assert!(validate_model_file(&valid_file, mode).is_empty());
    }

    let failing_child = |id| {
        child_instance(
            id,
            Position::new(0, 0),
            Vec::new(),
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_scale"),
                    NumberDefinition::new_with_default("Scale", "g_stop_time / 0.0"),
                )
                .finish(),
            VariableObjectDefinition::default(),
        )
    };
    let failing_file = ModelFile::from(&make_model(
        parameters,
        variables,
        &globals,
        vec![
            valid_child,
            failing_child(component_key!("first")),
            failing_child(component_key!("second")),
        ],
    ));

    let save = validate_model_file(&failing_file, FileValidationMode::Save);
    assert!(save.has_errors());
    assert!(
        save.iter()
            .all(|message| message.translate_data().message_key() == "files_canvas_overlap")
    );

    let structure = validate_model_file(&failing_file, FileValidationMode::Structure);
    assert!(structure.has_errors());
    assert!(
        structure
            .iter()
            .all(|message| message.translate_data().message_key() == "files_canvas_overlap")
    );

    let expressions = validate_model_file(&failing_file, FileValidationMode::Expression);
    assert!(expressions.has_errors());
    assert!(
        expressions
            .iter()
            .all(|message| message.category() == MessageCategory::ExpressionEvaluation)
    );
    let expression_instances: Vec<_> = expressions
        .iter()
        .map(|message| message.object_path().unwrap().object_key().as_str())
        .collect();
    assert_eq!(expression_instances, ["first", "second"]);

    let full = validate_model_file(&failing_file, FileValidationMode::Full);
    assert!(full.has_errors());
    assert!(
        full.iter()
            .any(|message| message.translate_data().message_key() == "files_canvas_overlap")
    );
    let full_instances: Vec<_> = full
        .iter()
        .filter(|message| message.category() == MessageCategory::ExpressionEvaluation)
        .map(|message| message.object_path().unwrap().object_key().as_str())
        .collect();
    assert_eq!(full_instances, ["first", "second"]);
}

#[test]
fn model_file_save_mode_allows_unconnected_required_ports_and_skips_expressions() {
    let instance = child_instance(
        component_key!("first"),
        Position::new(0, 0),
        vec![required_input_port()],
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_bad"),
                NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
            )
            .finish(),
        VariableObjectDefinition::default(),
    );
    let file = ModelFile::from(&make_model(
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        default_model_global_settings(),
        vec![instance],
    ));

    assert!(validate_model_file(&file, FileValidationMode::Save).is_empty());

    let structure = validate_model_file(&file, FileValidationMode::Structure);
    assert!(structure.has_errors());
    assert!(
        structure
            .iter()
            .all(|message| message.category() != MessageCategory::ExpressionEvaluation)
    );

    let expression = validate_model_file(&file, FileValidationMode::Expression);
    assert!(expression.has_errors());
    assert!(
        expression
            .iter()
            .all(|message| message.category() == MessageCategory::ExpressionEvaluation)
    );

    let full = validate_model_file(&file, FileValidationMode::Full);
    assert!(full.has_errors());
    let mut expected = structure;
    expected.extend(expression);
    assert_eq!(full, expected);
}

#[test]
fn model_file_evaluates_child_local_variables_and_stops_after_document_global_error() {
    let child_with_bad_variable = child_instance(
        component_key!("first"),
        Position::new(0, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_divisor"),
                NumberDefinition::new_with_default("Divisor", "0.0"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_inverse"),
                NumberDefinition::new_with_default("Inverse", "1.0 / p_divisor"),
            )
            .finish(),
    );
    let local_var_file = ModelFile::from(&make_model(
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        default_model_global_settings(),
        vec![child_with_bad_variable.clone()],
    ));

    let diagnostics = validate_model_file(&local_var_file, FileValidationMode::Expression);
    assert!(diagnostics.has_errors());
    assert_eq!(diagnostics.len(), 1);
    let message = diagnostics.first().unwrap();
    assert_eq!(
        message.translate_data().message_key(),
        "expression_engine_evaluation_division_by_zero"
    );
    assert_eq!(
        message.object_path().unwrap().object_key().as_str(),
        "first"
    );

    let failing_global_file = ModelFile::from(&make_model(
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        &globals_with_stop_time("1.0 / 0.0"),
        vec![child_with_bad_variable],
    ));

    let global_diagnostics =
        validate_model_file(&failing_global_file, FileValidationMode::Expression);
    assert!(global_diagnostics.has_errors());
    assert_eq!(global_diagnostics.len(), 1);
    assert_eq!(
        global_diagnostics
            .first()
            .unwrap()
            .translate_data()
            .message_key(),
        "expression_engine_evaluation_division_by_zero"
    );
    assert!(
        global_diagnostics
            .iter()
            .all(|diagnostic| diagnostic.object_path().is_none())
    );
}

#[test]
fn component_file_modes_separate_and_combine_diagnostics() {
    let parameters = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_input"),
            NumberDefinition::new_with_default("Input", "2.0"),
        )
        .finish();
    let valid_variables = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_output"),
            NumberDefinition::new_with_default("Output", "p_input * 2.0"),
        )
        .finish();
    let valid_child = child_instance(
        component_key!("valid"),
        Position::new(0, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_child"),
                NumberDefinition::new_with_default("Child", "v_output + p_input"),
            )
            .finish(),
        VariableObjectDefinition::default(),
    );

    let valid_file = ComponentFile::try_from(&make_component(
        Dimension::new(20, 20),
        parameters.clone(),
        valid_variables,
        vec![valid_child],
    ))
    .unwrap();
    for mode in ALL_MODES {
        assert!(validate_component_file(&valid_file, mode).is_empty());
    }

    let failing_file = ComponentFile::try_from(&make_component(
        Dimension::new(1, 1),
        parameters,
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_output"),
                NumberDefinition::new_with_default("Output", "p_input / 0.0"),
            )
            .finish(),
        vec![child_instance(
            component_key!("required_child"),
            Position::new(0, 0),
            vec![required_input_port()],
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
        )],
    ))
    .unwrap();

    let save = validate_component_file(&failing_file, FileValidationMode::Save);
    assert!(save.has_errors());
    assert!(save.iter().all(|message| {
        message.translate_data().message_key() == "files_component_dimensions_too_small"
    }));

    let structure = validate_component_file(&failing_file, FileValidationMode::Structure);
    assert!(structure.has_errors());
    assert!(structure.len() > save.len());
    assert!(
        structure
            .iter()
            .all(|message| message.category() != MessageCategory::ExpressionEvaluation)
    );

    let expression = validate_component_file(&failing_file, FileValidationMode::Expression);
    assert!(expression.has_errors());
    assert!(expression.iter().all(|message| {
        message.translate_data().message_key() == "expression_engine_evaluation_division_by_zero"
    }));

    let full = validate_component_file(&failing_file, FileValidationMode::Full);
    assert!(full.has_errors());
    let mut expected = structure;
    expected.extend(expression);
    assert_eq!(full, expected);
    assert!(full.iter().any(|message| {
        message.translate_data().message_key() == "files_component_dimensions_too_small"
    }));
    assert!(full.iter().any(|message| {
        message.translate_data().message_key() == "expression_engine_evaluation_division_by_zero"
    }));
}

#[test]
fn component_file_reports_each_failing_child_parameter_and_variable() {
    let first = child_instance(
        component_key!("first"),
        Position::new(0, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_bad"),
                NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_skipped"),
                NumberDefinition::new_with_default("Skipped", "1.0 / 0.0"),
            )
            .finish(),
    );
    let second = child_instance(
        component_key!("second"),
        Position::new(40, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_divisor"),
                NumberDefinition::new_with_default("Divisor", "0.0"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_inverse"),
                NumberDefinition::new_with_default("Inverse", "1.0 / p_divisor"),
            )
            .finish(),
    );
    let file = ComponentFile::try_from(&make_component(
        Dimension::new(20, 20),
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        vec![first, second],
    ))
    .unwrap();

    let diagnostics = validate_component_file(&file, FileValidationMode::Expression);
    assert!(diagnostics.has_errors());
    let failing_instances: Vec<_> = diagnostics
        .iter()
        .map(|message| message.object_path().unwrap().object_key().as_str())
        .collect();
    assert_eq!(failing_instances, ["first", "second"]);
}

#[test]
fn file_and_snapshot_validation_match_across_all_modes() {
    let model = make_model(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_input"),
                NumberDefinition::new_with_default("Input", "2.0"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_output"),
                NumberDefinition::new_with_default("Output", "p_input * 2.0"),
            )
            .finish(),
        &globals_with_stop_time("v_output + 1.0"),
        vec![
            child_instance(
                component_key!("first"),
                Position::new(0, 0),
                vec![required_input_port()],
                ParameterObjectDefinition::builder()
                    .with(
                        parameter_key!("p_bad"),
                        NumberDefinition::new_with_default("Bad", "g_stop_time / 0.0"),
                    )
                    .finish(),
                VariableObjectDefinition::default(),
            ),
            child_instance(
                component_key!("second"),
                Position::new(0, 0),
                Vec::new(),
                ParameterObjectDefinition::default(),
                VariableObjectDefinition::default(),
            ),
        ],
    );
    let model_file = ModelFile::from(&model);
    for mode in ALL_MODES {
        assert_eq!(
            validate_model_file(&model_file, mode),
            validate_model_snapshot(&model, mode),
            "model validation mismatch for {mode:?}"
        );
    }

    let component = make_component(
        Dimension::new(1, 1),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_input"),
                NumberDefinition::new_with_default("Input", "2.0"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_output"),
                NumberDefinition::new_with_default("Output", "p_input / 0.0"),
            )
            .finish(),
        vec![child_instance(
            component_key!("required_child"),
            Position::new(0, 0),
            vec![required_input_port()],
            ParameterObjectDefinition::default(),
            VariableObjectDefinition::default(),
        )],
    );
    let component_file = ComponentFile::try_from(&component).unwrap();
    for mode in ALL_MODES {
        assert_eq!(
            validate_component_file(&component_file, mode),
            validate_component_snapshot(&component, mode),
            "component validation mismatch for {mode:?}"
        );
    }
}

#[test]
fn component_validation_uses_canonical_model_global_settings_without_a_model() {
    let component = make_component(
        Dimension::new(20, 20),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_window"),
                NumberDefinition::new_with_default("Window", "g_stop_time - g_start_time"),
            )
            .finish(),
        VariableObjectDefinition::builder()
            .with(
                variable_key!("v_steps"),
                NumberDefinition::new_with_default("Steps", "p_window / g_time_step"),
            )
            .finish(),
        vec![child_instance(
            component_key!("child"),
            Position::new(0, 0),
            Vec::new(),
            ParameterObjectDefinition::builder()
                .with(
                    parameter_key!("p_child"),
                    NumberDefinition::new_with_default("Child", "v_steps * g_time_step"),
                )
                .finish(),
            VariableObjectDefinition::default(),
        )],
    );
    let component_file = ComponentFile::try_from(&component).unwrap();

    for mode in ALL_MODES {
        assert!(validate_component_file(&component_file, mode).is_empty());
        assert!(validate_component_snapshot(&component, mode).is_empty());
    }
}

#[test]
fn document_constraints_are_checked_during_expression_validation() {
    use hrafnix_datastore::definition::ConstraintDefinition;

    let base = Model::empty(Metadata::new(
        "Constrained".into(),
        "".into(),
        "".into(),
        MinimumVersion::new(0, 1),
    ));
    let parameters = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_min"),
            NumberDefinition::new_with_default("Min", "10.0"),
        )
        .with(
            parameter_key!("p_max"),
            NumberDefinition::new_with_default("Max", "5.0"),
        )
        .finish();
    let constraints = ConstraintObjectDefinition::builder()
        .with(ConstraintDefinition::new(
            "p_min <= p_max",
            "min_exceeds_max",
        ))
        .finish();
    let model = Model::new(
        base.metadata().clone(),
        Vec::new(),
        Vec::new(),
        base.global_settings(),
        Vec::new(),
        Vec::new(),
        base.translations().clone(),
        parameters,
        VariableObjectDefinition::builder().finish(),
        constraints,
    );

    let errors = validate_model_snapshot(&model, FileValidationMode::Expression);
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "expression_engine_evaluation_constraint_failed"
    );
    assert_eq!(
        error.translate_data().message_params()["message"],
        "min_exceeds_max"
    );
    assert_eq!(
        error.item_path().map(ToString::to_string),
        Some("constraints/0".to_owned())
    );
}

#[test]
fn child_builtin_constraints_are_checked_during_expression_validation() {
    use hrafnix_built_in_registry::registry;
    use hrafnix_datastore::editable::ItemEditable;
    use hrafnix_keys::builtin_component_key;

    let key = builtin_component_key!("signal", "second_order_transfer_function", 1);
    let definition = registry::get(&key.into()).unwrap();
    let mut parameters =
        ParameterObjectFrozen::new(definition.parameters().into_definition()).thaw();
    for coef in ["p_b_2", "p_b_1", "p_b_0"] {
        parameters
            .edit_item(coef, |item| {
                let ItemEditable::Number(number) = item else {
                    panic!("expected number parameter");
                };
                number.set("0.0");
                Ok(())
            })
            .unwrap();
    }
    let instance = ComponentInstance::new(
        component_key!("tf").into(),
        ComponentSource::Builtin { key: key.into() },
        Metadata::new(
            definition.display_name().into(),
            definition.description().into(),
            "".into(),
            definition.minimum_version(),
        ),
        Position::new(0, 0),
        Rotation::Degrees0,
        GuiMetadata::new(Dimension::new(32, 32), Icon::Builtin),
        Vec::new(),
        parameters.freeze(),
        definition.variables().into_definition(),
        definition.constraint_definition().into_owned(),
        Vec::new(),
    );
    let base = Model::empty(Metadata::new(
        "WithBuiltin".into(),
        "".into(),
        "".into(),
        MinimumVersion::new(0, 1),
    ));
    let model = Model::new(
        base.metadata().clone(),
        Vec::new(),
        Vec::new(),
        base.global_settings(),
        vec![instance],
        Vec::new(),
        base.translations().clone(),
        ParameterObjectDefinition::builder().finish(),
        VariableObjectDefinition::builder().finish(),
        ConstraintObjectDefinition::builder().finish(),
    );

    let errors = validate_model_snapshot(&model, FileValidationMode::Expression);
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "built_in_registry_transfer_function_zero_denominator"
    );
    assert_eq!(error.category(), MessageCategory::Constraint);
    assert_eq!(
        error.object_path().map(ToString::to_string),
        Some("tf".to_owned())
    );
}

#[test]
fn unregistered_builtin_constraint_messages_are_reported_as_text() {
    use hrafnix_datastore::definition::ConstraintDefinition;
    use hrafnix_keys::builtin_component_key;

    let instance = ComponentInstance::new(
        component_key!("missing").into(),
        ComponentSource::Builtin {
            key: builtin_component_key!("unregistered", "missing", 1).into(),
        },
        metadata("Missing"),
        Position::new(0, 0),
        Rotation::Degrees0,
        GuiMetadata::new(Dimension::new(32, 32), Icon::Builtin),
        Vec::new(),
        ParameterObjectFrozen::new(ParameterObjectDefinition::default()),
        VariableObjectDefinition::default(),
        ConstraintObjectDefinition::builder()
            .with(ConstraintDefinition::new(
                "1.0 > 2.0",
                "built_in_registry_lower_limit_exceeds_upper_limit",
            ))
            .finish(),
        Vec::new(),
    );
    let model = make_model(
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        default_model_global_settings(),
        vec![instance],
    );

    let errors = validate_model_snapshot(&model, FileValidationMode::Expression);
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "expression_engine_evaluation_constraint_failed"
    );
    assert_eq!(
        error.translate_data().message_params()["message"],
        "built_in_registry_lower_limit_exceeds_upper_limit"
    );
    assert_eq!(
        error.object_path().map(ToString::to_string),
        Some("missing".to_owned())
    );
}

#[test]
fn model_document_constraints_can_reference_model_global_settings() {
    use hrafnix_datastore::definition::ConstraintDefinition;

    let base = Model::empty(Metadata::new(
        "GlobalConstrained".into(),
        "".into(),
        "".into(),
        MinimumVersion::new(0, 1),
    ));
    let parameters = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_period"),
            NumberWithUnitsDefinition::new_with_default("Period", "20.0", UnitId::Time_Second),
        )
        .finish();
    let constraints = ConstraintObjectDefinition::builder()
        .with(ConstraintDefinition::new(
            "p_period <= g_stop_time",
            "Period must not exceed simulation stop time.",
        ))
        .finish();
    let model = Model::new(
        base.metadata().clone(),
        Vec::new(),
        Vec::new(),
        base.global_settings(),
        Vec::new(),
        Vec::new(),
        base.translations().clone(),
        parameters,
        VariableObjectDefinition::builder().finish(),
        constraints,
    );

    let errors = validate_model_snapshot(&model, FileValidationMode::Expression);
    assert_eq!(errors.len(), 1);
    let error = errors.first().unwrap();
    assert_eq!(
        error.translate_data().message_key().as_str(),
        "expression_engine_evaluation_constraint_failed"
    );
    assert_eq!(
        error.translate_data().message_params()["message"],
        "Period must not exceed simulation stop time."
    );
}

#[test]
fn model_global_settings_constraints_are_checked_during_expression_validation() {
    use hrafnix_datastore::editable::ItemEditable;

    let mut globals = default_model_global_settings().thaw();
    globals
        .edit_item("g_start_time", |item| {
            let ItemEditable::NumberWithUnits(number) = item else {
                panic!("expected number with units");
            };
            number.set("5.0");
            Ok(())
        })
        .unwrap();
    globals
        .edit_item("g_stop_time", |item| {
            let ItemEditable::NumberWithUnits(number) = item else {
                panic!("expected number with units");
            };
            number.set("5.0");
            Ok(())
        })
        .unwrap();
    let model = make_model(
        ParameterObjectDefinition::default(),
        VariableObjectDefinition::default(),
        &globals.freeze(),
        Vec::new(),
    );
    let model_file = ModelFile::from(&model);

    let snapshot_errors = validate_model_snapshot(&model, FileValidationMode::Expression);
    let file_errors = validate_model_file(&model_file, FileValidationMode::Expression);
    assert_eq!(snapshot_errors, file_errors);
    let keys: Vec<_> = snapshot_errors
        .iter()
        .map(|msg| msg.translate_data().message_key().as_str())
        .collect();
    assert_eq!(
        keys,
        vec![
            "model_settings_start_time_not_before_stop_time",
            "model_settings_time_step_exceeds_duration",
        ]
    );
    let item_paths: Vec<_> = snapshot_errors
        .iter()
        .map(|msg| msg.item_path().map(ToString::to_string))
        .collect();
    assert_eq!(
        item_paths,
        vec![
            Some("global_settings/constraints/0".to_owned()),
            Some("global_settings/constraints/1".to_owned()),
        ]
    );
}

#[test]
fn model_validation_surfaces_warnings_without_errors_or_skipping_children() {
    let parameters = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_meters"),
            NumberWithUnitsDefinition::new_with_default(
                "Meters",
                "0.35000000000000003",
                UnitId::Length_Meter,
            ),
        )
        .finish();
    let variables = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_length"),
            NumberWithUnitsDefinition::new_with_constraint_and_default(
                "Length",
                NumberConstraint::min(0.35, false),
                "p_meters",
                UnitId::Length_Centimeter,
            ),
        )
        .finish();
    let child = child_instance(
        component_key!("child"),
        Position::new(0, 0),
        Vec::new(),
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_child"),
                NumberWithUnitsDefinition::new_with_default(
                    "Child",
                    "v_length",
                    UnitId::Length_Centimeter,
                ),
            )
            .finish(),
        VariableObjectDefinition::default(),
    );
    let model = make_model(
        parameters,
        variables,
        default_model_global_settings(),
        vec![child],
    );
    let file = ModelFile::from(&model);

    let diagnostics = validate_model_file(&file, FileValidationMode::Full);
    assert!(!diagnostics.has_errors(), "{diagnostics:?}");
    assert_eq!(diagnostics.len(), 1);
    let warning = diagnostics.first().unwrap();
    assert_eq!(warning.level(), MessageLevel::Warning);
    assert_eq!(
        warning.translate_data().message_key(),
        "expression_engine_evaluation_unit_conversion_constraint_adjusted"
    );
    assert_eq!(
        validate_model_snapshot(&model, FileValidationMode::Full),
        diagnostics
    );
}
