use hrafnix_built_in_registry::registry;
use hrafnix_datastore::definition::{
    ConstraintObjectDefinition, ParameterObjectDefinition, VariableObjectDefinition,
};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::constant::{Component, ComponentInstance, Model};
use hrafnix_domain::source::ComponentSource;
use hrafnix_expression_engine::prelude::{
    ConstraintMessages, ExpressionEngine, GlobalObjectInputData, ParameterObjectComputedData,
    ParameterObjectInputData, VariableObjectComputedData, VariableObjectInputData,
};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::component_instance::ComponentInstance as FileComponentInstance;
use hrafnix_files::data::model::ModelFile;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_model_settings::{default_model_global_settings, model_global_settings_constraints};

/// Selects which checks to run against a model or component snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileValidationMode {
    /// Checks save-time invariants, allowing missing required connections.
    Save,
    /// Checks semantic and canvas invariants, including required connections.
    Structure,
    /// Evaluates expressions without checking structure.
    Expression,
    /// Checks structure and evaluates expressions, reporting diagnostics from both.
    Full,
}

/// Runs the requested checks on a loaded model file without converting it back to a snapshot.
///
/// Returns every error and warning collected by the selected checks.
#[must_use]
pub fn validate_model_file(file: &ModelFile, mode: FileValidationMode) -> MessageCollector {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return file.validate_for_write().err().unwrap_or_default(),
        FileValidationMode::Structure => return file.validate().err().unwrap_or_default(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => file.validate().err().unwrap_or_default(),
    };
    if let Some((engine, parameters, variables)) = verify_model_document_expressions(
        file.parameter_definition(),
        file.variable_definition(),
        file.constraint_definition(),
        file.global_settings(),
        &mut diagnostics,
    ) {
        verify_file_children(
            &engine,
            &parameters,
            &variables,
            file.components(),
            &mut diagnostics,
        );
    }
    diagnostics
}

/// Runs the requested checks on a loaded component file without converting it back to a snapshot.
///
/// Returns every error and warning collected by the selected checks.
#[must_use]
pub fn validate_component_file(file: &ComponentFile, mode: FileValidationMode) -> MessageCollector {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return file.validate_for_write().err().unwrap_or_default(),
        FileValidationMode::Structure => return file.validate().err().unwrap_or_default(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => file.validate().err().unwrap_or_default(),
    };
    if let Some((engine, parameters, variables)) = verify_component_document_expressions(
        file.parameter_definition(),
        file.variable_definition(),
        file.constraint_definition(),
        default_model_global_settings(),
        &mut diagnostics,
    ) {
        verify_file_children(
            &engine,
            &parameters,
            &variables,
            file.components(),
            &mut diagnostics,
        );
    }
    diagnostics
}

/// Runs the requested checks on a model snapshot.
///
/// Returns every error and warning collected by the selected checks.
#[must_use]
pub fn validate_model_snapshot(snapshot: &Model, mode: FileValidationMode) -> MessageCollector {
    let mut diagnostics = match mode {
        FileValidationMode::Save => {
            return ModelFile::from(snapshot)
                .validate_for_write()
                .err()
                .unwrap_or_default();
        }
        FileValidationMode::Structure => {
            return ModelFile::from(snapshot)
                .validate()
                .err()
                .unwrap_or_default();
        }
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => ModelFile::from(snapshot)
            .validate()
            .err()
            .unwrap_or_default(),
    };
    if let Some((engine, parameters, variables)) = verify_model_document_expressions(
        snapshot.parameter_definition(),
        snapshot.variable_definition(),
        snapshot.constraint_definition(),
        snapshot.global_settings(),
        &mut diagnostics,
    ) {
        verify_snapshot_children(
            &engine,
            &parameters,
            &variables,
            snapshot.components(),
            &mut diagnostics,
        );
    }
    diagnostics
}

