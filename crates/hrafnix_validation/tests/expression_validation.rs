//! Integration tests for reusable expression validation helpers.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use hrafnix_datastore::definition::{
    ConstraintDefinition, ConstraintObjectDefinition, NumberDefinition, ParameterObjectDefinition,
    VariableObjectDefinition,
};
use hrafnix_datastore::frozen::ParameterObjectFrozen;
use hrafnix_domain::source::ComponentSource;
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_keys::{parameter_key, variable_key};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_model_settings::default_model_global_settings;
use hrafnix_validation::expression_validation::{
    verify_child_expressions, verify_model_document_expressions,
};

fn parent_context() -> (
    ExpressionEngine,
    ParameterObjectComputedData,
    VariableObjectComputedData,
) {
    let params = ParameterObjectDefinition::builder()
        .with(
            parameter_key!("p_gain"),
            NumberDefinition::new_with_default("Gain", "3.0"),
        )
        .finish();
    let vars = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_double"),
            NumberDefinition::new_with_default("Double", "p_gain * 2.0"),
        )
        .finish();
    let mut diagnostics = MessageCollector::default();
    let context = verify_model_document_expressions(
        &params,
        &vars,
        &ConstraintObjectDefinition::default(),
        default_model_global_settings(),
        &mut diagnostics,
    )
    .expect("parent context should evaluate");
    assert!(diagnostics.is_empty());
    context
}

#[test]
fn verify_child_expressions_returns_computed_values_on_success_and_constraint_failure() {
    let (engine, parent_params, parent_vars) = parent_context();
    let child_params = ParameterObjectFrozen::new(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_scale"),
                NumberDefinition::new_with_default("Scale", "v_double + p_gain"),
            )
            .finish(),
    );
    let child_vars = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_result"),
            NumberDefinition::new_with_default("Result", "p_scale * 2.0"),
        )
        .finish();
    let source = ComponentSource::File {
        path: "child.hxc".into(),
    };
    let path = Path::new("child");

    let mut diagnostics = MessageCollector::default();
    let (computed_params, computed_vars) = verify_child_expressions(
        &engine,
        &parent_params,
        &parent_vars,
        &path,
        &source,
        &child_params,
        &child_vars,
        &ConstraintObjectDefinition::default(),
        &mut diagnostics,
    )
    .expect("valid child should return computed values");
    assert!(diagnostics.is_empty());
    assert!(computed_params.get("p_scale").is_some());
    assert!(computed_vars.get("v_result").is_some());

    let failing_constraints = ConstraintObjectDefinition::builder()
        .with(ConstraintDefinition::new(
            "v_result < 0.0",
            "result must be negative",
        ))
        .finish();
    let mut constraint_diagnostics = MessageCollector::default();
    let computed = verify_child_expressions(
        &engine,
        &parent_params,
        &parent_vars,
        &path,
        &source,
        &child_params,
        &child_vars,
        &failing_constraints,
        &mut constraint_diagnostics,
    );
    assert!(computed.is_some());
    assert!(constraint_diagnostics.has_errors());
}

#[test]
fn verify_child_expressions_returns_none_on_parameter_or_variable_error() {
    let (engine, parent_params, parent_vars) = parent_context();
    let source = ComponentSource::File {
        path: "child.hxc".into(),
    };
    let path = Path::new("child");

    let bad_params = ParameterObjectFrozen::new(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_bad"),
                NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
            )
            .finish(),
    );
    let mut param_diagnostics = MessageCollector::default();
    assert!(
        verify_child_expressions(
            &engine,
            &parent_params,
            &parent_vars,
            &path,
            &source,
            &bad_params,
            &VariableObjectDefinition::default(),
            &ConstraintObjectDefinition::default(),
            &mut param_diagnostics,
        )
        .is_none()
    );
    assert!(param_diagnostics.has_errors());

    let ok_params = ParameterObjectFrozen::new(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_zero"),
                NumberDefinition::new_with_default("Zero", "0.0"),
            )
            .finish(),
    );
    let bad_vars = VariableObjectDefinition::builder()
        .with(
            variable_key!("v_bad"),
            NumberDefinition::new_with_default("Bad", "1.0 / p_zero"),
        )
        .finish();
    let mut var_diagnostics = MessageCollector::default();
    assert!(
        verify_child_expressions(
            &engine,
            &parent_params,
            &parent_vars,
            &path,
            &source,
            &ok_params,
            &bad_vars,
            &ConstraintObjectDefinition::default(),
            &mut var_diagnostics,
        )
        .is_none()
    );
    assert!(var_diagnostics.has_errors());
}

#[test]
fn verify_child_expressions_prefixes_diagnostics_with_nested_object_path() {
    let (engine, parent_params, parent_vars) = parent_context();
    let bad_params = ParameterObjectFrozen::new(
        ParameterObjectDefinition::builder()
            .with(
                parameter_key!("p_bad"),
                NumberDefinition::new_with_default("Bad", "1.0 / 0.0"),
            )
            .finish(),
    );
    let source = ComponentSource::File {
        path: "leaf.hxc".into(),
    };
    let nested_path = Path::new("subsystem").with_segment("leaf");

    let mut diagnostics = MessageCollector::default();
    let result = verify_child_expressions(
        &engine,
        &parent_params,
        &parent_vars,
        &nested_path,
        &source,
        &bad_params,
        &VariableObjectDefinition::default(),
        &ConstraintObjectDefinition::default(),
        &mut diagnostics,
    );
    assert!(result.is_none());
    let first = diagnostics.first().expect("expected parameter error");
    let reported_path = first
        .object_path()
        .expect("expected object path on diagnostic")
        .to_string();
    assert!(
        reported_path.starts_with("subsystem/leaf"),
        "expected nested prefix on diagnostic path, got {reported_path}"
    );
}
