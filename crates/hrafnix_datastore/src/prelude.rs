//! Convenience re-exports for common types and macros.
//!
//! Using the prelude allows you to quickly import everything you need:
//!
//! ```rust
//! use hrafnix_datastore::prelude::*;
//! ```

// Macros
pub use crate::{
    const_boolean, const_choice, const_choice_item, const_constraint, const_constraint_object,
    const_file, const_folder, const_global_object, const_integer, const_item, const_map,
    const_map_item, const_number, const_number_with_units, const_parameter_object, const_separator,
    const_string, const_table, const_table_with_units, const_unit, const_variable_object,
};
pub use hrafnix_keys::{global_key, parameter_key, store_key, unit_key, variable_key};

// Core types
pub use hrafnix_keys::{
    global_key::{ConstGlobalKey, GlobalKey},
    parameter_key::{ConstParameterKey, ParameterKey},
    store_key::{ConstStoreKey, StoreKey},
    unit_key::{ConstUnitKey, UnitKey},
    variable_key::{ConstVariableKey, VariableKey},
};
pub use hrafnix_message::message::{Message, MessageCategory};

// Compile time
pub use crate::compile_time::{
    BooleanCompileTime, ChoiceCompileTime, ChoiceItemCompileTime, ConstraintCompileTime,
    ConstraintObjectCompileTime, FileCompileTime, FolderCompileTime, GlobalObjectCompileTime,
    IntegerCompileTime, ItemCompileTime, MapCompileTime, MapEntryDefaultCompileTime,
    MapItemCompileTime, MapItemDefaultCompileTime, NumberCompileTime, NumberWithUnitsCompileTime,
    ParameterObjectCompileTime, SeparatorCompileTime, StringCompileTime, TableCompileTime,
    TableWithUnitsCompileTime, UnitCompileTime, VariableObjectCompileTime,
};

// Definitions
pub use crate::definition::{
    BooleanDefinition, ChoiceDefinition, ChoiceItemDefinition, ConstraintDefinition,
    ConstraintObjectDefinition, ConstraintObjectDefinitionBuilder, FileDefinition,
    FolderDefinition, GlobalObjectDefinition, GlobalObjectDefinitionBuilder, IntegerConstraint,
    IntegerConstraintEnum, IntegerDefinition, ItemDefinitionType, MapDefinition, MapEntryDefault,
    MapItemDefault, MapItemDefinition, NumberConstraint, NumberConstraintEnum, NumberDefinition,
    NumberWithUnitsDefinition, ParameterObjectDefinition, ParameterObjectDefinitionBuilder,
    SeparatorDefinition, StringDefinition, TableColumnRequirement, TableDefinition,
    TableWithUnitsDefinition, UnitDefinition, VariableObjectDefinition,
    VariableObjectDefinitionBuilder,
};

// Shareable strings
pub use hrafnix_shareable_string::{
    ShareableString, SharedStringStore, SharedStringTranslationMap,
};

// Frozen data
pub use crate::frozen::{
    BooleanFrozen, ChoiceFrozen, FileFrozen, FolderFrozen, GlobalObjectFrozen, IntegerFrozen,
    ItemFrozen, MapEntryFrozen, MapFrozen, MapItemFrozen, NumberFrozen, NumberWithUnitsFrozen,
    ParameterObjectFrozen, SeparatorFrozen, StringFrozen, TableFrozen, TableWithUnitsFrozen,
    UnitFrozen, VariableObjectFrozen,
};

// Editable data
pub use crate::editable::{
    BooleanEditable, ChoiceEditable, FileEditable, FolderEditable, GlobalObjectEditable,
    IntegerEditable, ItemEditable, MapEditable, MapEntryEditable, MapItemEditable, NumberEditable,
    NumberWithUnitsEditable, ParameterObjectEditable, SeparatorEditable, StringEditable,
    TableEditable, TableWithUnitsEditable, UnitEditable, VariableObjectEditable,
    editable_set_map_value, editable_set_value,
};

// Traits
pub use crate::traits::{ObjectEditable, ObjectFrozen, TreePrint};
