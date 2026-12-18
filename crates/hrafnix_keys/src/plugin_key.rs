use crate::common::{KEY_WORDS, is_valid_key_with_prefix};
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Builds the catalog key for a plugin label.
fn plugin_translation_key(plugin: &str) -> String {
    format!("palette_plugin_{plugin}")
}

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
pub const fn is_valid_plugin_key(s: &str) -> bool {
    is_valid_key_with_prefix(s, "")
}

/// Validates that a key is not empty and only contains valid characters.
/// The first character must be lowercase a-z.
/// The remaining characters may be lowercase a-z, digits 0-9, and underscores.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn validate_key(key: &ShareableString) -> Result<(), Message> {
    let s = key.as_str();

    for keyword in KEY_WORDS {
        if s == keyword {
            return Err(MessageBuilder::new(
                MessageLevel::Error,
                MessageCategory::Component,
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
                MessageCategory::Component,
                "keys_identifier_invalid_prefix",
            )
            .with_param("key", s)
            .build());
        }
    }

    if s.is_empty() {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "keys_identifier_empty",
        )
        .build())
    } else if is_valid_plugin_key(s) {
        Ok(())
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "keys_identifier_invalid_character",
        )
        .with_param("key", s)
        .build())
    }
}

/// A validated key that is known at compile-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstPluginKey(&'static str);

impl ConstPluginKey {
    /// Creates a new `ConstPluginKey` from a validated literal.
    /// Panics at compile-time if the key is invalid.
    ///
    /// Not part of the public API: use the `plugin_key!` macro instead,
    /// which wraps this in a `const { }` block so invalid keys are caught
    /// at compile-time rather than only when the code path runs.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(key: &'static str) -> Self {
        const_assert!(is_valid_plugin_key(key), "Invalid PluginKey literal");
        Self(key)
    }

    /// Returns the string slice.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }

    /// Returns the translation catalog key for the plugin's palette label.
    #[must_use]
    pub fn translation_key(&self) -> String {
        plugin_translation_key(self.as_str())
    }
}

