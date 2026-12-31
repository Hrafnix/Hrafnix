use crate::common::{KEY_WORDS, is_valid_file_name_segment, is_valid_key_with_prefix};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Compile-time assertion helper that panics with a message if the condition is false.
macro_rules! const_assert {
    ($x:expr, $msg:expr $(,)?) => {
        let _: () = ::core::assert!($x, $msg);
    };
}

/// Returns true if the key is a valid portable test case identifier (1-64 characters).
/// The first character must be lowercase a-z.
/// The remaining characters may be lowercase a-z, digits 0-9, and underscores.
/// Reserved keywords, prefixes `a_` through `z_`, and Windows reserved device names are rejected.
#[must_use]
pub const fn is_valid_test_case_key(s: &str) -> bool {
    is_valid_key_with_prefix(s, "") && is_valid_file_name_segment(s.as_bytes())
}

/// Validates that a test case key is not empty and only contains valid characters.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn validate_key(key: &ShareableString) -> Result<(), Message> {
    let s = key.as_str();

    for keyword in KEY_WORDS {
        if s == keyword {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "keys_identifier_reserved",
            )
            .with_param("key", s)
            .build());
        }
    }

    for c in 'a'..='z' {
        if s.starts_with(&format!("{c}_")) {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::File,
                "keys_identifier_invalid_prefix",
            )
            .with_param("key", s)
            .build());
        }
    }

    if s.is_empty() {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_identifier_empty",
        )
        .build());
    }

    if matches!(
        s.as_bytes(),
        b"con"
            | b"prn"
            | b"aux"
            | b"nul"
            | [b'c', b'o', b'm', b'1'..=b'9']
            | [b'l', b'p', b't', b'1'..=b'9']
    ) {
        return Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_identifier_reserved",
        )
        .with_param("key", s)
        .build());
    }

    if is_valid_test_case_key(s) {
        Ok(())
    } else if is_valid_key_with_prefix(s, "") {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_file_name_key_invalid_format",
        )
        .with_param("key", s)
        .build())
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_identifier_invalid_character",
        )
        .with_param("key", s)
        .build())
    }
}

/// A validated test case key that is known at compile-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstTestCaseKey(&'static str);

