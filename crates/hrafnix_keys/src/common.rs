/// Reserved keyword strings that are not valid as bare `StoreKey` values.
pub(crate) const KEY_WORDS: [&str; 2] = ["true", "false"];

/// Checks for a lowercase ASCII first letter followed by lowercase letters,
/// digits, underscores, and optionally hyphens.
#[allow(
    clippy::indexing_slicing,
    reason = "All indexed access is guarded by explicit length and loop-bound checks."
)]
pub(crate) const fn is_valid_key_characters(bytes: &[u8], allow_hyphens: bool) -> bool {
    if bytes.is_empty() || !bytes[0].is_ascii_lowercase() {
        return false;
    }

    let mut i = 1;
    while i < bytes.len() {
        let c = bytes[i];
        if !(c.is_ascii_lowercase()
            || c.is_ascii_digit()
            || c == b'_'
            || (allow_hyphens && c == b'-'))
        {
            return false;
        }
        i = i.saturating_add(1);
    }
    true
}

/// Validates a portable filesystem name segment: 1-64 characters, starting with
/// lowercase ASCII `a-z`, containing only `a-z`, `0-9`, `_`, and `-`, and not a
/// Windows reserved device name.
pub(crate) const fn is_valid_file_name_segment(bytes: &[u8]) -> bool {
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

/// Validates a portable file name of the form `<stem>.<extension>`, where `<stem>`
/// satisfies [`is_valid_file_name_segment`].
#[allow(
    clippy::indexing_slicing,
    reason = "All indexed access is guarded by explicit length and loop-bound checks."
)]
pub(crate) const fn is_valid_file_name_with_extension(s: &str, extension: &str) -> bool {
    let s_bytes = s.as_bytes();
    let ext_bytes = extension.as_bytes();
    if ext_bytes.is_empty() {
        return false;
    }
    let suffix_len = ext_bytes.len().saturating_add(1);
    if s_bytes.len() <= suffix_len {
        return false;
    }

    let stem_len = s_bytes.len().saturating_sub(suffix_len);
    let (stem, dot_and_ext) = s_bytes.split_at(stem_len);
    let Some((&b'.', actual_ext)) = dot_and_ext.split_first() else {
        return false;
    };

    let mut i = 0;
    while i < ext_bytes.len() {
        if actual_ext[i] != ext_bytes[i] {
            return false;
        }
        i = i.saturating_add(1);
    }

    is_valid_file_name_segment(stem)
}

/// Returns `true` if `s` is a non-empty key that starts with `prefix` and whose
/// remaining characters satisfy the standard key rules (first char `a-z`, rest
/// `a-z | 0-9 | _`). When `prefix` is empty, the key must also not match any
/// reserved keyword in [`KEY_WORDS`] or start with `a_` through `z_`.
#[allow(
    clippy::indexing_slicing,
    reason = "All indexed access is guarded by explicit length and loop-bound checks."
)]
pub(crate) const fn is_valid_key_with_prefix(s: &str, prefix: &str) -> bool {
    let s_bytes = s.as_bytes();
    let prefix_bytes = prefix.as_bytes();

    if s_bytes.len() < prefix_bytes.len() {
        return false;
    }

    let mut i = 0;
    while i < prefix_bytes.len() {
        if s_bytes[i] != prefix_bytes[i] {
            return false;
        }
        i = i.saturating_add(1);
    }

    let (_, remaining) = s_bytes.split_at(prefix_bytes.len());
    if !is_valid_key_characters(remaining, false) {
        return false;
    }

    if prefix_bytes.is_empty() && s_bytes.len() > 1 && s_bytes[1] == b'_' {
        return false;
    }

    if prefix_bytes.is_empty() {
        let mut i = 0;
        while i < KEY_WORDS.len() {
            let keyword = KEY_WORDS[i];
            let keyword_bytes = keyword.as_bytes();
            if s_bytes.len() == keyword_bytes.len() {
                let mut j = 0;
                let mut matches = true;
                while j < keyword_bytes.len() {
                    if s_bytes[j] != keyword_bytes[j] {
                        matches = false;
                        break;
                    }
                    j = j.saturating_add(1);
                }
                if matches {
                    return false;
                }
            }
            i = i.saturating_add(1);
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::is_valid_key_with_prefix;

    #[test]
    fn empty_keys_are_rejected() {
        for prefix in ["", "g_", "p_", "u_", "v_"] {
            assert!(!is_valid_key_with_prefix("", prefix), "{prefix}");
        }
    }

    #[test]
    fn bare_keys_reject_all_single_letter_prefixes() {
        for letter in 'a'..='z' {
            for suffix in ["", "key", "_", "1"] {
                let key = format!("{letter}_{suffix}");
                assert!(!is_valid_key_with_prefix(&key, ""), "{key}");
            }
        }
    }

    #[test]
    fn explicit_prefixes_allow_single_letter_prefixes() {
        for prefix in ["g_", "p_", "u_", "v_"] {
            for letter in 'a'..='z' {
                let key = format!("{prefix}{letter}_key");
                assert!(is_valid_key_with_prefix(&key, prefix), "{key}");
            }
        }
    }

    #[test]
    fn existing_keys_reject_hyphens_and_scopes() {
        for prefix in ["", "g_", "p_", "u_", "v_"] {
            for text in ["hello-world", "@scope/name"] {
                let key = format!("{prefix}{text}");
                assert!(!is_valid_key_with_prefix(&key, prefix), "{key}");
            }
        }
    }
}
