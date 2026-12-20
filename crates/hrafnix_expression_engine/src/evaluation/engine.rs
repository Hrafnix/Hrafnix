use crate::evaluation::expression::evaluator::evaluator;
use crate::evaluation::expression::function_definition::{FunctionDefinition, FunctionDefinitions};
use crate::evaluation::expression::function_definitions_default::default_function_definitions;
use crate::evaluation::expression::globals_default::default_globals;
use crate::expression::ast::ast_helper::string_to_expression;
use crate::expression::requirements::MissingRequirements;
use crate::{
    GlobalObjectComputedData, GlobalObjectInputData, ParameterObjectComputedData,
    ParameterObjectInputData, VariableObjectComputedData, VariableObjectInputData,
};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_shareable_string::ShareableString;
use std::collections::HashSet;

/// The `Engine` struct represents the core evaluation engine for processing expressions. It is designed to handle various types of expressions and provide a framework for evaluating them efficiently.
/// The engine can be extended with additional features and optimizations as needed.
#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionEngine {
    /// The pre-evaluated global computed data shared across all evaluations.
    globals: GlobalObjectComputedData,
    /// The registered callable functions available during expression evaluation.
    functions: FunctionDefinitions,
}

impl Default for ExpressionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ExpressionEngine {
    /// Creates a new instance of the `Engine`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            globals: default_globals(),
            functions: default_function_definitions(),
        }
    }

    /// Registers a callable function that can be invoked from within an expression
    /// using the syntax `name(arg, ...)`.
    ///
    /// Registering a function with a name that already exists replaces the previous
    /// definition.
    ///
    /// # Errors
    ///
    /// Returns an error if `func`'s name is empty or only whitespace.
    pub fn register_function(&mut self, func: FunctionDefinition) -> Result<(), Message> {
        if func.name().as_str().trim().is_empty() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::ExpressionEvaluation,
                "expression_engine_evaluation_function_name_empty",
            )
            .build());
        }

        self.functions.insert(func);
        Ok(())
    }

    /// Evaluates the provided global input data and updates the engine's state with the computed results.
    ///
    /// # Errors
    ///
    /// Returns the evaluation errors encountered while evaluating `globals`,
    /// grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn evaluate_globals(
        &mut self,
        globals: &GlobalObjectInputData,
    ) -> Result<(), MessageCollector> {
        let default_globals = default_globals();
        let (computed_data, errors) =
            evaluator(default_globals.data(), &self.functions, globals.data());

        if !errors.is_empty() {
            return Err(errors);
        }

        let mut data = default_globals.data().clone();
        data.extend(computed_data);
        self.globals = GlobalObjectComputedData::new(data);

        Ok(())
    }

    /// Evaluates the provided parameters against the engine's current global state and returns the computed results.
    ///
    /// # Errors
    ///
    /// Returns evaluation errors for `parameters`, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn evaluate_parameters(
        &self,
        parameters: &ParameterObjectInputData,
    ) -> Result<ParameterObjectComputedData, MessageCollector> {
        let (computed_data, errors) =
            evaluator(self.globals.data(), &self.functions, parameters.data());

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(ParameterObjectComputedData::new(computed_data))
    }

    /// Evaluates the provided variables against the engine's current global state and returns the computed results.
    ///
    /// # Errors
    ///
    /// Returns evaluation errors for `variables`, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn evaluate_variables(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectInputData,
    ) -> Result<VariableObjectComputedData, MessageCollector> {
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());

        let (computed_data, errors) = evaluator(&data, &self.functions, variables.data());

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(VariableObjectComputedData::new(computed_data))
    }

    /// Extends the engine's global state with the provided parameters, variables, and global input data.
    /// This method evaluates the provided data and updates the engine's state accordingly.
    ///
    /// # Errors
    ///
    /// Returns the evaluation errors encountered while evaluating `globals`,
    /// grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn extend_globals(
        &mut self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        globals: &GlobalObjectInputData,
    ) -> Result<(), MessageCollector> {
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());
        data.extend(variables.data().clone());

        let (computed_data, errors) = evaluator(&data, &self.functions, globals.data());

        if !errors.is_empty() {
            return Err(errors);
        }

        self.globals
            .extend(GlobalObjectComputedData::new(computed_data));
        Ok(())
    }

    /// Evaluates the provided child parameters against the engine's current global state, parameters, and variables.
    /// Returns the computed results for the child parameters.
    ///
    /// # Errors
    ///
    /// Returns evaluation errors for `child_parameters`, grouping identical diagnostics by occurrence count.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn evaluate_child_parameters(
        &self,
        parameters: &ParameterObjectComputedData,
        variables: &VariableObjectComputedData,
        child_parameters: &ParameterObjectInputData,
    ) -> Result<ParameterObjectComputedData, MessageCollector> {
        let mut data = self.globals.data().clone();
        data.extend(parameters.data().clone());
        data.extend(variables.data().clone());

        let (computed_data, errors) = evaluator(&data, &self.functions, child_parameters.data());

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(ParameterObjectComputedData::new(computed_data))
    }

    /// Checks for missing requirements in the provided expression based on the current state of the engine.
    /// It verifies if all required globals, parameters, variables, and functions are present.
    ///
    /// For indexed references, checks that the parent exists and collects any
    /// globals, parameters, variables, or functions used in the indices without
    /// evaluating them. Unprefixed index names and quoted strings are treated as
    /// literals. Index validity is checked during evaluation.
    ///
    /// # Errors
    ///
    /// Returns an error if any required global, parameter, variable, or function is missing.
    #[cfg_attr(feature = "hotpath", hotpath::measure)]
    pub fn check_missing_requirements(
        &self,
        parameters: Option<&ParameterObjectInputData>,
        variables: Option<&VariableObjectInputData>,
        new_globals: Option<&GlobalObjectInputData>,
        expression: &ShareableString,
    ) -> Result<(), MessageCollector> {
        let mut item_keys: HashSet<ShareableString> = self.globals.data().keys().cloned().collect();

        if let Some(parameters) = parameters {
            item_keys.extend(parameters.data().keys().cloned());
        }
        if let Some(variables) = variables {
            item_keys.extend(variables.data().keys().cloned());
        }
        if let Some(globals) = new_globals {
            item_keys.extend(globals.data().keys().cloned());
        }

        let function_keys: HashSet<ShareableString> = self.functions.keys().cloned().collect();

        let expression = string_to_expression(expression)?;

        let missing_requirements =
            MissingRequirements::new(&expression, &item_keys, &function_keys);

        if !missing_requirements.missing_requirements_exist() {
            return Ok(());
        }

        let mut errors = MessageCollector::new();

        if missing_requirements.missing_globals() {
            for global in missing_requirements.globals() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_global",
                    )
                    .with_param("global", global)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_parameters() {
            for parameter in missing_requirements.parameters() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_parameter",
                    )
                    .with_param("parameter", parameter)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_variables() {
            for variable in missing_requirements.variables() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_variable",
                    )
                    .with_param("variable", variable)
                    .build(),
                );
            }
        }

        if missing_requirements.missing_functions() {
            for function in missing_requirements.functions() {
                errors.push(
                    MessageBuilder::new(
                        MessageLevel::Error,
                        MessageCategory::ExpressionEvaluation,
                        "expression_engine_evaluation_missing_required_function",
                    )
                    .with_param("function", function)
                    .build(),
                );
            }
        }

        Err(errors)
    }

    /// Returns a reference to the global computed data of the engine.
    #[must_use]
    pub const fn globals(&self) -> &GlobalObjectComputedData {
        &self.globals
    }

    /// Returns a reference to the registered function definitions of the engine.
    #[must_use]
    pub const fn functions(&self) -> &FunctionDefinitions {
        &self.functions
    }
}
