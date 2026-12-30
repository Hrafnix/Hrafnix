use camino::{Utf8Path, Utf8PathBuf};

/// Directory name holding hrafnix data (`<project>/.hrafnix`).
const HRAFNIX_DIR: &str = ".hrafnix";
/// Directory name holding project dependencies (`<project>/.hrafnix/dependencies`).
const DEPENDENCIES_DIR: &str = "dependencies";
/// Directory name holding project data files (`<project>/data`).
const DATA_DIR: &str = "data";
/// Directory name holding project icon files (`<project>/data/icons`).
const ICON_DIR: &str = "icons";
/// Directory name holding user component `.hxc` files (`<project>/components`).
const COMPONENTS_DIR: &str = "components";
/// Directory name holding model `.hxm` files (`<project>/models`).
const MODELS_DIR: &str = "models";
/// Directory name holding project test `.toml` files (`<project>/tests`).
const TESTS_DIR: &str = "tests";
/// Subdirectory under `tests/` holding baseline `.hxrc` archives (`<project>/tests/baselines`).
const TEST_BASELINES_DIR: &str = "baselines";
/// Directory name holding Monte Carlo `.toml` files (`<project>/monte_carlo`).
const MONTE_CARLO_DIR: &str = "monte_carlo";
/// File name holding project configuration (`<project>/hrafnix.toml`).
const MANIFEST_FILE: &str = "hrafnix.toml";

/// Returns the hrafnix data directory (`<project>/.hrafnix`).
#[must_use]
pub fn get_hrafnix_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(HRAFNIX_DIR)
}

/// Returns the project dependencies directory (`<project>/.hrafnix/dependencies`).
#[must_use]
pub fn get_dependencies_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(HRAFNIX_DIR).join(DEPENDENCIES_DIR)
}

/// Returns the miscellaneous project data directory (`<project>/data`).
#[must_use]
pub fn get_data_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(DATA_DIR)
}

/// Returns the project icon files directory (`<project>/data/icons`).
#[must_use]
pub fn get_icons_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    get_data_dir(project_path).join(ICON_DIR)
}

/// Returns the user component `.hxc` files directory (`<project>/components`).
#[must_use]
pub fn get_components_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(COMPONENTS_DIR)
}

/// Returns the project-relative path for a component file (`components/<file_name>`).
#[must_use]
pub fn get_component_relative_path(file_name: &Utf8Path) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("{COMPONENTS_DIR}/{file_name}"))
}

/// Returns user component `.hxc` files in the project's components directory, sorted by path.
#[must_use]
pub fn get_component_files(project_path: &Utf8Path) -> Vec<Utf8PathBuf> {
    let components_dir = get_components_dir(project_path);
    let Ok(entries) = components_dir.read_dir() else {
        return Vec::new();
    };

    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "hxc"))
        .filter_map(|path| Utf8PathBuf::from_path_buf(path).ok())
        .collect();
    files.sort();
    files
}

/// Returns the model `.hxm` files directory (`<project>/models`).
#[must_use]
pub fn get_models_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(MODELS_DIR)
}

/// Returns the project-relative path for a model file (`models/<file_name>`).
#[must_use]
pub fn get_model_relative_path(file_name: &Utf8Path) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("{MODELS_DIR}/{file_name}"))
}

/// Returns model `.hxm` files in the project's models directory, sorted by path.
#[must_use]
pub fn get_model_files(project_path: &Utf8Path) -> Vec<Utf8PathBuf> {
    let models_dir = get_models_dir(project_path);
    let Ok(entries) = models_dir.read_dir() else {
        return Vec::new();
    };

    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "hxm"))
        .filter_map(|path| Utf8PathBuf::from_path_buf(path).ok())
        .collect();
    files.sort();
    files
}

/// Returns the project configuration file path (`<project>/hrafnix.toml`).
#[must_use]
pub fn get_manifest_file(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(MANIFEST_FILE)
}