impl Display for ConstPluginKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PartialEq<&str> for ConstPluginKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ConstPluginKey> for &str {
    fn eq(&self, other: &ConstPluginKey) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for ConstPluginKey {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstPluginKey> for String {
    fn eq(&self, other: &ConstPluginKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ShareableString> for ConstPluginKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstPluginKey> for ShareableString {
    fn eq(&self, other: &ConstPluginKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<PluginKey> for ConstPluginKey {
    fn eq(&self, other: &PluginKey) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstPluginKey> for PluginKey {
    fn eq(&self, other: &ConstPluginKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialOrd<&str> for ConstPluginKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(*other)
    }
}

impl PartialOrd<ConstPluginKey> for &str {
    fn partial_cmp(&self, other: &ConstPluginKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.0)
    }
}

impl PartialOrd<String> for ConstPluginKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstPluginKey> for String {
    fn partial_cmp(&self, other: &ConstPluginKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<ShareableString> for ConstPluginKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstPluginKey> for ShareableString {
    fn partial_cmp(&self, other: &ConstPluginKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<PluginKey> for ConstPluginKey {
    fn partial_cmp(&self, other: &PluginKey) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstPluginKey> for PluginKey {
    fn partial_cmp(&self, other: &ConstPluginKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl From<ConstPluginKey> for PluginKey {
    fn from(value: ConstPluginKey) -> Self {
        PluginKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<&ConstPluginKey> for PluginKey {
    fn from(value: &ConstPluginKey) -> Self {
        PluginKey {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<ConstPluginKey> for ShareableString {
    fn from(value: ConstPluginKey) -> Self {
        ShareableString::from(value.0)
    }
}

impl From<&ConstPluginKey> for ShareableString {
    fn from(value: &ConstPluginKey) -> Self {
        ShareableString::from(value.0)
    }
}

/// A validated key.
/// Keys must be non-empty and only contain lowercase a-z, digits 0-9, and underscores.
/// The first character must be a-z.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PluginKey {
    /// The underlying validated key string.
    key: ShareableString,
}

impl PluginKey {
    /// Creates a new `PluginKey` from a `ShareableString`.
    ///
    /// # Errors
    ///
    /// Returns an error message if the key is invalid.
    pub fn new(key: ShareableString) -> Result<Self, Message> {
        validate_key(&key)?;
        Ok(Self { key })
    }

    /// Creates a new `PluginKey` from a `ShareableString` without validating the key.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the provided `ShareableString` is a valid plugin key
    /// (starts without a reserved prefix and contains only valid characters).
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

    /// Returns the translation catalog key for the plugin's palette label.
    #[must_use]
    pub fn translation_key(&self) -> String {
        plugin_translation_key(self.as_str())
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

impl PartialEq<ShareableString> for PluginKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.key.as_ref() == other.as_ref()
    }
}

impl PartialEq<PluginKey> for ShareableString {
    fn eq(&self, other: &PluginKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<&str> for PluginKey {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<PluginKey> for &str {
    fn eq(&self, other: &PluginKey) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for PluginKey {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<PluginKey> for String {
    fn eq(&self, other: &PluginKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl AsRef<str> for PluginKey {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialOrd<&str> for PluginKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(*other)
    }
}

impl PartialOrd<ShareableString> for PluginKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.key.partial_cmp(other)
    }
}

impl PartialOrd<PluginKey> for ShareableString {
    fn partial_cmp(&self, other: &PluginKey) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.as_str())
    }
}

impl PartialOrd<PluginKey> for &str {
    fn partial_cmp(&self, other: &PluginKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.as_str())
    }
}

impl PartialOrd<String> for PluginKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl PartialOrd<PluginKey> for String {
    fn partial_cmp(&self, other: &PluginKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl Display for PluginKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

impl From<PluginKey> for ShareableString {
    fn from(value: PluginKey) -> Self {
        value.key
    }
}

impl From<&PluginKey> for ShareableString {
    fn from(value: &PluginKey) -> Self {
        value.key.clone()
    }
}

impl std::borrow::Borrow<str> for PluginKey {
    fn borrow(&self) -> &str {
        self.key.as_str()
    }
}

impl std::borrow::Borrow<ShareableString> for PluginKey {
    fn borrow(&self) -> &ShareableString {
        &self.key
    }
}

/// A macro to create a `ConstPluginKey` from a string literal.
/// Validates the key at compile-time, regardless of whether the result
/// is bound with `let` or `const`.
#[macro_export]
macro_rules! plugin_key {
    ($key:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::plugin_key::ConstPluginKey::__new($key)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_shareable_string::ShareableString;

    #[test]
    fn test_plugin_key_comparisons() {
        let sk = PluginKey::new(ShareableString::new("key")).unwrap();
        let ss = ShareableString::new("key");
        let s = "key";
        let string = String::from("key");

        assert_eq!(sk, ss);
        assert_eq!(ss, sk);
        assert_eq!(sk, s);
        assert_eq!(s, sk);
        assert_eq!(sk, string);
        assert_eq!(string, sk);

        assert!(sk >= ss);
        assert!(ss <= sk);
        assert!(sk >= s);
        assert!(s <= sk);
        assert!(sk >= string);
        assert!(string <= sk);
    }

    #[test]
    fn test_const_plugin_key_comparisons() {
        let csk = plugin_key!("key");
        let sk = PluginKey::new(ShareableString::new("key")).unwrap();
        let ss = ShareableString::new("key");
        let s = "key";
        let string = String::from("key");

        assert_eq!(csk, s);
        assert_eq!(s, csk);
        assert_eq!(csk, string);
        assert_eq!(string, csk);
        assert_eq!(csk, ss);
        assert_eq!(ss, csk);
        assert_eq!(csk, sk);
        assert_eq!(sk, csk);

        assert!(csk >= s);
        assert!(s <= csk);
        assert!(csk >= string);
        assert!(string <= csk);
        assert!(csk >= ss);
        assert!(ss <= csk);
        assert!(csk >= sk);
        assert!(sk <= csk);
    }

    #[test]
    fn test_is_valid_plugin_key() {
        assert!(is_valid_plugin_key("a"));
        assert!(is_valid_plugin_key("abc"));
        assert!(is_valid_plugin_key("a123"));
        assert!(is_valid_plugin_key("ab_c"));
        assert!(is_valid_plugin_key("a1_b_2"));

        assert!(!is_valid_plugin_key("a_b_c"));
        assert!(!is_valid_plugin_key("a_1_b_2"));
        assert!(!is_valid_plugin_key("z_key"));
        assert!(!is_valid_plugin_key(""));
        assert!(!is_valid_plugin_key("1abc"));
        assert!(!is_valid_plugin_key("_abc"));
        assert!(!is_valid_plugin_key("Abc"));
        assert!(!is_valid_plugin_key("a-b"));
        assert!(!is_valid_plugin_key("a b"));
    }

    #[test]
    fn test_const_plugin_key() {
        const KEY: ConstPluginKey = plugin_key!("valid_key");
        assert_eq!(KEY.as_str(), "valid_key");
        assert_eq!(format!("{KEY}"), "valid_key");

        let plugin_key: PluginKey = KEY.into();
        assert_eq!(plugin_key.as_str(), "valid_key");

        let plugin_key_ref: PluginKey = (&KEY).into();
        assert_eq!(plugin_key_ref.as_str(), "valid_key");
    }

    #[test]
    fn test_plugin_key_macro() {
        const KEY: ConstPluginKey = plugin_key!("macro_key");
        assert_eq!(KEY.as_str(), "macro_key");
    }

    #[test]
    #[should_panic(expected = "Invalid PluginKey literal")]
    fn test_const_plugin_key_invalid() {
        #[allow(clippy::disallowed_methods)]
        let _ = ConstPluginKey::__new("Invalid");
    }

    #[test]
    #[should_panic(expected = "Invalid PluginKey literal")]
    fn test_const_plugin_key_invalid_prefix() {
        #[allow(clippy::disallowed_methods)]
        let _ = ConstPluginKey::__new("a_key");
    }

    #[test]
    fn test_plugin_key_from_runtime_string() {
        let s = String::from("runtime_key");
        let key = PluginKey::new(s.into()).unwrap();
        assert_eq!(key.as_str(), "runtime_key");

        let invalid_s = String::from("Invalid");
        let result = PluginKey::new(invalid_s.into());
        assert!(result.is_err());
    }

    #[test]
    fn test_plugin_key_as_shareable_string() {
        let key = plugin_key!("my_key");
        let plugin_key: PluginKey = key.into();

        let shareable: &ShareableString = plugin_key.as_shareable_string();
        assert_eq!(shareable.as_str(), "my_key");

        let shareable_cloned: ShareableString = (&plugin_key).into();
        assert_eq!(shareable_cloned.as_str(), "my_key");
    }
}
