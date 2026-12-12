use hrafnix_datastore::definition::{ParameterObjectDefinition, VariableObjectDefinition};
use hrafnix_datastore::frozen::{GlobalObjectFrozen, ParameterObjectFrozen, VariableObjectFrozen};
use hrafnix_domain::constant::ComponentInstance;
use hrafnix_expression_engine::prelude::{
    ExpressionEngine, GlobalObjectInputData, ParameterObjectInputData, VariableObjectInputData,
};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;

/// Evaluates document defaults and immediate instance inputs in dependency order.
pub(crate) fn verify_expressions(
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
            let path = Path::new(component.id().as_str());
            diagnostics.extend(errors.into_iter().map(|mut error| {
                if error.object_path().is_none() {
                    error.override_object_path(Some(path.clone()));
                }
                error
            }));
        }
    }
}
