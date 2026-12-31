use crate::common::{
    is_valid_file_name_segment, is_valid_file_name_with_extension as is_valid_name_with_ext,
};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Compile-time assertion helper that panics with a message if the condition is false.
macro_rules! const_assert {
    ($x:expr, $msg:expr $(,)?) => {
        let _: () = ::core::assert!($x, $msg);
    };
}

/// Returns true for a portable filesystem name key.
///
/// Keys have 1-64 characters, start with lowercase a-z, and contain only
/// lowercase a-z, digits 0-9, underscores, and hyphens. Windows reserved
/// device names are rejected on every platform. Prefixes and `true`/`false`
/// are allowed.
#[must_use]
pub const fn is_valid_file_name_key(s: &str) -> bool {
    is_valid_file_name_segment(s.as_bytes())
}

/// Returns true if `s` has the form `<stem>.<extension>` where `<stem>`
/// satisfies [`is_valid_file_name_key`].
#[must_use]
pub const fn is_valid_file_name_with_extension(s: &str, extension: &str) -> bool {
    is_valid_name_with_ext(s, extension)
}

/// Validates a portable file name key.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn validate_key(key: &ShareableString) -> Result<(), Message> {
    let s = key.as_str();
    if s.is_empty() {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_file_name_key_empty",
        )
        .build())
    } else if is_valid_file_name_key(s) {
        Ok(())
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_file_name_key_invalid_format",
        )
        .with_param("key", s)
        .build())
    }
}

/// A validated file name key that is known at compile-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstFileNameKey(&'static str);