/// Runs the requested checks on a component snapshot.
///
/// Returns every error and warning collected by the selected checks.
#[must_use]
pub fn validate_component_snapshot(
    snapshot: &Component,
    mode: FileValidationMode,
) -> MessageCollector {
    let mut diagnostics = match mode {
        FileValidationMode::Save => {
            return ComponentFile::try_from(snapshot)
                .map_err(MessageCollector::from)
                .and_then(|file| file.validate_for_write())
                .err()
                .unwrap_or_default();
        }
        FileValidationMode::Structure => {
            return ComponentFile::try_from(snapshot)
                .map_err(MessageCollector::from)
                .and_then(|file| file.validate())
                .err()
                .unwrap_or_default();
        }
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => ComponentFile::try_from(snapshot)
            .map_err(MessageCollector::from)
            .and_then(|file| file.validate())
            .err()
            .unwrap_or_default(),
    };
    if let Some((engine, parameters, variables)) = verify_component_document_expressions(
        snapshot.parameter_definition(),
        snapshot.variable_definition(),
        snapshot.constraint_definition(),
        default_model_global_settings(),
        &mut diagnostics,
    ) {
        verify_snapshot_children(
            &engine,
            &parameters,
            &variables,
            snapshot.components(),
            &mut diagnostics,
        );
    }
    diagnostics
}

/// Evaluates immediate file-backed instance inputs against the parent document context.
fn verify_file_children(
    engine: &ExpressionEngine,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    components: &[FileComponentInstance],
    diagnostics: &mut MessageCollector,
) {
    for component in components {
        verify_child_expressions(
            engine,
            parameters,
            variables,
            component.id().as_str(),
            component.source(),
            component.parameters(),
            component.variables(),
            component.constraints(),
            diagnostics,
        );
    }
}

/// Evaluates immediate snapshot instance inputs against the parent document context.
fn verify_snapshot_children(
    engine: &ExpressionEngine,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    components: &[ComponentInstance],
    diagnostics: &mut MessageCollector,
) {
    for component in components {
        verify_child_expressions(
            engine,
            parameters,
            variables,
            component.id().as_str(),
            component.source(),
            component.parameters(),
            component.variables(),
            component.constraints(),
            diagnostics,
        );
    }
}

/// Evaluates model parameters, variables, global settings, and declarative constraints in dependency order.
fn verify_model_document_expressions(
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
    let (parameters, variables) = evaluate_document_parameters_and_variables(
        &engine,
        parameter_definition,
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

/// Evaluates default model global settings, then component parameters, variables, and declarative constraints.
fn verify_component_document_expressions(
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
fn evaluate_document_parameters_and_variables(
    engine: &ExpressionEngine,
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    diagnostics: &mut MessageCollector,
) -> Option<(ParameterObjectComputedData, VariableObjectComputedData)> {
    let parameters =
        ParameterObjectInputData::new(&ParameterObjectFrozen::new(parameter_definition.clone()));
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

/// Adds all evaluation messages to `diagnostics` and returns whether any were errors.
fn extend_messages(diagnostics: &mut MessageCollector, messages: MessageCollector) -> bool {
    let has_errors = messages.has_errors();
    diagnostics.extend(messages);
    has_errors
}

/// Evaluates one child instance's parameters, variables, and constraints against the parent document context.
#[allow(clippy::too_many_arguments)]
fn verify_child_expressions(
    engine: &ExpressionEngine,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    id: &str,
    component_source: &ComponentSource,
    component_parameters: &ParameterObjectFrozen,
    component_variables: &VariableObjectDefinition,
    component_constraints: &ConstraintObjectDefinition,
    diagnostics: &mut MessageCollector,
) {
    let object_path = Path::new(id);
    let inputs = ParameterObjectInputData::new(component_parameters);
    let (child_parameters, messages) =
        engine.evaluate_child_parameters(parameters, variables, &inputs);
    let has_errors = messages.has_errors();
    diagnostics.extend_with_object_path_prefix(&object_path, messages);
    if has_errors {
        return;
    }
    let child_variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(component_variables.clone()));
    let (child_variables, messages) =
        engine.evaluate_variables(&child_parameters, &child_variables);
    let has_errors = messages.has_errors();
    diagnostics.extend_with_object_path_prefix(&object_path, messages);
    if has_errors {
        return;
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
    diagnostics.extend_with_object_path_prefix(&object_path, messages);
}
