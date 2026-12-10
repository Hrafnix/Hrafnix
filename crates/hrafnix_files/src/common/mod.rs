/// Shared Serde deserialization helpers.
pub(crate) mod deserialize;
/// Localized file and JSON diagnostics.
pub(crate) mod error;
/// Bounded UTF-8 file reads and atomic writes.
pub(crate) mod file;
/// File, interface, and instance hashing.
pub(crate) mod hash;
/// Required-port inheritance and connection checks.
pub(crate) mod required;
/// Shared Serde serialization helpers.
pub(crate) mod serialize;
/// Test helpers that read documents through parsing and conversion.
#[cfg(test)]
pub(crate) mod test_support;
/// Localized data conversion checks and explicit file validation.
pub(crate) mod validate;
/// Checks that loaded files do not require a newer Hrafnix than this build.
pub(crate) mod version;
