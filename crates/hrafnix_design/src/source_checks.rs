use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_domain::constant::ComponentInstance;
use hrafnix_domain::source::ComponentSource;
use hrafnix_files::data::component_instance::ComponentInstance as FileInstance;
use hrafnix_files::formats::component::read_component_file;
use hrafnix_message::message::{Message, MessageCategory};
use hrafnix_message::message_collector::MessageCollector;
use hrafnix_message::path::Path;
use std::collections::BTreeMap;

/// Checks direct instance sources against their stored interfaces without using the project cache.
pub(crate) fn check_component_sources(
    root: &Utf8Path,
    instances: &[ComponentInstance],
) -> Result<(), MessageCollector> {
    let mut local = BTreeMap::<Utf8PathBuf, Result<[u8; 32], Message>>::new();
    let mut diagnostics = MessageCollector::default();
    for instance in instances {
        let issue = match instance.source() {
            ComponentSource::File { path } => {
                match local.entry(path.clone()).or_insert_with(|| {
                    read_component_file(root, path, None).map(|file| file.interface_hash())
                }) {
                    Ok(hash) if *hash == FileInstance::from(instance).interface_hash() => None,
                    Ok(_) => Some(Message::error_with_param(
                        MessageCategory::Component,
                        "design_instance_source_stale",
                        "source",
                        path.as_str(),
                    )),
                    Err(error) => Some(error.clone()),
                }
            }
            ComponentSource::Builtin { key } => {
                match FileInstance::matches_registered_interface(instance) {
                    Some(true) => None,
                    Some(false) => Some(Message::error_with_param(
                        MessageCategory::Component,
                        "design_instance_source_stale",
                        "source",
                        key.to_string(),
                    )),
                    None => Some(Message::error_with_param(
                        MessageCategory::Component,
                        "design_instance_builtin_source_missing",
                        "source",
                        key.to_string(),
                    )),
                }
            }
            ComponentSource::ExternalFile { package, path } => Some(Message::error_with_param(
                MessageCategory::Component,
                "design_instance_external_source_unresolved",
                "source",
                format!("{}@{}: {path}", package.name().as_str(), package.version()),
            )),
        };
        if let Some(mut issue) = issue {
            issue.override_object_path(Some(Path::new(instance.id().as_str())));
            diagnostics.push(issue);
        }
    }
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics)
    }
}
