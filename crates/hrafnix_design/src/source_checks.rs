use camino::Utf8Path;
use hrafnix_domain::constant::ComponentInstance;
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component_instance::ComponentInstance as FileInstance;
use hrafnix_files::formats::component::read_component_file;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use hrafnix_shareable_string::ShareableString;
use std::collections::BTreeMap;

/// Checks direct instance sources against their stored interfaces without using the project cache.
pub(crate) fn check_component_sources(
    root: &Utf8Path,
    instances: &[ComponentInstance],
) -> Result<(), MessageCollector> {
    let mut local = BTreeMap::<ShareableString, Result<[u8; 32], Message>>::new();
    let mut diagnostics = MessageCollector::default();
    for instance in instances {
        let issue = match instance.source() {
            ComponentSource::File { path } => {
                match local.entry(path.clone()).or_insert_with(|| {
                    read_component_file(root, Utf8Path::new(path.as_str()), None)
                        .map(|file| file.interface_hash())
                }) {
                    Ok(hash) if *hash == FileInstance::from(instance).interface_hash() => None,
                    Ok(_) => Some(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "design_instance_source_stale",
                        )
                        .with_param("source", path.as_str())
                        .build(),
                    ),
                    Err(error) => Some(error.clone()),
                }
            }
            ComponentSource::Builtin { key } => {
                match FileInstance::matches_registered_interface(instance) {
                    Some(true) => None,
                    Some(false) => Some(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "design_instance_source_stale",
                        )
                        .with_param("source", key.to_string())
                        .build(),
                    ),
                    None => Some(
                        MessageBuilder::new(
                            MessageLevel::Error,
                            MessageCategory::Component,
                            "design_instance_builtin_source_missing",
                        )
                        .with_param("source", key.to_string())
                        .build(),
                    ),
                }
            }
            ComponentSource::ExternalFile { package, path } => Some(
                MessageBuilder::new(
                    MessageLevel::Error,
                    MessageCategory::Component,
                    "design_instance_external_source_unresolved",
                )
                .with_param(
                    "source",
                    format!("{}@{}: {path}", package.name().as_str(), package.version()),
                )
                .build(),
            ),
        };
        if let Some(issue) = issue {
            diagnostics.push(
                issue
                    .into_builder()
                    .with_object_path(Path::new(instance.id().as_str()))
                    .build(),
            );
        }
    }
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}