impl ConstFileNameKey {
    /// Creates a new `ConstFileNameKey` from a validated literal.
    /// Panics at compile-time if the key is invalid.
    ///
    /// Not part of the public API: use the `file_name_key!` macro instead,
    /// which wraps this in a `const { }` block so invalid keys are caught
    /// at compile-time rather than only when the code path runs.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(key: &'static str) -> Self {
        const_assert!(is_valid_file_name_key(key), "Invalid FileNameKey literal");
        Self(key)
    }

    /// Returns the string slice.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Display for ConstFileNameKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for ConstFileNameKey {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl PartialEq<&str> for ConstFileNameKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ConstFileNameKey> for &str {
    fn eq(&self, other: &ConstFileNameKey) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for ConstFileNameKey {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstFileNameKey> for String {
    fn eq(&self, other: &ConstFileNameKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ShareableString> for ConstFileNameKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstFileNameKey> for ShareableString {
    fn eq(&self, other: &ConstFileNameKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<FileNameKey> for ConstFileNameKey {
    fn eq(&self, other: &FileNameKey) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstFileNameKey> for FileNameKey {
    fn eq(&self, other: &ConstFileNameKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialOrd<&str> for ConstFileNameKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(*other)
    }
}

impl PartialOrd<ConstFileNameKey> for &str {
    fn partial_cmp(&self, other: &ConstFileNameKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.0)
    }
}

impl PartialOrd<String> for ConstFileNameKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstFileNameKey> for String {
    fn partial_cmp(&self, other: &ConstFileNameKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<ShareableString> for ConstFileNameKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstFileNameKey> for ShareableString {
    fn partial_cmp(&self, other: &ConstFileNameKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<FileNameKey> for ConstFileNameKey {
    fn partial_cmp(&self, other: &FileNameKey) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstFileNameKey> for FileNameKey {
    fn partial_cmp(&self, other: &ConstFileNameKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl From<ConstFileNameKey> for FileNameKey {
    fn from(value: ConstFileNameKey) -> Self {
        Self {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<&ConstFileNameKey> for FileNameKey {
    fn from(value: &ConstFileNameKey) -> Self {
        Self {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<ConstFileNameKey> for ShareableString {
    fn from(value: ConstFileNameKey) -> Self {
        Self::from(value.0)
    }
}

impl From<&ConstFileNameKey> for ShareableString {
    fn from(value: &ConstFileNameKey) -> Self {
        Self::from(value.0)
    }
}

/// A validated portable file name key.
///
/// Keys have 1-64 characters, start with lowercase a-z, and contain only
/// lowercase a-z, digits 0-9, underscores, and hyphens. Windows reserved
/// device names are rejected on every platform. Prefixes and `true`/`false`
/// are allowed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileNameKey {
    /// The underlying validated key string.
    key: ShareableString,
}

impl FileNameKey {
    /// Creates a new `FileNameKey` from a `ShareableString`.
    ///
    /// # Errors
    ///
    /// Returns a localized error message if the key is invalid.
    pub fn new(key: ShareableString) -> Result<Self, Message> {
        validate_key(&key)?;
        Ok(Self { key })
    }

    /// Parses a file name of the form `<stem>.<extension>` into a validated stem `FileNameKey`.
    ///
    /// # Errors
    ///
    /// Returns a localized error message if `file_name` does not end with `.<extension>`
    /// or its stem is not a valid [`FileNameKey`].
    pub fn from_file_name(file_name: &str, extension: &str) -> Result<Self, Message> {
        if file_name.is_empty() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "keys_file_name_key_empty",
            )
            .build());
        }
        if extension.is_empty() {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "keys_file_name_key_invalid_format",
            )
            .with_param("key", file_name)
            .build());
        }
        let Some(stem) = file_name
            .strip_suffix(extension)
            .and_then(|prefix| prefix.strip_suffix('.'))
        else {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "keys_file_name_key_invalid_format",
            )
            .with_param("key", file_name)
            .build());
        };
        Self::new(stem.into())
    }

    /// Creates a new `FileNameKey` without validating the key.
    ///
    /// # Safety
    ///
    /// The caller must ensure the string has 1-64 characters, starts with
    /// lowercase a-z, contains only lowercase a-z, digits 0-9, underscores,
    /// and hyphens, and is not a Windows reserved device name.
    #[expect(unsafe_code)]
    #[must_use]
    pub const unsafe fn new_unsafe(key: ShareableString) -> Self {
        Self { key }
    }

    /// Returns the string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.key.as_str()
    }

    /// Returns the underlying `ShareableString`.
    #[must_use]
    pub const fn as_shareable_string(&self) -> &ShareableString {
        &self.key
    }

    /// Returns the BLAKE3 hash of the key.
    #[must_use]
    pub const fn current_blake3_hash(&self) -> [u8; 32] {
        self.key.current_blake3_hash()
    }

    /// Returns true if the key starts with the given prefix.
    #[must_use]
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.key.as_str().starts_with(prefix)
    }

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.key = store.launder(&self.key);
    }
}

impl PartialEq<ShareableString> for FileNameKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.key.as_ref() == other.as_ref()
    }
}

impl PartialEq<FileNameKey> for ShareableString {
    fn eq(&self, other: &FileNameKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<&str> for FileNameKey {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<FileNameKey> for &str {
    fn eq(&self, other: &FileNameKey) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for FileNameKey {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<FileNameKey> for String {
    fn eq(&self, other: &FileNameKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl AsRef<str> for FileNameKey {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialOrd<&str> for FileNameKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(*other)
    }
}

impl PartialOrd<ShareableString> for FileNameKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.key.partial_cmp(other)
    }
}

impl PartialOrd<FileNameKey> for ShareableString {
    fn partial_cmp(&self, other: &FileNameKey) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.as_str())
    }
}

impl PartialOrd<FileNameKey> for &str {
    fn partial_cmp(&self, other: &FileNameKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.as_str())
    }
}

impl PartialOrd<String> for FileNameKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl PartialOrd<FileNameKey> for String {
    fn partial_cmp(&self, other: &FileNameKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl Display for FileNameKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

impl From<FileNameKey> for ShareableString {
    fn from(value: FileNameKey) -> Self {
        value.key
    }
}

impl From<&FileNameKey> for ShareableString {
    fn from(value: &FileNameKey) -> Self {
        value.key.clone()
    }
}

impl std::borrow::Borrow<str> for FileNameKey {
    fn borrow(&self) -> &str {
        self.key.as_str()
    }
}

impl std::borrow::Borrow<ShareableString> for FileNameKey {
    fn borrow(&self) -> &ShareableString {
        &self.key
    }
}

/// Creates a `ConstFileNameKey` from a string literal, validated at compile-time.
/// See [`is_valid_file_name_key`] for naming rules.
///
/// ```
/// use hrafnix_keys::{ConstFileNameKey, FileNameKey, file_name_key};
///
/// const KEY: ConstFileNameKey = file_name_key!("nominal-case_1");
/// let runtime: FileNameKey = KEY.into();
/// assert_eq!(runtime.as_str(), "nominal-case_1");
/// ```
///
/// Invalid literals are rejected even in runtime bindings:
///
/// ```compile_fail
/// use hrafnix_keys::file_name_key;
///
/// let key = file_name_key!("Invalid");
/// ```
///
/// Names longer than 64 characters fail to compile:
///
/// ```compile_fail
/// use hrafnix_keys::file_name_key;
///
/// let key = file_name_key!(concat!(
///     "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa",
///     "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa", "a"
/// ));
/// ```
///
/// Windows reserved device names fail to compile:
///
/// ```compile_fail
/// use hrafnix_keys::file_name_key;
///
/// let key = file_name_key!("con");
/// ```
#[macro_export]
macro_rules! file_name_key {
    ($key:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::file_name_key::ConstFileNameKey::__new($key)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_message::message::MessageLevel;

    #[test]
    fn valid_and_invalid_file_name_keys() {
        for text in [
            "a",
            "nominal",
            "a123",
            "ab_c",
            "hello-world",
            "a_",
            "true",
            "false",
            "con1",
            "com0",
            "lpt0",
        ] {
            assert!(is_valid_file_name_key(text), "{text}");
            assert_eq!(FileNameKey::new(text.into()).unwrap(), text);
        }

        let max_len = "a".repeat(64);
        assert!(is_valid_file_name_key(&max_len));
        assert!(FileNameKey::new(max_len.into()).is_ok());

        let too_long = "a".repeat(65);
        assert!(!is_valid_file_name_key(&too_long));
        assert!(FileNameKey::new(too_long.into()).is_err());

        for text in [
            "",
            "1abc",
            "_abc",
            "-abc",
            "Abc",
            "a b",
            "a.b",
            "a/b",
            "@scope/name",
            "con",
            "prn",
            "aux",
            "nul",
            "com1",
            "com9",
            "lpt1",
            "lpt9",
        ] {
            assert!(!is_valid_file_name_key(text), "{text:?}");
            let err = FileNameKey::new(text.into()).unwrap_err();
            assert_eq!(err.level(), MessageLevel::Error);
            let expected_key = if text.is_empty() {
                "keys_file_name_key_empty"
            } else {
                "keys_file_name_key_invalid_format"
            };
            assert_eq!(err.translate_data().message_key(), expected_key);
        }
    }

    #[test]
    fn const_file_name_key_and_macro() {
        const KEY: ConstFileNameKey = file_name_key!("nominal-case_1");
        assert_eq!(KEY.as_str(), "nominal-case_1");
        assert_eq!(format!("{KEY}"), "nominal-case_1");

        let runtime: FileNameKey = KEY.into();
        assert_eq!(runtime, KEY);
        assert_eq!(runtime.as_str(), "nominal-case_1");
    }

    #[test]
    fn validates_and_extracts_stems_with_extension() {
        assert!(is_valid_file_name_with_extension("spring-mass.hxm", "hxm"));
        assert!(is_valid_file_name_with_extension("sensor_1.hxc", "hxc"));
        assert!(!is_valid_file_name_with_extension("spring-mass.hxc", "hxm"));
        assert!(!is_valid_file_name_with_extension("con.hxm", "hxm"));
        assert!(!is_valid_file_name_with_extension(".hxm", "hxm"));
        assert!(!is_valid_file_name_with_extension("spring-mass", "hxm"));
        assert!(!is_valid_file_name_with_extension("spring-mass.", ""));

        let parsed = FileNameKey::from_file_name("spring-mass.hxm", "hxm").unwrap();
        assert_eq!(parsed, "spring-mass");
        assert!(FileNameKey::from_file_name("spring-mass.hxc", "hxm").is_err());
        assert!(FileNameKey::from_file_name("con.hxm", "hxm").is_err());
        assert!(FileNameKey::from_file_name("", "hxm").is_err());
        assert!(FileNameKey::from_file_name("spring-mass.", "").is_err());
    }
}
