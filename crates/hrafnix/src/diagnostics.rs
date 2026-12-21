//! Shared diagnostic formatting and output helpers for CLI subcommands.

use crate::Language;
use hrafnix_message::{
    message::{Message, MessageLevel},
    message_collector::MessageCollector,
};
use hrafnix_shareable_string::{SharedStringStore, SharedStringTranslationMap};
use hrafnix_translation::generate_translation_map;
use std::fmt::Write as _;
use std::io::Write;
use std::process::ExitCode;

/// Formats a diagnostic message in `language`.
#[must_use]
pub fn format_diagnostic(
    message: &Message,
    translations: &SharedStringTranslationMap,
    language: Language,
) -> String {
    let level_key = match message.level() {
        MessageLevel::Debug => "hrafnix_debug",
        MessageLevel::Info => "hrafnix_info",
        MessageLevel::Warning => "hrafnix_warning",
        MessageLevel::Error => "hrafnix_error",
    };
    let level = crate::translation(translations, language, level_key);
    let text = message
        .translated_message(translations, language.code())
        .map_or_else(
            || message.translate_data().message_key().to_string(),
            |translated| translated.to_string(),
        );

    let mut output = level;
    output.push_str(": ");

    let mut has_location = false;
    if let Some(file_path) = message.file_path() {
        let _ = write!(output, "{file_path}");
        has_location = true;
    }
    match (message.object_path(), message.item_path()) {
        (Some(object_path), Some(item_path)) => {
            if has_location {
                output.push(' ');
            }
            let _ = write!(output, "({object_path} / {item_path})");
            has_location = true;
        }
        (Some(object_path), None) => {
            if has_location {
                output.push(' ');
            }
            let _ = write!(output, "({object_path})");
            has_location = true;
        }
        (None, Some(item_path)) => {
            if has_location {
                output.push(' ');
            }
            let _ = write!(output, "({item_path})");
            has_location = true;
        }
        (None, None) => {}
    }
    if has_location {
        output.push_str(": ");
    }

    output.push_str(&text);
    if message.occurrence_count() > 1 {
        let _ = write!(output, " (x{})", message.occurrence_count());
    }
    if let Some(detail) = message.extra_detail()
        && !detail.as_str().is_empty()
    {
        let _ = write!(output, " ({detail})");
    }

    output
}

/// Writes every diagnostic in `diagnostics` to `writer` and returns the
/// corresponding process exit code.
pub fn write_diagnostics(
    diagnostics: &MessageCollector,
    language: Language,
    writer: &mut impl Write,
) -> ExitCode {
    let store = SharedStringStore::new();
    let translations = generate_translation_map(&store);

    for message in diagnostics {
        let formatted = format_diagnostic(message, &translations, language);
        if writeln!(writer, "{formatted}").is_err() {
            return ExitCode::FAILURE;
        }
    }

    if diagnostics.has_errors() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
