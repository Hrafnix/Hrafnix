//! Shared document path handling and localized filesystem failures.

use crate::project::Project;
use camino::{Utf8Path, Utf8PathBuf};
use hrafnix_message::message::{Message, MessageCategory, MessageLevel};
use std::{collections::HashMap, io};

/// Resolves relative document paths against the project's absolute root.
pub(crate) fn resolve_path(project: &Project, path: &Utf8Path) -> Result<Utf8PathBuf, Message> {
    let resolved = std::path::absolute(project.working_directory().join(path))
        .and_then(|path| Utf8PathBuf::try_from(path).map_err(io::Error::other))
        .map_err(|error| io_error(path, &error))?;
    if path.as_str().is_empty() || resolved.file_name().is_none() {
        return Err(io_error(
            path,
            &io::Error::new(
                io::ErrorKind::InvalidInput,
                "a document file name is required",
            ),
        ));
    }
    Ok(resolved)
}

/// Rejects existing destinations, including directories and dangling symlinks.
pub(crate) fn ensure_new_path(path: &Utf8Path) -> Result<(), Message> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Err(Message::error_with_param(
            MessageCategory::File,
            "files_io_already_exists",
            "path",
            path.as_str(),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(path, &error)),
    }
}

/// Creates the parent directory only after document validation has succeeded.
pub(crate) fn ensure_parent(path: &Utf8Path) -> Result<(), Vec<Message>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| vec![io_error(path, &error)])?;
    }
    Ok(())
}

/// Preserves the OS error as detail on an existing localized file diagnostic.
fn io_error(path: &Utf8Path, error: &io::Error) -> Message {
    Message::new_with_params(
        MessageLevel::Error,
        MessageCategory::File,
        "files_io_error".into(),
        HashMap::from([("path".into(), path.as_str().into())]),
        Some(error.to_string().into()),
    )
}