impl ConstTestCaseKey {
    /// Creates a new `ConstTestCaseKey` from a validated literal.
    /// Panics at compile-time if the key is invalid.
    ///
    /// Not part of the public API: use the `test_case_key!` macro instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(key: &'static str) -> Self {
        const_assert!(is_valid_test_case_key(key), "Invalid TestCaseKey literal");
        Self(key)
    }

    /// Returns the string slice.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Display for ConstTestCaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PartialEq<&str> for ConstTestCaseKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ConstTestCaseKey> for &str {
    fn eq(&self, other: &ConstTestCaseKey) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for ConstTestCaseKey {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstTestCaseKey> for String {
    fn eq(&self, other: &ConstTestCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ShareableString> for ConstTestCaseKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstTestCaseKey> for ShareableString {
    fn eq(&self, other: &ConstTestCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<TestCaseKey> for ConstTestCaseKey {
    fn eq(&self, other: &TestCaseKey) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstTestCaseKey> for TestCaseKey {
    fn eq(&self, other: &ConstTestCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl From<ConstTestCaseKey> for TestCaseKey {
    fn from(value: ConstTestCaseKey) -> Self {
        TestCaseKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<&ConstTestCaseKey> for TestCaseKey {
    fn from(value: &ConstTestCaseKey) -> Self {
        TestCaseKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<ConstTestCaseKey> for ShareableString {
    fn from(value: ConstTestCaseKey) -> Self {
        ShareableString::from(value.0)
    }
}

impl From<&ConstTestCaseKey> for ShareableString {
    fn from(value: &ConstTestCaseKey) -> Self {
        ShareableString::from(value.0)
    }
}

/// A validated portable test case key (1-64 characters).
///
/// Keys must be non-empty, start with lowercase `a-z`, and contain only lowercase `a-z`,
/// digits `0-9`, and underscores. Reserved keywords, prefixes `a_` through `z_`, and
/// Windows reserved device names are rejected.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TestCaseKey {
    /// The underlying validated key string.
    key: ShareableString,
}

impl TestCaseKey {
    /// Creates a new `TestCaseKey` from a `ShareableString`.
    ///
    /// # Errors
    ///
    /// Returns an error message if the key is invalid.
    pub fn new(key: ShareableString) -> Result<Self, Message> {
        validate_key(&key)?;
        Ok(Self { key })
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

    /// Interns this value's strings in `store` in place, preserving its contents.
    pub fn launder(&mut self, store: &SharedStringStore) {
        self.key = store.launder(&self.key);
    }
}

impl PartialEq<ShareableString> for TestCaseKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.key.as_ref() == other.as_ref()
    }
}

impl PartialEq<TestCaseKey> for ShareableString {
    fn eq(&self, other: &TestCaseKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<&str> for TestCaseKey {
    fn eq(&self, other: &&str) -> bool {
        self.key.as_str() == *other
    }
}

impl PartialEq<TestCaseKey> for &str {
    fn eq(&self, other: &TestCaseKey) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for TestCaseKey {
    fn eq(&self, other: &String) -> bool {
        self.key.as_str() == other.as_str()
    }
}

impl PartialEq<TestCaseKey> for String {
    fn eq(&self, other: &TestCaseKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Display for TestCaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

impl std::str::FromStr for TestCaseKey {
    type Err = Message;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(ShareableString::new(value))
    }
}

impl TryFrom<String> for TestCaseKey {
    type Error = Message;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(ShareableString::from(value))
    }
}

impl TryFrom<ShareableString> for TestCaseKey {
    type Error = Message;

    fn try_from(value: ShareableString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<TestCaseKey> for ShareableString {
    fn from(value: TestCaseKey) -> Self {
        value.key
    }
}

impl From<&TestCaseKey> for ShareableString {
    fn from(value: &TestCaseKey) -> Self {
        value.key.clone()
    }
}

impl std::borrow::Borrow<str> for TestCaseKey {
    fn borrow(&self) -> &str {
        self.key.as_str()
    }
}

impl std::borrow::Borrow<ShareableString> for TestCaseKey {
    fn borrow(&self) -> &ShareableString {
        &self.key
    }
}

/// A macro to create a `ConstTestCaseKey` from a string literal.
/// Validates the key at compile-time.
#[macro_export]
macro_rules! test_case_key {
    ($key:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::test_case_key::ConstTestCaseKey::__new($key)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_test_case_keys() {
        assert!("nominal".parse::<TestCaseKey>().is_ok());
        assert!("stiff_spring_2".parse::<TestCaseKey>().is_ok());
        assert_eq!(test_case_key!("nominal"), "nominal");
    }

    #[test]
    fn rejects_invalid_test_case_keys() {
        assert!("".parse::<TestCaseKey>().is_err());
        assert!("Nominal".parse::<TestCaseKey>().is_err());
        assert!("stiff-spring".parse::<TestCaseKey>().is_err());
        assert!("1case".parse::<TestCaseKey>().is_err());
        assert!("a_case".parse::<TestCaseKey>().is_err());
        assert!("true".parse::<TestCaseKey>().is_err());
        assert_eq!(
            "con"
                .parse::<TestCaseKey>()
                .unwrap_err()
                .translate_data()
                .message_key(),
            "keys_identifier_reserved"
        );
        assert_eq!(
            "aux"
                .parse::<TestCaseKey>()
                .unwrap_err()
                .translate_data()
                .message_key(),
            "keys_identifier_reserved"
        );
        assert_eq!(
            "a".repeat(65)
                .parse::<TestCaseKey>()
                .unwrap_err()
                .translate_data()
                .message_key(),
            "keys_file_name_key_invalid_format"
        );
    }
}
