//! Discovers built-in component modules and generates static definition references.

#![cfg_attr(test, allow(clippy::unwrap_used))]

use camino::{Utf8Path, Utf8PathBuf};
use glob::{Pattern, glob};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};

/// A discovered built-in component definition's module reference and source path.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DiscoveredDefinition {
    /// Rust expression referencing the static definition.
    expression: String,
    /// Absolute path to the `definition.rs` file.
    path: Utf8PathBuf,
    /// Whether this definition is compiled only in the library's unit-test build.
    test_only: bool,
}

/// Creates an invalid-data error for malformed component paths.
fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// Resolves a definition's module without inferring any key fields.
fn definition_from_path(manifest_dir: &Utf8Path, path: &Utf8Path) -> io::Result<String> {
    let relative_path = path
        .strip_prefix(manifest_dir.join("src"))
        .map_err(|error| invalid_data(format!("invalid component path {path}: {error}")))?
        .parent()
        .ok_or_else(|| invalid_data(format!("definition has no component module: {path}")))?
        .as_str()
        .replace(['/', '\\'], "::");

    Ok(format!("&crate::{relative_path}::DEFINITION"))
}

/// Discovers module paths and marks `components/test` definitions as unit-test-only.
fn discover_definitions(
    manifest_dir: &Utf8Path,
) -> Result<Vec<DiscoveredDefinition>, Box<dyn std::error::Error>> {
    let component_dir = manifest_dir.join("src/components");
    let test_dir = component_dir.join("test");
    let component_pattern = format!(
        "{}/**/definition.rs",
        Pattern::escape(component_dir.as_str())
    );
    let mut definitions = Vec::new();
    for path in glob(&component_pattern)? {
        let path = Utf8PathBuf::from_path_buf(path?).map_err(|path| {
            invalid_data(format!("component path is not UTF-8: {}", path.display()))
        })?;
        let test_only = path.starts_with(&test_dir);
        let expression = definition_from_path(manifest_dir, &path)?;
        definitions.push(DiscoveredDefinition {
            expression,
            path,
            test_only,
        });
    }
    definitions.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    Ok(definitions)
}

/// Generates static references and compile-time validation of the actual definitions.
fn generate_registry_source(definitions: &[DiscoveredDefinition]) -> io::Result<String> {
    let mut buffer = Vec::new();
    writeln!(
        buffer,
        "/// Discovered definitions; each definition supplies its complete key.\n\
         static COMPONENTS: &[&crate::definitions::built_in_component_definition::BuiltInComponentDefinition] = &["
    )?;
    for definition in definitions {
        if definition.test_only {
            writeln!(buffer, "    #[cfg(test)]")?;
        }
        writeln!(buffer, "    {},", definition.expression)?;
    }
    writeln!(
        buffer,
        "];\nconst _: () = crate::registry::validate_definitions(COMPONENTS);"
    )?;

    String::from_utf8(buffer).map_err(|error| invalid_data(error.to_string()))
}

/// Collects `root` and every subdirectory beneath it in sorted order.
fn discover_directories(root: &Utf8Path) -> io::Result<Vec<Utf8PathBuf>> {
    let mut directories = vec![root.to_owned()];
    let mut stack = vec![root.to_owned()];
    while let Some(directory) = stack.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let path = Utf8PathBuf::from_path_buf(entry.path()).map_err(|path| {
                    invalid_data(format!("component path is not UTF-8: {}", path.display()))
                })?;
                directories.push(path.clone());
                stack.push(path);
            }
        }
    }
    directories.sort_unstable();
    Ok(directories)
}