/// Returns the project tests directory (`<project>/tests`).
#[must_use]
pub fn get_tests_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(TESTS_DIR)
}

/// Returns the project-relative path for a test file (`tests/<file_name>`).
#[must_use]
pub fn get_test_relative_path(file_name: &Utf8Path) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("{TESTS_DIR}/{file_name}"))
}

/// Returns test `.toml` files directly in the project's tests directory, sorted by path.
#[must_use]
pub fn get_test_files(project_path: &Utf8Path) -> Vec<Utf8PathBuf> {
    let tests_dir = get_tests_dir(project_path);
    let Ok(entries) = tests_dir.read_dir() else {
        return Vec::new();
    };

    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|path| Utf8PathBuf::from_path_buf(path).ok())
        .collect();
    files.sort();
    files
}

/// Returns the project test baselines directory (`<project>/tests/baselines`).
#[must_use]
pub fn get_test_baselines_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    get_tests_dir(project_path).join(TEST_BASELINES_DIR)
}

/// Returns the baseline `.hxrc` archive path for a test file and optional case name.
///
/// With a case name: `<project>/tests/baselines/<test_stem>/<case_name>.hxrc`.
/// Without a case name (implicit single case): `<project>/tests/baselines/<test_stem>.hxrc`.
#[must_use]
pub fn get_test_baseline_path(
    project_path: &Utf8Path,
    test_stem: &str,
    case_name: Option<&str>,
) -> Utf8PathBuf {
    let baselines = get_test_baselines_dir(project_path);
    match case_name {
        Some(case) => baselines.join(test_stem).join(format!("{case}.hxrc")),
        None => baselines.join(format!("{test_stem}.hxrc")),
    }
}

/// Returns the project Monte Carlo specifications directory (`<project>/monte_carlo`).
#[must_use]
pub fn get_monte_carlo_dir(project_path: &Utf8Path) -> Utf8PathBuf {
    project_path.join(MONTE_CARLO_DIR)
}

/// Returns the project-relative path for a Monte Carlo file (`monte_carlo/<file_name>`).
#[must_use]
pub fn get_monte_carlo_relative_path(file_name: &Utf8Path) -> Utf8PathBuf {
    Utf8PathBuf::from(format!("{MONTE_CARLO_DIR}/{file_name}"))
}

