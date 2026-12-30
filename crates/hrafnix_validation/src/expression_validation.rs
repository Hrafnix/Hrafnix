use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::source::ComponentSource;
use hrafnix_expression_engine::prelude::{
    ConstraintMessages, ExpressionEngine, GlobalObjectInputData, ParameterObjectComputedData,
    ParameterObjectInputData, VariableObjectComputedData, VariableObjectInputData,
};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_model_settings::model_global_settings_constraints;

/// Evaluates model parameters, variables, global settings, and declarative constraints in dependency order.
///
/// Returns `None` if parameter, variable, or global-setting evaluation produces errors;
/// constraint diagnostics are appended to `diagnostics` without suppressing the returned state.
#[must_use]
pub fn verify_model_document_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    constraint_definition: &ConstraintObjectDefinition,
    global_settings: &GlobalObjectFrozen,
    diagnostics: &mut MessageCollector,
) -> Option<(
    ExpressionEngine,
    ParameterObjectComputedData,
    VariableObjectComputedData,
)> {
    let default_parameters = ParameterObjectFrozen::new(parameter_definition.clone());
    verify_model_document_expressions_with_parameters(
        &default_parameters,
        variable_definition,
        constraint_definition,
        global_settings,
        diagnostics,
    )
}

/// Evaluates explicit model parameter values, variables, global settings, and declarative
/// constraints in dependency order.
///
/// Returns `None` if parameter, variable, or global-setting evaluation produces errors;
/// constraint diagnostics are appended to `diagnostics` without suppressing the returned state.
#[must_use]
pub fn verify_model_document_expressions_with_parameters(
    parameters: &ParameterObjectFrozen,
    variable_definition: &VariableObjectDefinition,
    constraint_definition: &ConstraintObjectDefinition,
    global_settings: &GlobalObjectFrozen,
    diagnostics: &mut MessageCollector,
) -> Option<(
    ExpressionEngine,
    ParameterObjectComputedData,
    VariableObjectComputedData,
)> {
    let mut engine = ExpressionEngine::new();
    let (parameters, variables) = evaluate_document_parameters_and_variables_frozen(
        &engine,
        parameters,
        variable_definition,
        diagnostics,
    )?;
    let messages = engine.extend_globals(
        &parameters,
        &variables,
        &GlobalObjectInputData::new(global_settings),
    );
    if extend_messages(diagnostics, messages) {
        return None;
    }
    diagnostics.extend(engine.evaluate_global_constraints(
        model_global_settings_constraints(),
        ConstraintMessages::TranslationKeys,
        &Path::new("global_settings").with_segment("constraints"),
    ));
    diagnostics.extend(engine.evaluate_constraints(
        &parameters,
        &variables,
        constraint_definition,
        ConstraintMessages::Text,
        &Path::new("constraints"),
    ));
    Some((engine, parameters, variables))
}

/// Evaluates model global settings, then component parameters, variables, and declarative constraints.
///
/// Returns `None` if global-setting, parameter, or variable evaluation produces errors;
/// constraint diagnostics are appended to `diagnostics` without suppressing the returned state.
#[must_use]
pub(crate) fn verify_component_document_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    constraint_definition: &ConstraintObjectDefinition,
    global_settings: &GlobalObjectFrozen,
    diagnostics: &mut MessageCollector,
) -> Option<(
    ExpressionEngine,
    ParameterObjectComputedData,
    VariableObjectComputedData,
)> {
    let mut engine = ExpressionEngine::new();
    let messages = engine.evaluate_globals(&GlobalObjectInputData::new(global_settings));
    if extend_messages(diagnostics, messages) {
        return None;
    }
    let (parameters, variables) = evaluate_document_parameters_and_variables(
        &engine,
        parameter_definition,
        variable_definition,
        diagnostics,
    )?;
    diagnostics.extend(engine.evaluate_constraints(
        &parameters,
        &variables,
        constraint_definition,
        ConstraintMessages::Text,
        &Path::new("constraints"),
    ));
    Some((engine, parameters, variables))
}