#[cfg_attr(test, allow(dead_code))]
#[allow(
    clippy::print_stdout,
    reason = "Cargo build directives require standard output."
)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = Utf8PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let output_dir = Utf8PathBuf::from(env::var("OUT_DIR")?);
    let definitions = discover_definitions(&manifest_dir)?;
    let source = generate_registry_source(&definitions)?;

    let mut output = BufWriter::new(File::create(output_dir.join("built_in_registry.rs"))?);
    output.write_all(source.as_bytes())?;
    output.flush()?;

    for directory in discover_directories(&manifest_dir.join("src/components"))? {
        println!("cargo::rerun-if-changed={directory}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn discovery_escapes_paths_and_marks_test_components_without_parsing_sources() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let manifest_dir = Utf8PathBuf::from_path_buf(env::temp_dir())
            .unwrap()
            .join(format!(
                "hrafnix-registry-{}-{unique}[review]",
                std::process::id()
            ));
        fs::create_dir(&manifest_dir).unwrap();
        for component in [
            "signal/math/gain_v1",
            "mechanical/mass_v1",
            "test/version_a",
            "testing/normal_component",
        ] {
            let directory = manifest_dir.join("src/components").join(component);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("definition.rs"), "").unwrap();
        }

        let definitions = discover_definitions(&manifest_dir);
        let directories = discover_directories(&manifest_dir.join("src/components"));
        fs::remove_dir_all(&manifest_dir).unwrap();

        let definitions = definitions.unwrap();
        let expressions: Vec<_> = definitions
            .iter()
            .map(|definition| (definition.expression.as_str(), definition.test_only))
            .collect();
        assert_eq!(
            expressions,
            [
                ("&crate::components::mechanical::mass_v1::DEFINITION", false),
                (
                    "&crate::components::signal::math::gain_v1::DEFINITION",
                    false
                ),
                ("&crate::components::test::version_a::DEFINITION", true),
                (
                    "&crate::components::testing::normal_component::DEFINITION",
                    false
                ),
            ],
        );

        let relative_directories: Vec<_> = directories
            .unwrap()
            .into_iter()
            .map(|path| {
                path.strip_prefix(&manifest_dir)
                    .unwrap()
                    .as_str()
                    .replace('\\', "/")
            })
            .collect();
        assert_eq!(
            relative_directories,
            [
                "src/components",
                "src/components/mechanical",
                "src/components/mechanical/mass_v1",
                "src/components/signal",
                "src/components/signal/math",
                "src/components/signal/math/gain_v1",
                "src/components/test",
                "src/components/test/version_a",
                "src/components/testing",
                "src/components/testing/normal_component",
            ],
        );
    }

    #[test]
    fn paths_only_determine_definition_modules() {
        let manifest_dir = Utf8Path::new("/registry");
        for directory in [
            "signal/gain_v1",
            "controls/gain_v65536",
            "not_a_plugin/custom",
        ] {
            let path = manifest_dir.join(format!("src/components/{directory}/definition.rs"));
            assert_eq!(
                definition_from_path(manifest_dir, &path).unwrap(),
                format!(
                    "&crate::components::{}::DEFINITION",
                    directory.replace('/', "::")
                )
            );
        }
    }

    #[test]
    fn paths_outside_the_source_directory_are_rejected() {
        let error = definition_from_path(
            Utf8Path::new("/registry"),
            Utf8Path::new("/other/src/components/signal/gain_v1/definition.rs"),
        )
        .err()
        .unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn generated_source_gates_only_fixture_references_and_validates_their_keys() {
        let definitions = [
            DiscoveredDefinition {
                expression: "&crate::components::signal::gain_v1::DEFINITION".to_owned(),
                path: Utf8PathBuf::from("src/components/signal/gain_v1/definition.rs"),
                test_only: false,
            },
            DiscoveredDefinition {
                expression: "&crate::components::test::version_a::DEFINITION".to_owned(),
                path: Utf8PathBuf::from("src/components/test/version_a/definition.rs"),
                test_only: true,
            },
        ];
        assert_eq!(
            generate_registry_source(&definitions).unwrap(),
            concat!(
                "/// Discovered definitions; each definition supplies its complete key.\n",
                "static COMPONENTS: &[&crate::definitions::built_in_component_definition::BuiltInComponentDefinition] = &[\n",
                "    &crate::components::signal::gain_v1::DEFINITION,\n",
                "    #[cfg(test)]\n",
                "    &crate::components::test::version_a::DEFINITION,\n",
                "];\n",
                "const _: () = crate::registry::validate_definitions(COMPONENTS);\n",
            )
        );
    }
}
