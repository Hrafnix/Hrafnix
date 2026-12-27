use camino::Utf8Path;
use hrafnix_domain::project::ProjectPackage;
use hrafnix_keys::BuiltinComponentKey;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::path::Path;

/// Builds a component-source diagnostic attributed to `parent_path` and, when known, an instance.
fn source_error(
    key: &'static str,
    source: String,
    parent_path: &Path,
    instance_id: Option<&str>,
) -> Message {
    let builder = MessageBuilder::new(MessageLevel::Error, MessageCategory::Component, key)
        .with_param("source", source)
        .with_file_path(Some(parent_path.clone()));
    match instance_id {
        Some(id) => builder.with_object_path(Path::new(id)),
        None => builder,
    }
    .build()
}

/// A local component reference that closes a dependency cycle.
pub(crate) fn source_cycle_error(
    source: &Utf8Path,
    parent_path: &Path,
    instance_id: &str,
) -> Message {
    source_error(
        "design_instance_source_cycle",
        source.to_string(),
        parent_path,
        Some(instance_id),
    )
}

/// A local instance whose saved interface no longer matches its component file.
pub(crate) fn source_stale_error(
    source: &Utf8Path,
    parent_path: &Path,
    instance_id: &str,
) -> Message {
    source_error(
        "design_instance_source_stale",
        source.to_string(),
        parent_path,
        Some(instance_id),
    )
}

/// A built-in instance whose key is not registered.
pub(crate) fn builtin_source_missing_error(
    key: &BuiltinComponentKey,
    parent_path: &Path,
    instance_id: &str,
) -> Message {
    source_error(
        "design_instance_builtin_source_missing",
        key.to_string(),
        parent_path,
        Some(instance_id),
    )
}

/// A built-in instance at `object_path` within a model tree whose key is not registered.
pub(crate) fn builtin_unregistered_error(key: &BuiltinComponentKey, object_path: &Path) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::Component,
        "design_instance_builtin_source_missing",
    )
    .with_param("source", key.to_string())
    .with_object_path(object_path.clone())
    .build()
}

/// An external package component reference that cannot be resolved yet.
pub(crate) fn external_source_unresolved_error(
    package: &ProjectPackage,
    path: &Utf8Path,
    parent_path: &Path,
    instance_id: Option<&str>,
) -> Message {
    source_error(
        "design_instance_external_source_unresolved",
        format!("{}@{}: {path}", package.name().as_str(), package.version()),
        parent_path,
        instance_id,
    )
}

/// A local component file missing from the loaded snapshot.
pub(crate) fn missing_component_file_error(
    relative_path: &Utf8Path,
    parent_path: &Path,
    instance_id: &str,
) -> Message {
    MessageBuilder::new(
        MessageLevel::Error,
        MessageCategory::File,
        "files_io_not_found",
    )
    .with_param("path", relative_path.as_str())
    .with_file_path(Some(parent_path.clone()))
    .with_object_path(Path::new(instance_id))
    .build()
}
