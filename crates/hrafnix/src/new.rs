//! Project creation subcommand implementation.

use crate::Language;
use crate::diagnostics::write_diagnostics;
use crate::project::{io_error, resolve_project_root};
use camino::{Utf8Component, Utf8Path, Utf8PathBuf};
use clap::Args;
use hrafnix_files::data::project::{PackageVersion, ProjectFile, ProjectPackage};
use hrafnix_files::formats::project::initialize_project;
use hrafnix_keys::ProjectKey;
use hrafnix_message::{
    message::{Message, MessageBuilder, MessageCategory, MessageLevel},
    message_collector::MessageCollector,
};
use hrafnix_shareable_string::SharedStringStore;
use hrafnix_translation::generate_translation_map;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

/// Command-line arguments for the `new` subcommand.
#[derive(Debug, Args)]
pub struct NewArgs {
    /// Path where the new Hrafnix project will be created.
    pub path: PathBuf,
    /// Optional package name (defaults to the directory name).
    #[arg(long)]
    pub name: Option<String>,
}

/// Creates a new Hrafnix project at `root` with `package_name` (or the directory
/// name of `root` when omitted) and returns the package key.
///
/// # Errors
///
/// Returns localized diagnostics if the package name cannot be inferred or is invalid,
/// a project manifest already exists at `root`, any directory cannot be created,
/// or the manifest cannot be written. An invalid inferred name also adds a hint to
/// supply `--name`.
pub fn create_project(
    root: &Utf8Path,
    package_name: Option<&str>,
) -> Result<ProjectKey, MessageCollector> {
    let raw_name = match package_name {
        Some(name) => name,
        None => root.file_name().ok_or_else(|| {
            MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Project,
                "hrafnix_error_project_name_missing",
            )
            .with_param("path", root.as_str())
            .build()
        })?,
    };
    let key = ProjectKey::new(raw_name.into()).map_err(|error| {
        let mut diagnostics = MessageCollector::from(error);
        if package_name.is_none() {
            diagnostics.push(
                MessageBuilder::new(
                    MessageLevel::Info,
                    MessageCategory::Project,
                    "hrafnix_hint_project_name",
                )
                .with_param("name", raw_name)
                .build(),
            );
        }
        diagnostics
    })?;
    let project_file = ProjectFile::new(
        ProjectPackage::new(key.clone(), PackageVersion::new()),
        BTreeMap::new(),
    );
    initialize_project(&project_file, root)?;
    Ok(key)
}

/// Resolves `.` and `..` in an absolute `path`, following symbolic links wherever the
/// path built so far exists and normalizing missing components lexically.
///
/// The path is canonicalized after every component, so `..` pops from a symlink-free
/// path and a later return to an existing directory resumes symlink resolution.
///
/// # Errors
///
/// Returns a localized I/O error if resolving an existing prefix fails for any reason
/// other than a missing component, such as a regular file used as a directory or a
/// dangling symbolic link.
fn normalize_new_root(path: &Utf8Path) -> Result<Utf8PathBuf, Message> {
    let mut normalized = Utf8PathBuf::new();
    for component in path.components() {
        match component {
            Utf8Component::CurDir => continue,
            prefix @ Utf8Component::Prefix(_) => {
                normalized.push(prefix);
                continue;
            }
            Utf8Component::ParentDir => {
                normalized.pop();
            }
            other @ (Utf8Component::RootDir | Utf8Component::Normal(_)) => {
                normalized.push(other);
            }
        }
        match normalized.canonicalize_utf8() {
            Ok(canonical) => match fs::metadata(&canonical) {
                Ok(metadata) if metadata.is_dir() => normalized = canonical,
                Ok(_) => {
                    return Err(io_error(
                        canonical.as_str(),
                        &io::Error::from(ErrorKind::NotADirectory),
                    ));
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(io_error(canonical.as_str(), &error)),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {
                match fs::symlink_metadata(&normalized) {
                    Ok(_) => return Err(io_error(normalized.as_str(), &error)),
                    Err(meta_error) if meta_error.kind() == ErrorKind::NotFound => {}
                    Err(meta_error) => return Err(io_error(normalized.as_str(), &meta_error)),
                }
            }
            Err(error) => return Err(io_error(normalized.as_str(), &error)),
        }
    }
    Ok(normalized)
}

/// Runs the `new` subcommand, writing the success summary to standard output and
/// diagnostics to standard error.
pub fn run_new(args: &NewArgs, language: Language) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    run_new_to_writers(args, language, &mut stdout, &mut stderr)
}

/// Runs the `new` subcommand, writing the success summary to `output` and formatted
/// diagnostics to `errors`.
pub fn run_new_to_writers(
    args: &NewArgs,
    language: Language,
    output: &mut impl Write,
    errors: &mut impl Write,
) -> ExitCode {
    let result = resolve_project_root(Some(&args.path))
        .map_err(MessageCollector::from)
        .and_then(|root| {
            let root = normalize_new_root(&root)?;
            create_project(&root, args.name.as_deref()).map(|key| (root, key))
        });
    match result {
        Ok((root, key)) => {
            let store = SharedStringStore::new();
            let translations = generate_translation_map(&store);
            let created = MessageBuilder::new(
                MessageLevel::Info,
                MessageCategory::Project,
                "hrafnix_new_created",
            )
            .with_param("name", key.to_string())
            .with_param("path", root.as_str())
            .build();
            let text = created
                .translated_message(&translations, language.code())
                .map_or_else(|| "hrafnix_new_created".to_owned(), |text| text.to_string());
            if writeln!(output, "{text}").is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(diagnostics) => write_diagnostics(&diagnostics, language, errors),
    }
}
