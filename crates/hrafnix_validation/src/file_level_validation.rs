use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::constant::{Component, ComponentInstance, Model};
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, GlobalObjectInputData, ParameterObjectComputedData, ParameterObjectInputData,
    VariableObjectComputedData, VariableObjectInputData,
};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::component_instance::ComponentInstance as FileComponentInstance;
use hrafnix_files::data::model::ModelFile;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;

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
/// # Errors
///
/// Returns the diagnostics collected by the selected checks.
pub fn validate_model_file(
    file: &ModelFile,
    mode: FileValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return file.validate_for_write(),
        FileValidationMode::Structure => return file.validate(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => file.validate().err().unwrap_or_default(),
    };
    verify_file_expressions(
        file.parameter_definition(),
        file.variable_definition(),
        Some(file.global_settings()),
        file.components(),
        &mut diagnostics,
    );
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

/// Runs the requested checks on a loaded component file without converting it back to a snapshot.
///
/// # Errors
///
/// Returns the diagnostics collected by the selected checks.
pub fn validate_component_file(
    file: &ComponentFile,
    mode: FileValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return file.validate_for_write(),
        FileValidationMode::Structure => return file.validate(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => file.validate().err().unwrap_or_default(),
    };
    verify_file_expressions(
        file.parameter_definition(),
        file.variable_definition(),
        None,
        file.components(),
        &mut diagnostics,
    );
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

/// Runs the requested checks on a model snapshot.
///
/// # Errors
///
/// Returns the diagnostics collected by the selected checks.
pub fn validate_model_snapshot(
    snapshot: &Model,
    mode: FileValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return ModelFile::from(snapshot).validate_for_write(),
        FileValidationMode::Structure => return ModelFile::from(snapshot).validate(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => ModelFile::from(snapshot)
            .validate()
            .err()
            .unwrap_or_default(),
    };
    verify_snapshot_expressions(
        snapshot.parameter_definition(),
        snapshot.variable_definition(),
        Some(snapshot.global_settings()),
        snapshot.components(),
        &mut diagnostics,
    );
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

/// Runs the requested checks on a component snapshot.
///
/// # Errors
///
/// Returns the diagnostics collected by the selected checks.
pub fn validate_component_snapshot(
    snapshot: &Component,
    mode: FileValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        FileValidationMode::Save => return ComponentFile::try_from(snapshot)?.validate_for_write(),
        FileValidationMode::Structure => return ComponentFile::try_from(snapshot)?.validate(),
        FileValidationMode::Expression => MessageCollector::default(),
        FileValidationMode::Full => ComponentFile::try_from(snapshot)
            .map_err(MessageCollector::from)
            .and_then(|file| file.validate())
            .err()
            .unwrap_or_default(),
    };
    verify_snapshot_expressions(
        snapshot.parameter_definition(),
        snapshot.variable_definition(),
        None,
        snapshot.components(),
        &mut diagnostics,
    );
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}

/// Evaluates document defaults and immediate file-backed instance inputs in dependency order.
fn verify_file_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    global_settings: Option<&GlobalObjectFrozen>,
    components: &[FileComponentInstance],
    diagnostics: &mut MessageCollector,
) {
    let Some((engine, parameters, variables)) = verify_document_expressions(
        parameter_definition,
        variable_definition,
        global_settings,
        diagnostics,
    ) else {
        return;
    };

    for component in components {
        verify_child_expressions(
            &engine,
            &parameters,
            &variables,
            component.id().as_str(),
            component.parameters(),
            component.variables(),
            diagnostics,
        );
    }
}

/// Evaluates document defaults and immediate snapshot instance inputs in dependency order.
fn verify_snapshot_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    global_settings: Option<&GlobalObjectFrozen>,
    components: &[ComponentInstance],
    diagnostics: &mut MessageCollector,
) {
    let Some((engine, parameters, variables)) = verify_document_expressions(
        parameter_definition,
        variable_definition,
        global_settings,
        diagnostics,
    ) else {
        return;
    };

    for component in components {
        verify_child_expressions(
            &engine,
            &parameters,
            &variables,
            component.id().as_str(),
            component.parameters(),
            component.variables(),
            diagnostics,
        );
    }
}

/// Evaluates document parameters, variables, and optional model globals in dependency order.
fn verify_document_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    global_settings: Option<&GlobalObjectFrozen>,
    diagnostics: &mut MessageCollector,
) -> Option<(
    ExpressionEngine,
    ParameterObjectComputedData,
    VariableObjectComputedData,
)> {
    let mut engine = ExpressionEngine::new();
    let parameters =
        ParameterObjectInputData::new(&ParameterObjectFrozen::new(parameter_definition.clone()));
    let parameters = match engine.evaluate_parameters(&parameters) {
        Ok(computed) => computed,
        Err(errors) => {
            diagnostics.extend(errors);
            return None;
        }
    };
    let variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(variable_definition.clone()));
    let variables = match engine.evaluate_variables(&parameters, &variables) {
        Ok(computed) => computed,
        Err(errors) => {
            diagnostics.extend(errors);
            return None;
        }
    };
    if let Some(settings) = global_settings
        && let Err(errors) = engine.extend_globals(
            &parameters,
            &variables,
            &GlobalObjectInputData::new(settings),
        )
    {
        diagnostics.extend(errors);
        return None;
    }
    Some((engine, parameters, variables))
}

/// Evaluates one child instance's parameters and variables against the parent document context.
fn verify_child_expressions(
    engine: &ExpressionEngine,
    parameters: &ParameterObjectComputedData,
    variables: &VariableObjectComputedData,
    id: &str,
    component_parameters: &ParameterObjectFrozen,
    component_variables: &VariableObjectDefinition,
    diagnostics: &mut MessageCollector,
) {
    let object_path = Path::new(id);
    let inputs = ParameterObjectInputData::new(component_parameters);
    let child_parameters = match engine.evaluate_child_parameters(parameters, variables, &inputs) {
        Ok(computed) => computed,
        Err(errors) => {
            diagnostics.extend_with_object_path_prefix(&object_path, errors);
            return;
        }
    };
    let child_variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(component_variables.clone()));
    if !child_variables.data().is_empty()
        && let Err(errors) = engine.evaluate_variables(&child_parameters, &child_variables)
    {
        diagnostics.extend_with_object_path_prefix(&object_path, errors);
    }
}
