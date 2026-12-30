//! Project Monte Carlo specification (`monte_carlo/<name>.toml`) reading and writing.

use crate::common::deserialize::RootObject;
use crate::common::error::{file_io_error, toml_error, toml_serialization_error};
use crate::common::file::{
    MONTE_CARLO_EXTENSION, ensure_file_name, read_file_to_string, write_string_to_file,
};
use crate::data::monte_carlo::MonteCarloFile;
use crate::formats::project::validate_root_path;
use crate::scheme::reader::monte_carlo::MonteCarloReader;
use crate::scheme::writer::monte_carlo::MonteCarloWriter;
use camino::Utf8Path;
use hrafnix_common::paths::get_monte_carlo_dir;
use hrafnix_message::message::Message;
use std::fs;

/// Checks that `file_name` is a single valid `.toml` filename under `monte_carlo/`.
///
/// # Errors
///
/// Returns a localized error for nested paths, `.` / `..` segments, or invalid filenames.
pub fn validate_monte_carlo_file_name(file_name: &Utf8Path) -> Result<(), Message> {
    ensure_file_name(file_name, MONTE_CARLO_EXTENSION)
}

/// Reads and parses a Monte Carlo specification from `<root>/monte_carlo/<file_name>`.
///
/// Does not run semantic validation; call [`MonteCarloFile::validate`] explicitly.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, the file
/// cannot be read, or its TOML contents do not match a supported schema.
pub fn read_monte_carlo_file(
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<MonteCarloFile, Message> {
    validate_root_path(root)?;
    validate_monte_carlo_file_name(file_name)?;
    let path = get_monte_carlo_dir(root).join(file_name);
    let contents = read_file_to_string(&path)?;
    parse_monte_carlo_toml(&contents, &path)
}

/// Parses a Monte Carlo specification from a TOML string, attributing parse errors to `path`.
///
/// # Errors
///
/// Returns a localized error if the TOML does not match a supported schema.
pub fn parse_monte_carlo_toml(contents: &str, path: &Utf8Path) -> Result<MonteCarloFile, Message> {
    let reader: RootObject<MonteCarloReader> =
        toml::from_str(contents).map_err(|error| toml_error(path, &error))?;
    reader.document.try_into()
}

/// Atomically writes a Monte Carlo specification to `<root>/monte_carlo/<file_name>` as TOML.
///
/// Creates `<root>/monte_carlo` if it does not yet exist.
///
/// # Errors
///
/// Returns a localized error if `root` is relative, `file_name` is invalid, serialization fails,
/// or file replacement fails.
pub fn write_monte_carlo_file(
    mc_file: &MonteCarloFile,
    root: &Utf8Path,
    file_name: &Utf8Path,
) -> Result<(), Message> {
    validate_root_path(root)?;
    validate_monte_carlo_file_name(file_name)?;
    let dir = get_monte_carlo_dir(root);
    fs::create_dir_all(&dir).map_err(|error| file_io_error(&dir, &error))?;
    let path = dir.join(file_name);
    let writer = MonteCarloWriter::from(mc_file);
    let contents =
        toml::to_string_pretty(&writer).map_err(|error| toml_serialization_error(&path, &error))?;
    write_string_to_file(&contents, &path).map_err(|failure| failure.error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::monte_carlo::{ParameterDistribution, SamplingMethod};

    #[test]
    fn parses_distributions_and_round_trips() {
        let toml = r#"
file-version = "1"
model = "spring_mass.hxm"
samples = 25
seed = 42
method = "lhs"
signals = ["mass/a/position"]

[parameters]
p_rest_length = { value = 0.0, unit = "u_length_meter" }

[distributions]
p_stiffness = { dist = "normal", mean = 100.0, std = 10.0, unit = "u_linear_stiffness_newton_per_meter" }
p_damping = { dist = "uniform", min = 0.1, max = 0.5 }
p_mode = { dist = "choice", values = ["fast", "slow"], weights = [0.7, 0.3] }
"#;

        let parsed = parse_monte_carlo_toml(toml, Utf8Path::new("monte_carlo/study.toml")).unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.samples(), 25);
        assert_eq!(parsed.seed(), 42);
        assert_eq!(parsed.method(), SamplingMethod::Lhs);
        assert!(matches!(
            parsed.distributions().get("p_stiffness"),
            Some(ParameterDistribution::Normal { .. })
        ));

        let serialized = toml::to_string_pretty(&MonteCarloWriter::from(&parsed)).unwrap();
        let reparsed =
            parse_monte_carlo_toml(&serialized, Utf8Path::new("monte_carlo/study.toml")).unwrap();
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn rejects_invalid_samples_conflicts_and_domains() {
        let bad = r#"
file-version = "1"
model = "spring_mass.hxm"
samples = 0
seed = 1

[parameters]
p_stiffness = 100.0

[distributions]
p_stiffness = { dist = "uniform", min = 50.0, max = 10.0 }
"#;
        let parsed = parse_monte_carlo_toml(bad, Utf8Path::new("monte_carlo/bad.toml")).unwrap();
        let errs = parsed.validate().unwrap_err();
        let keys: Vec<_> = errs
            .iter()
            .map(|m| m.translate_data().message_key().as_str())
            .collect();
        assert!(keys.contains(&"files_mc_invalid_samples"));
        assert!(keys.contains(&"files_mc_parameter_conflict"));
        assert!(keys.contains(&"files_mc_invalid_distribution"));
    }
}
