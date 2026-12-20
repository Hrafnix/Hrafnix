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
pub enum ValidationMode {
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
pub fn validate_model(
    snapshot: &Model,
    mode: ValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        ValidationMode::Save => return ModelFile::from(snapshot).validate_for_write(),
        ValidationMode::Structure => return ModelFile::from(snapshot).validate(),
        ValidationMode::Expression => MessageCollector::default(),
        ValidationMode::Full => ModelFile::from(snapshot)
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
pub fn validate_component(
    snapshot: &Component,
    mode: ValidationMode,
) -> Result<(), MessageCollector> {
    let mut diagnostics = match mode {
        ValidationMode::Save => return ComponentFile::try_from(snapshot)?.validate_for_write(),
        ValidationMode::Structure => return ComponentFile::try_from(snapshot)?.validate(),
        ValidationMode::Expression => MessageCollector::default(),
        ValidationMode::Full => ComponentFile::try_from(snapshot)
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
        let object_path = Path::new(component.id().as_str());
        let inputs = ParameterObjectInputData::new(component.parameters());
        let child_parameters =
            match engine.evaluate_child_parameters(&parameters, &variables, &inputs) {
                Ok(computed) => computed,
                Err(errors) => {
                    diagnostics.extend_with_object_path_prefix(&object_path, errors);
                    continue;
                }
            };
        let child_variables =
            VariableObjectInputData::new(&VariableObjectFrozen::new(component.variables().clone()));
        if !child_variables.data().is_empty()
            && let Err(errors) = engine.evaluate_variables(&child_parameters, &child_variables)
        {
            diagnostics.extend_with_object_path_prefix(&object_path, errors);
        }
    }
}
