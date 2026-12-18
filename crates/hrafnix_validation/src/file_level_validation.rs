use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::constant::{Component, ComponentInstance, Model};
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, GlobalObjectInputData, ParameterObjectInputData, VariableObjectInputData,
};
use hrafnix_files::data::component::ComponentFile;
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

/// Runs the requested checks on a model snapshot.
///
/// # Errors
///
/// Returns the diagnostics collected by the selected checks.
pub fn validate_model_file(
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
    verify_expressions(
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
pub fn validate_component_file(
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
    verify_expressions(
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

/// Evaluates document defaults and immediate instance inputs in dependency order.
fn verify_expressions(
    parameter_definition: &ParameterObjectDefinition,
    variable_definition: &VariableObjectDefinition,
    global_settings: Option<&GlobalObjectFrozen>,
    components: &[ComponentInstance],
    diagnostics: &mut MessageCollector,
) {
    let mut engine = ExpressionEngine::new();
    let parameters =
        ParameterObjectInputData::new(&ParameterObjectFrozen::new(parameter_definition.clone()));
    let parameters = match engine.evaluate_parameters(&parameters) {
        Ok(computed) => computed,
        Err(errors) => {
            diagnostics.extend(errors);
            return;
        }
    };
    let variables =
        VariableObjectInputData::new(&VariableObjectFrozen::new(variable_definition.clone()));
    let variables = match engine.evaluate_variables(&parameters, &variables) {
        Ok(computed) => computed,
        Err(errors) => {
            diagnostics.extend(errors);
            return;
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
        return;
    }

    for component in components {
        let inputs = ParameterObjectInputData::new(component.parameters());
        if let Err(errors) = engine.evaluate_child_parameters(&parameters, &variables, &inputs) {
            diagnostics.extend_with_object_path_prefix(&Path::new(component.id().as_str()), errors);
        }
    }
}
