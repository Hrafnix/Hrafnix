use crate::common::is_valid_key_characters;
use hrafnix_message::message::{Message, MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_shareable_string::{ShareableString, SharedStringStore};
use std::fmt::Display;

/// Compile-time assertion helper that panics with a message if the condition is false.
macro_rules! const_assert {
    ($x:expr, $msg:expr $(,)?) => {
        let _: () = ::core::assert!($x, $msg);
    };
}

/// Returns true for a project name or a scoped `@scope/name` key.
///
/// Each segment has 1-64 characters, starts with lowercase a-z, and contains
/// only lowercase a-z, digits 0-9, underscores, and hyphens. Windows reserved
/// device names are rejected on every platform. Prefixes and `true`/`false` are allowed.
#[allow(
    clippy::indexing_slicing,
    reason = "Indexed access and splitting are guarded by the loop bounds."
)]
#[must_use]
pub const fn is_valid_project_key(s: &str) -> bool {
    let bytes = s.as_bytes();
    let Some((b'@', scoped)) = bytes.split_first() else {
        return is_valid_project_segment(bytes);
    };

    let mut i = 0;
    while i < scoped.len() {
        if scoped[i] == b'/' {
            let (scope, remainder) = scoped.split_at(i);
            let (_, name) = remainder.split_at(1);
            return is_valid_project_segment(scope) && is_valid_project_segment(name);
        }
        i = i.saturating_add(1);
    }
    false
}

/// Validates a project name or scope segment for portable filesystem use.
const fn is_valid_project_segment(bytes: &[u8]) -> bool {
    bytes.len() <= 64
        && is_valid_key_characters(bytes, true)
        && !matches!(
            bytes,
            b"con"
                | b"prn"
                | b"aux"
                | b"nul"
                | [b'c', b'o', b'm', b'1'..=b'9']
                | [b'l', b'p', b't', b'1'..=b'9']
        )
}

/// Validates a portable project key.
#[cfg_attr(feature = "hotpath", hotpath::measure)]
fn validate_key(key: &ShareableString) -> Result<(), Message> {
    let s = key.as_str();
    if s.is_empty() {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Project,
            "keys_project_key_empty",
        )
        .build())
    } else if is_valid_project_key(s) {
        Ok(())
    } else {
        Err(MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Project,
            "keys_project_key_invalid_format",
        )
        .with_param("key", s)
        .build())
    }
}

/// A validated project key that is known at compile-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstProjectKey(&'static str);

