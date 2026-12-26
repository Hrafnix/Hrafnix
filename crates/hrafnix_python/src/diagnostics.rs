use hrafnix_message::{message::Message, message_collector::MessageCollector};
use hrafnix_shareable_string::{SharedStringStore, SharedStringTranslationMap};
use hrafnix_translation::generate_translation_map;
use hrafnix_validation::file_level_validation::FileValidationMode;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// A validation diagnostic with its severity, location, and translated text.
#[pyclass(module = "hrafnix", name = "Diagnostic", frozen, get_all, eq)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PyDiagnostic {
    /// Stable translation key.
    key: String,
    /// Severity: `"debug"`, `"info"`, `"warning"`, or `"error"`.
    level: String,
    /// Diagnostic category.
    category: String,
    /// English diagnostic text, or the key if no translation is available.
    message: String,
    /// Number of occurrences represented by this diagnostic.
    occurrence_count: u64,
    /// Associated file, if known.
    file_path: Option<String>,
    /// Associated object, if known.
    object_path: Option<String>,
    /// Associated item, if known.
    item_path: Option<String>,
    /// Additional diagnostic detail, if available.
    extra_detail: Option<String>,
}

#[pymethods]
impl PyDiagnostic {
    /// Returns a concise debug representation.
    fn __repr__(&self) -> String {
        format!(
            "Diagnostic(level={:?}, key={:?}, message={:?})",
            self.level, self.key, self.message
        )
    }
}

impl PyDiagnostic {
    /// Converts a diagnostic using the supplied translation catalog.
    pub(super) fn render(message: &Message, translations: &SharedStringTranslationMap) -> Self {
        let key = message.translate_data().message_key().to_string();
        Self {
            message: message
                .translated_message(translations, "en")
                .map_or_else(|| key.clone(), |text| text.to_string()),
            key,
            level: message.level().to_string().to_lowercase(),
            category: message.category().to_string(),
            occurrence_count: message.occurrence_count(),
            file_path: message.file_path().map(ToString::to_string),
            object_path: message.object_path().map(ToString::to_string),
            item_path: message.item_path().map(ToString::to_string),
            extra_detail: message.extra_detail().map(ToString::to_string),
        }
    }
}

/// Raises one exception with the same diagnostic objects returned by validation.
fn design_error<'a>(
    messages: impl IntoIterator<Item = &'a Message>,
    translations: &SharedStringTranslationMap,
) -> PyErr {
    let diagnostics: Vec<_> = messages
        .into_iter()
        .map(|message| PyDiagnostic::render(message, translations))
        .collect();
    let text = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    Python::attach(|py| {
        let result = (|| -> PyResult<PyErr> {
            let module = py.import("hrafnix._diagnostics")?;
            let error_cls = module.getattr("HrafnixError")?;
            let error = error_cls.call_method1("_from_native", (text, diagnostics))?;
            Ok(PyErr::from_value(error))
        })();
        match result {
            Ok(error) | Err(error) => error,
        }
    })
}

/// Converts a failure without a project handle's translation catalog.
#[allow(clippy::needless_pass_by_value, reason = "Adapter for Result::map_err")]
pub(super) fn standalone_message_error(message: Message) -> PyErr {
    let translations = generate_translation_map(&SharedStringStore::new());
    message_error(&message, &translations)
}

/// Converts a single design failure to an exception.
pub(super) fn message_error(message: &Message, translations: &SharedStringTranslationMap) -> PyErr {
    design_error([message], translations)
}

/// Converts a collected design failure to an exception.
pub(super) fn collector_error(
    messages: &MessageCollector,
    translations: &SharedStringTranslationMap,
) -> PyErr {
    design_error(messages, translations)
}

/// Parses the Python spelling of a design validation mode.
pub(super) fn validation_mode(mode: &str) -> PyResult<FileValidationMode> {
    match mode {
        "save" => Ok(FileValidationMode::Save),
        "structure" => Ok(FileValidationMode::Structure),
        "expression" => Ok(FileValidationMode::Expression),
        "full" => Ok(FileValidationMode::Full),
        _ => Err(PyValueError::new_err(
            "mode must be 'save', 'structure', 'expression', or 'full'",
        )),
    }
}