/// Returns Monte Carlo `.toml` files directly in `<project>/monte_carlo`, sorted by path.
#[must_use]
pub fn get_monte_carlo_files(project_path: &Utf8Path) -> Vec<Utf8PathBuf> {
    let dir = get_monte_carlo_dir(project_path);
    let Ok(entries) = dir.read_dir() else {
        return Vec::new();
    };

    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "toml"))
        .filter_map(|path| Utf8PathBuf::from_path_buf(path).ok())
        .collect();
    files.sort();
    files
}
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{
        get_component_files, get_component_relative_path, get_components_dir, get_data_dir,
        get_dependencies_dir, get_hrafnix_dir, get_icons_dir, get_manifest_file, get_model_files,
        get_model_relative_path, get_models_dir, get_test_baseline_path, get_test_baselines_dir,
        get_test_files, get_test_relative_path, get_tests_dir,
    };
    use camino::{Utf8Path, Utf8PathBuf};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Isolated directory for path discovery tests.
    struct TestDirectory {
        /// Directory owned by this fixture.
        path: Utf8PathBuf,
    }

    impl TestDirectory {
        /// Creates a uniquely named temporary directory.
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let path = Utf8PathBuf::try_from(std::env::temp_dir())
                .unwrap()
                .join(format!(
                    "hrafnix-common-paths-{}-{}",
                    std::process::id(),
                    NEXT_ID.fetch_add(1, Ordering::Relaxed)
                ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.path));
        }
    }

    #[test]
    fn project_paths_use_the_expected_layout() {
        let root = Utf8Path::new("project");
        assert_eq!(get_hrafnix_dir(root), root.join(".hrafnix"));
        assert_eq!(
            get_dependencies_dir(root),
            root.join(".hrafnix").join("dependencies")
        );
        assert_eq!(get_data_dir(root), root.join("data"));
        assert_eq!(get_icons_dir(root), root.join("data").join("icons"));
        assert_eq!(get_components_dir(root), root.join("components"));
        assert_eq!(
            get_component_relative_path(Utf8Path::new("sensor.hxc")),
            Utf8Path::new("components/sensor.hxc")
        );
        assert_eq!(get_models_dir(root), root.join("models"));
        assert_eq!(
            get_model_relative_path(Utf8Path::new("main.hxm")),
            Utf8Path::new("models/main.hxm")
        );
        assert_eq!(get_manifest_file(root), root.join("hrafnix.toml"));
        assert_eq!(get_tests_dir(root), root.join("tests"));
        assert_eq!(
            get_test_relative_path(Utf8Path::new("spring_mass.toml")),
            Utf8Path::new("tests/spring_mass.toml")
        );
        assert_eq!(
            get_test_baselines_dir(root),
            root.join("tests").join("baselines")
        );
        assert_eq!(
            get_test_baseline_path(root, "spring_mass", None),
            root.join("tests")
                .join("baselines")
                .join("spring_mass.hxrc")
        );
        assert_eq!(
            get_test_baseline_path(root, "spring_mass", Some("nominal")),
            root.join("tests")
                .join("baselines")
                .join("spring_mass")
                .join("nominal.hxrc")
        );
    }

    #[test]
    fn discovery_returns_only_matching_files_in_sorted_order() {
        let directory = TestDirectory::new();
        let component_files: fn(&Utf8Path) -> Vec<Utf8PathBuf> = get_component_files;
        for (path, extension, files) in [
            (get_components_dir(&directory.path), "hxc", component_files),
            (get_models_dir(&directory.path), "hxm", get_model_files),
            (get_tests_dir(&directory.path), "toml", get_test_files),
        ] {
            fs::create_dir(&path).unwrap();
            assert_eq!(files(&directory.path), Vec::<Utf8PathBuf>::new());
            for name in ["zeta", "alpha", "middle"] {
                fs::write(path.join(format!("{name}.{extension}")), "").unwrap();
            }
            for name in [
                "other.txt",
                "no_extension",
                "wrong.HXC",
                "wrong.HXM",
                "wrong.TOML",
                if extension == "hxc" {
                    "other.hxm"
                } else {
                    "other.hxc"
                },
            ] {
                fs::write(path.join(name), "").unwrap();
            }
            let nested = path.join(format!("nested.{extension}"));
            fs::create_dir(&nested).unwrap();
            fs::write(nested.join(format!("hidden.{extension}")), "").unwrap();

            let expected: Vec<_> = ["alpha", "middle", "zeta"]
                .map(|name| path.join(format!("{name}.{extension}")))
                .into();
            assert_eq!(files(&directory.path), expected);
        }
    }

    #[test]
    fn discovery_returns_empty_for_missing_or_non_directory_paths() {
        let directory = TestDirectory::new();
        assert_eq!(
            get_component_files(&directory.path),
            Vec::<Utf8PathBuf>::new()
        );
        assert_eq!(get_model_files(&directory.path), Vec::<Utf8PathBuf>::new());
        assert_eq!(get_test_files(&directory.path), Vec::<Utf8PathBuf>::new());

        fs::write(get_components_dir(&directory.path), "").unwrap();
        fs::write(get_models_dir(&directory.path), "").unwrap();
        fs::write(get_tests_dir(&directory.path), "").unwrap();
        assert_eq!(
            get_component_files(&directory.path),
            Vec::<Utf8PathBuf>::new()
        );
        assert_eq!(get_model_files(&directory.path), Vec::<Utf8PathBuf>::new());
        assert_eq!(get_test_files(&directory.path), Vec::<Utf8PathBuf>::new());
    }
}