impl ConstProjectKey {
    /// Creates a new `ConstProjectKey` from a validated literal.
    /// Panics at compile-time if the key is invalid.
    ///
    /// Not part of the public API: use the `project_key!` macro instead,
    /// which wraps this in a `const { }` block so invalid keys are caught
    /// at compile-time rather than only when the code path runs.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new(key: &'static str) -> Self {
        const_assert!(is_valid_project_key(key), "Invalid ProjectKey literal");
        Self(key)
    }

    /// Returns the string slice.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Display for ConstProjectKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PartialEq<&str> for ConstProjectKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ConstProjectKey> for &str {
    fn eq(&self, other: &ConstProjectKey) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for ConstProjectKey {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstProjectKey> for String {
    fn eq(&self, other: &ConstProjectKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ShareableString> for ConstProjectKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstProjectKey> for ShareableString {
    fn eq(&self, other: &ConstProjectKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialEq<ProjectKey> for ConstProjectKey {
    fn eq(&self, other: &ProjectKey) -> bool {
        self.0 == other.as_str()
    }
}

impl PartialEq<ConstProjectKey> for ProjectKey {
    fn eq(&self, other: &ConstProjectKey) -> bool {
        self.as_str() == other.0
    }
}

impl PartialOrd<&str> for ConstProjectKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(*other)
    }
}

impl PartialOrd<ConstProjectKey> for &str {
    fn partial_cmp(&self, other: &ConstProjectKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.0)
    }
}

impl PartialOrd<String> for ConstProjectKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstProjectKey> for String {
    fn partial_cmp(&self, other: &ConstProjectKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<ShareableString> for ConstProjectKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstProjectKey> for ShareableString {
    fn partial_cmp(&self, other: &ConstProjectKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl PartialOrd<ProjectKey> for ConstProjectKey {
    fn partial_cmp(&self, other: &ProjectKey) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ConstProjectKey> for ProjectKey {
    fn partial_cmp(&self, other: &ConstProjectKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.0)
    }
}

impl From<ConstProjectKey> for ProjectKey {
    fn from(value: ConstProjectKey) -> Self {
        Self {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<&ConstProjectKey> for ProjectKey {
    fn from(value: &ConstProjectKey) -> Self {
        Self {
            key: ShareableString::from(value.0),
        }
    }
}

impl From<ConstProjectKey> for ShareableString {
    fn from(value: ConstProjectKey) -> Self {
        Self::from(value.0)
    }
}

impl From<&ConstProjectKey> for ShareableString {
    fn from(value: &ConstProjectKey) -> Self {
        Self::from(value.0)
    }
}

/// A validated project key.
///
/// Keys are either a project name or `@scope/name`. Both scope and name have
/// 1-64 characters, start with lowercase a-z, and contain only lowercase a-z,
/// digits 0-9, underscores, and hyphens. Windows reserved device names are
/// rejected on every platform. Prefixes and `true`/`false` are allowed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectKey {
    /// The underlying validated key string.
    key: ShareableString,
}

impl ProjectKey {
    /// Creates a new `ProjectKey` from a `ShareableString`.
    ///
    /// # Errors
    ///
    /// Returns a localized error message if the key is invalid.
    pub fn new(key: ShareableString) -> Result<Self, Message> {
        validate_key(&key)?;
        Ok(Self { key })
    }

    /// Creates a new `ProjectKey` without validating the key.
    ///
    /// # Safety
    ///
    /// The caller must ensure the string is a name or `@scope/name`, with each
    /// segment having 1-64 characters, starting with lowercase a-z, containing
    /// only lowercase a-z, digits 0-9, underscores, and hyphens, and not being a
    /// Windows reserved device name.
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

impl PartialEq<ShareableString> for ProjectKey {
    fn eq(&self, other: &ShareableString) -> bool {
        self.key.as_ref() == other.as_ref()
    }
}

impl PartialEq<ProjectKey> for ShareableString {
    fn eq(&self, other: &ProjectKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<&str> for ProjectKey {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<ProjectKey> for &str {
    fn eq(&self, other: &ProjectKey) -> bool {
        *self == other.as_str()
    }
}

impl PartialEq<String> for ProjectKey {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialEq<ProjectKey> for String {
    fn eq(&self, other: &ProjectKey) -> bool {
        self.as_str() == other.as_str()
    }
}

impl AsRef<str> for ProjectKey {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl PartialOrd<&str> for ProjectKey {
    fn partial_cmp(&self, other: &&str) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(*other)
    }
}

impl PartialOrd<ShareableString> for ProjectKey {
    fn partial_cmp(&self, other: &ShareableString) -> Option<std::cmp::Ordering> {
        self.key.partial_cmp(other)
    }
}

impl PartialOrd<ProjectKey> for ShareableString {
    fn partial_cmp(&self, other: &ProjectKey) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.as_str())
    }
}

impl PartialOrd<ProjectKey> for &str {
    fn partial_cmp(&self, other: &ProjectKey) -> Option<std::cmp::Ordering> {
        (*self).partial_cmp(other.as_str())
    }
}

impl PartialOrd<String> for ProjectKey {
    fn partial_cmp(&self, other: &String) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl PartialOrd<ProjectKey> for String {
    fn partial_cmp(&self, other: &ProjectKey) -> Option<std::cmp::Ordering> {
        self.as_str().partial_cmp(other.as_str())
    }
}

impl Display for ProjectKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key)
    }
}

impl From<ProjectKey> for ShareableString {
    fn from(value: ProjectKey) -> Self {
        value.key
    }
}

impl From<&ProjectKey> for ShareableString {
    fn from(value: &ProjectKey) -> Self {
        value.key.clone()
    }
}

impl std::borrow::Borrow<str> for ProjectKey {
    fn borrow(&self) -> &str {
        self.key.as_str()
    }
}

impl std::borrow::Borrow<ShareableString> for ProjectKey {
    fn borrow(&self) -> &ShareableString {
        &self.key
    }
}

/// Creates a `ConstProjectKey` from a string literal, validated at compile-time.
/// See [`is_valid_project_key`] for naming rules.
///
/// ```
/// use hrafnix_keys::{ConstProjectKey, ProjectKey, project_key};
///
/// const KEY: ConstProjectKey = project_key!("@ne-test-org/hello-world");
/// let runtime: ProjectKey = KEY.into();
/// assert_eq!(runtime.as_str(), "@ne-test-org/hello-world");
/// ```
///
/// Invalid literals are rejected even in runtime bindings:
///
/// ```compile_fail
/// use hrafnix_keys::project_key;
///
/// let key = project_key!("Invalid");
/// ```
///
/// Scopes require exactly one slash and a scope and name of 1-64 characters each:
///
/// ```compile_fail
/// use hrafnix_keys::project_key;
///
/// let key = project_key!("@scope/name/extra");
/// ```
///
/// Names longer than 64 characters fail to compile:
///
/// ```compile_fail
/// use hrafnix_keys::project_key;
///
/// let key = project_key!(concat!(
///     "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa",
///     "aaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaa", "a"
/// ));
/// ```
///
/// Reserved device names are rejected in both scope and name:
///
/// ```compile_fail
/// use hrafnix_keys::project_key;
///
/// let key = project_key!("@con/name");
/// ```
#[macro_export]
macro_rules! project_key {
    ($key:expr) => {
        const {
            #[allow(clippy::disallowed_methods)]
            $crate::project_key::ConstProjectKey::__new($key)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use hrafnix_message::message::MessageLevel;
    use std::collections::BTreeMap;

    #[test]
    fn character_rules_match_for_const_and_runtime_validation() {
        for text in [
            "a",
            "abc",
            "a123",
            "ab_c",
            "a1_b_2",
            "a_",
            "true",
            "false",
            "hello-world",
            "a-",
            "a--b",
            "a-_b",
        ] {
            assert!(is_valid_project_key(text), "{text}");
            assert_eq!(ProjectKey::new(text.into()).unwrap(), text);
        }
        for text in [
            "", "1abc", "_abc", "-abc", "Abc", "aB", "a b", "a.b", "a/b", "a\n", "a\0", "\u{e9}",
            "a\u{e9}",
        ] {
            assert!(!is_valid_project_key(text), "{text:?}");
            assert!(ProjectKey::new(text.into()).is_err(), "{text:?}");
        }
        for byte in u8::MIN..=u8::MAX {
            let c = char::from(byte);
            let valid =
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-');
            for text in [
                format!("a{c}"),
                format!("@a{c}/name"),
                format!("@scope/a{c}"),
            ] {
                assert_eq!(is_valid_project_key(&text), valid, "{byte}: {text:?}");
                assert_eq!(ProjectKey::new(text.into()).is_ok(), valid, "{byte}");
            }
            for text in [
                format!("{c}name"),
                format!("@{c}scope/name"),
                format!("@scope/{c}name"),
            ] {
                assert_eq!(
                    is_valid_project_key(&text),
                    byte.is_ascii_lowercase(),
                    "{byte}: {text:?}"
                );
                assert_eq!(
                    ProjectKey::new(text.into()).is_ok(),
                    byte.is_ascii_lowercase(),
                    "{byte}"
                );
            }
        }
    }

    #[test]
    fn scoped_keys_preserve_the_full_identifier() {
        const KEY: ConstProjectKey = project_key!("@ne-test-org/hello-world");
        let runtime: ProjectKey = KEY.into();
        assert_eq!(KEY.as_str(), "@ne-test-org/hello-world");
        assert_eq!(runtime, KEY);
        assert_eq!(runtime.to_string(), "@ne-test-org/hello-world");
        for text in [
            "@a/b",
            "@ne-test-org/hello-world",
            "@scope123/name456",
            "@p_scope/g_name",
            "@true/false",
            "@a-/b_",
            "@a--b/c__d",
        ] {
            assert!(is_valid_project_key(text), "{text}");
            assert_eq!(ProjectKey::new(text.into()).unwrap(), text);
        }
    }

    #[test]
    fn malformed_scopes_are_rejected() {
        for text in [
            "@",
            "@scope",
            "@scope/",
            "@/name",
            "/name",
            "scope/name",
            "@scope/name/extra",
            "@scope//name",
            "@scope/name/",
            "@@scope/name",
            "@scope/@name",
            "name@scope",
            "@Scope/name",
            "@scope/Name",
            "@1scope/name",
            "@scope/1name",
            "@_scope/name",
            "@scope/_name",
            "@-scope/name",
            "@scope/-name",
            "@scope.name/name",
            "@scope/name.txt",
            "@scope name/name",
            "@scope/name name",
            "@scope\\name",
        ] {
            assert!(!is_valid_project_key(text), "{text}");
            assert!(ProjectKey::new(text.into()).is_err(), "{text}");
        }
    }

    #[test]
    fn each_segment_has_one_to_sixty_four_characters() {
        const MIN_NAME: ConstProjectKey = project_key!("a");
        const MIN_SCOPED: ConstProjectKey = project_key!("@a/b");
        const MAX_NAME: ConstProjectKey = project_key!(concat!(
            "aaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaa"
        ));
        assert_eq!(MIN_NAME.as_str(), "a");
        assert_eq!(MIN_SCOPED.as_str(), "@a/b");
        assert_eq!(MAX_NAME.as_str().len(), 64);
        for scope_length in [0, 1, 63, 64, 65] {
            let scope = "a".repeat(scope_length);
            let valid_scope = (1..=64).contains(&scope_length);
            assert_eq!(is_valid_project_key(&scope), valid_scope, "{scope_length}");
            assert_eq!(ProjectKey::new(scope.clone().into()).is_ok(), valid_scope);
            for name_length in [0, 1, 63, 64, 65] {
                let name = "b".repeat(name_length);
                let key = format!("@{scope}/{name}");
                let valid = valid_scope && (1..=64).contains(&name_length);
                assert_eq!(
                    is_valid_project_key(&key),
                    valid,
                    "{scope_length}/{name_length}"
                );
                assert_eq!(ProjectKey::new(key.into()).is_ok(), valid);
            }
        }
    }

    #[test]
    fn reserved_device_names_are_rejected_in_both_segments() {
        for name in [
            "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
            "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
        ] {
            for key in [
                name.to_owned(),
                format!("@{name}/project"),
                format!("@scope/{name}"),
            ] {
                assert!(!is_valid_project_key(&key), "{key}");
                let error = ProjectKey::new(key.clone().into()).unwrap_err();
                assert_eq!(
                    error.translate_data().message_key().as_str(),
                    "keys_project_key_invalid_format"
                );
                assert_eq!(error.translate_data().message_params()["key"], key);
            }
            for key in [
                format!("{name}-project"),
                format!("{name}_project"),
                format!("@{name}-scope/{name}-project"),
            ] {
                assert!(is_valid_project_key(&key), "{key}");
                assert!(ProjectKey::new(key.into()).is_ok());
            }
        }
        for key in [
            "console",
            "auxiliary",
            "null",
            "com0",
            "com10",
            "lpt0",
            "lpt10",
            "true",
            "false",
        ] {
            assert!(is_valid_project_key(key), "{key}");
        }
    }

    #[test]
    fn other_platform_restricted_names_and_characters_are_rejected() {
        for name in [
            ".",
            "..",
            "name.",
            "name ",
            "a:b",
            "a?b",
            "a*b",
            "a\\b",
            "name\0",
            "clock$",
            "conin$",
            "conout$",
            "com\u{b9}",
            "com\u{b2}",
            "lpt\u{b3}",
            "CON",
            "PRN",
            "AUX",
            "NUL",
        ] {
            for key in [
                name.to_owned(),
                format!("@{name}/project"),
                format!("@scope/{name}"),
            ] {
                assert!(!is_valid_project_key(&key), "{key:?}");
                assert!(ProjectKey::new(key.into()).is_err());
            }
        }
    }

    #[test]
    fn all_single_letter_prefixes_are_allowed() {
        const PREFIXED: ConstProjectKey = project_key!("p_project123");
        const TRUE: ConstProjectKey = project_key!("true");
        const FALSE: ConstProjectKey = project_key!("false");
        for letter in 'a'..='z' {
            let text = format!("{letter}_project123");
            assert!(is_valid_project_key(&text));
            assert_eq!(ProjectKey::new(text.clone().into()).unwrap(), text);
        }
        assert_eq!(PREFIXED, "p_project123");
        assert_eq!(TRUE, "true");
        assert_eq!(FALSE, "false");
    }

    #[test]
    fn invalid_keys_return_localized_project_errors() {
        for (text, key) in [
            ("", "keys_project_key_empty"),
            ("Invalid", "keys_project_key_invalid_format"),
            ("a.b", "keys_project_key_invalid_format"),
            ("@scope/", "keys_project_key_invalid_format"),
        ] {
            let error = ProjectKey::new(text.into()).unwrap_err();
            assert_eq!(error.level(), MessageLevel::Error);
            assert_eq!(error.category(), MessageCategory::Project);
            assert_eq!(error.translate_data().message_key().as_str(), key);
            if !text.is_empty() {
                assert_eq!(error.translate_data().message_params()["key"], text);
            }
        }
        assert_eq!(MessageCategory::Project.to_string(), "Project");
    }

    #[test]
    fn runtime_and_const_keys_support_string_comparisons() {
        let runtime = ProjectKey::new("key".into()).unwrap();
        let literal = project_key!("key");
        let shared = ShareableString::new("key");
        let string = String::from("key");
        assert_eq!(runtime, shared);
        assert_eq!(shared, runtime);
        assert_eq!(runtime, "key");
        assert_eq!("key", runtime);
        assert_eq!(runtime, string);
        assert_eq!(string, runtime);
        assert_eq!(literal, runtime);
        assert_eq!(runtime, literal);
        assert_eq!(literal, shared);
        assert_eq!(shared, literal);
        assert_eq!(literal, "key");
        assert_eq!("key", literal);
        assert_eq!(literal, string);
        assert_eq!(string, literal);
        assert!(runtime >= shared);
        assert!(shared <= runtime);
        assert!(runtime >= "key");
        assert!("key" <= runtime);
        assert!(runtime >= string);
        assert!(string <= runtime);
        assert!(literal >= runtime);
        assert!(runtime <= literal);
        assert!(literal >= shared);
        assert!(shared <= literal);
        assert!(literal >= "key");
        assert!("key" <= literal);
        assert!(literal >= string);
        assert!(string <= literal);
        assert!(project_key!("alpha") < project_key!("beta"));
    }

    #[test]
    fn conversions_and_accessors_preserve_shared_strings() {
        const KEY: ConstProjectKey = project_key!("@ne-test-org/hello-world");
        let runtime: ProjectKey = KEY.into();
        let from_reference: ProjectKey = (&KEY).into();
        assert_eq!(runtime, from_reference);
        assert_eq!(runtime.as_ref(), KEY.as_str());
        assert_eq!(runtime.to_string(), KEY.to_string());
        assert!(runtime.starts_with("@ne-test-org/"));
        assert!(!runtime.starts_with("other"));
        assert_eq!(
            runtime.current_blake3_hash(),
            runtime.as_shareable_string().current_blake3_hash()
        );
        let shared: ShareableString = (&runtime).into();
        assert!(shared.ptr_eq(runtime.as_shareable_string()));
        let owned: ShareableString = runtime.into();
        assert!(owned.ptr_eq(&shared));
        assert_eq!(ShareableString::from(KEY), shared);
        assert_eq!(ShareableString::from(&KEY), shared);
        let keys = BTreeMap::from([(from_reference, 42)]);
        assert_eq!(keys.get(KEY.as_str()), Some(&42));
        assert_eq!(keys.get(&shared), Some(&42));
    }

    #[test]
    #[should_panic(expected = "Invalid ProjectKey literal")]
    fn invalid_const_key_is_rejected() {
        #[allow(clippy::disallowed_methods)]
        let _ = ConstProjectKey::__new("Invalid");
    }
}
