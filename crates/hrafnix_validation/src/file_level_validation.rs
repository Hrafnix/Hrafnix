use crate::expression_validation::{
    verify_child_expressions, verify_component_document_expressions,
    verify_model_document_expressions,
};
use hrafnix_domain::constant::{Component, ComponentInstance, Model};
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, ParameterObjectComputedData, VariableObjectComputedData,
};
use hrafnix_files::data::component::ComponentFile;
use hrafnix_files::data::component_instance::ComponentInstance as FileComponentInstance;
use hrafnix_files::data::model::ModelFile;
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_model_settings::default_model_global_settings;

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
        let object_path = Path::new(component.id().as_str());
        verify_child_expressions(
            engine,
            parameters,
            variables,
            &object_path,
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
        let object_path = Path::new(component.id().as_str());
        verify_child_expressions(
            engine,
            parameters,
            variables,
            &object_path,
            component.source(),
            component.parameters(),
            component.variables(),
            component.constraints(),
            diagnostics,
        );
    }
}
