use crate::common::{KEY_WORDS, is_valid_key_with_prefix};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Compile-time assertion helper that panics with a message if the condition is false.
macro_rules! const_assert {
    ($x:expr, $msg:expr $(,)?) => {
        let _: () = ::core::assert!($x, $msg);
    };
}

/// Returns true if the key is not empty and only contains valid characters.
/// The first character must be lowercase a-z.
/// The remaining characters may be lowercase a-z, digits 0-9, and underscores.
/// Reserved keywords and prefixes `a_` through `z_` are rejected.
#[must_use]
pub const fn is_valid_batch_case_key(s: &str) -> bool {
    is_valid_key_with_prefix(s, "")
}

/// Validates that a batch case key is not empty and only contains valid characters.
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
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::File,
            "keys_identifier_empty",
        )
        .build())
    } else if is_valid_batch_case_key(s) {
        Ok(())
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

/// A validated batch case key that is known at compile-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstBatchCaseKey(&'static str);

impl ConstBatchCaseKey {
    /// Creates a new `ConstBatchCaseKey` from a validated literal.
    /// Panics at compile-time if the key is invalid.
    ///
    /// Not part of the public API: use the `batch_case_key!` macro instead.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(key: &'static str) -> Self {
        const_assert!(is_valid_batch_case_key(key), "Invalid BatchCaseKey literal");
        Self(key)
    }

    /// Returns the string slice.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Display for ConstBatchCaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PartialEq<&str> for ConstBatchCaseKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ConstBatchCaseKey> for &str {
    fn eq(&self, other: &ConstBatchCaseKey) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for ConstBatchCaseKey {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstBatchCaseKey> for String {
    fn eq(&self, other: &ConstBatchCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ShareableString> for ConstBatchCaseKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstBatchCaseKey> for ShareableString {
    fn eq(&self, other: &ConstBatchCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<BatchCaseKey> for ConstBatchCaseKey {
    fn eq(&self, other: &BatchCaseKey) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstBatchCaseKey> for BatchCaseKey {
    fn eq(&self, other: &ConstBatchCaseKey) -> bool {
        self.as_str() == other.0
    }
}

impl From<ConstBatchCaseKey> for BatchCaseKey {
    fn from(value: ConstBatchCaseKey) -> Self {
        BatchCaseKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<&ConstBatchCaseKey> for BatchCaseKey {
    fn from(value: &ConstBatchCaseKey) -> Self {
        BatchCaseKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<ConstBatchCaseKey> for ShareableString {
    fn from(value: ConstBatchCaseKey) -> Self {
        ShareableString::from(value.0)
    }
}

impl From<&ConstBatchCaseKey> for ShareableString {
    fn from(value: &ConstBatchCaseKey) -> Self {
        ShareableString::from(value.0)
    }
}

/// A validated batch case key.
/// Keys must be non-empty and only contain lowercase a-z, digits 0-9, and underscores.
/// The first character must be a-z.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BatchCaseKey {
    /// The underlying validated key string.
    key: ShareableString,
}

impl BatchCaseKey {
    /// Creates a new `BatchCaseKey` from a `ShareableString`.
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

impl PartialEq<ShareableString> for BatchCaseKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.key.as_ref() == other.as_ref()
    }
}

impl PartialEq<BatchCaseKey> for ShareableString {
    fn eq(&self, other: &BatchCaseKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<&str> for BatchCaseKey {
    fn eq(&self, other: &&str) -> bool {
        self.key.as_str() == *other
    }
}

impl PartialEq<BatchCaseKey> for &str {
    fn eq(&self, other: &BatchCaseKey) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for BatchCaseKey {
    fn eq(&self, other: &String) -> bool {
        self.key.as_str() == other.as_str()
    }
}

impl PartialEq<BatchCaseKey> for String {
    fn eq(&self, other: &BatchCaseKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Display for BatchCaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

impl std::str::FromStr for BatchCaseKey {
    type Err = Message;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(ShareableString::new(value))
    }
}

impl TryFrom<String> for BatchCaseKey {
    type Error = Message;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(ShareableString::from(value))
    }
}

impl TryFrom<ShareableString> for BatchCaseKey {
    type Error = Message;

    fn try_from(value: ShareableString) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<BatchCaseKey> for ShareableString {
    fn from(value: BatchCaseKey) -> Self {
        value.key
    }
}

impl From<&BatchCaseKey> for ShareableString {
    fn from(value: &BatchCaseKey) -> Self {
        value.key.clone()
    }
}

impl std::borrow::Borrow<str> for BatchCaseKey {
    fn borrow(&self) -> &str {
        self.key.as_str()
    }
}

impl std::borrow::Borrow<ShareableString> for BatchCaseKey {
    fn borrow(&self) -> &ShareableString {
        &self.key
    }
}

/// A macro to create a `ConstBatchCaseKey` from a string literal.
/// Validates the key at compile-time.
#[macro_export]
macro_rules! batch_case_key {
    ($key:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::batch_case_key::ConstBatchCaseKey::__new($key)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_batch_case_keys() {
        assert!("nominal".parse::<BatchCaseKey>().is_ok());
        assert!("stiff_spring_2".parse::<BatchCaseKey>().is_ok());
        assert_eq!(batch_case_key!("nominal"), "nominal");
    }

    #[test]
    fn rejects_invalid_batch_case_keys() {
        assert!("".parse::<BatchCaseKey>().is_err());
        assert!("Nominal".parse::<BatchCaseKey>().is_err());
        assert!("stiff-spring".parse::<BatchCaseKey>().is_err());
        assert!("1case".parse::<BatchCaseKey>().is_err());
        assert!("a_case".parse::<BatchCaseKey>().is_err());
        assert!("true".parse::<BatchCaseKey>().is_err());
    }
}