/// Evaluates a document's parameter defaults and variable defaults in dependency order.
///
/// Returns `None` if either parameter or variable evaluation produces errors.
#[must_use]
fn evaluate_document_parameters_and_variables(
    engine: &ExpressionEngine,
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    diagnostics: &mut MessageCollector,
) -> Option<(ParameterObjectComputedData, VariableObjectComputedData)> {
    let frozen = ParameterObjectFrozen::new(parameter_definition.clone());
    evaluate_document_parameters_and_variables_frozen(
        engine,
        &frozen,
        variable_definition,
        diagnostics,
    )
}

/// Evaluates an explicit frozen parameter object and variable definition in dependency order.
#[must_use]
fn evaluate_document_parameters_and_variables_frozen(
    engine: &ExpressionEngine,
    parameters_frozen: &ParameterObjectFrozen,
    variable_definition: &VariableObjectDefinition,
    diagnostics: &mut MessageCollector,
) -> Option<(ParameterObjectComputedData, VariableObjectComputedData)> {
    let parameters = ParameterObjectInputData::new(parameters_frozen);
    let (parameters, messages) = engine.evaluate_parameters(&parameters);
    if extend_messages(diagnostics, messages) {
        return None;
    }
    let variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(variable_definition.clone()));
    let (variables, messages) = engine.evaluate_variables(&parameters, &variables);
    if extend_messages(diagnostics, messages) {
        return None;
    }
    Some((parameters, variables))
}

/// Evaluates one child instance's parameters, variables, and constraints against the parent document context.
///
/// All emitted diagnostics are prefixed with `object_path`. Returns `None` if parameter or
/// variable evaluation produces errors; constraint diagnostics are appended without suppressing
/// the returned computed values.
#[allow(clippy::too_many_arguments)]
pub fn verify_child_expressions(
    engine: &ExpressionEngine,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    object_path: &Path,
    component_source: &ComponentSource,
    component_parameters: &ParameterObjectFrozen,
    component_variables: &VariableObjectDefinition,
    component_constraints: &ConstraintObjectDefinition,
    diagnostics: &mut MessageCollector,
) -> Option<(ParameterObjectComputedData, VariableObjectComputedData)> {
    let inputs = ParameterObjectInputData::new(component_parameters);
    let (child_parameters, messages) =
        engine.evaluate_child_parameters(parameters, variables, &inputs);
    let has_errors = messages.has_errors();
    diagnostics.extend_with_object_path_prefix(object_path, messages);
    if has_errors {
        return None;
    }
    let child_variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(component_variables.clone()));
    let (child_variables, messages) =
        engine.evaluate_variables(&child_parameters, &child_variables);
    let has_errors = messages.has_errors();
    diagnostics.extend_with_object_path_prefix(object_path, messages);
    if has_errors {
        return None;
    }
    // Unregistered built-ins, often from newer releases, may carry translation keys unknown
    // to this catalog, so their saved messages are reported as text like file components.
    let messages = match component_source {
        ComponentSource::Builtin { key } => registry::get(key),
        ComponentSource::ExternalFile { .. } | ComponentSource::File { .. } => None,
    }
    .map_or_else(
        || {
            engine.evaluate_constraints(
                &child_parameters,
                &child_variables,
                component_constraints,
                ConstraintMessages::Text,
                &Path::new("constraints"),
            )
        },
        |definition| {
            definition.check_constraints_with_engine(engine, &child_parameters, &child_variables)
        },
    );
    diagnostics.extend_with_object_path_prefix(object_path, messages);
    Some((child_parameters, child_variables))
}

/// Adds all evaluation messages to `diagnostics` and returns whether any were errors.
fn extend_messages(diagnostics: &mut MessageCollector, messages: MessageCollector) -> bool {
    let has_errors = messages.has_errors();
    diagnostics.extend(messages);
    has_errors
}
