/// Canonicalize a given f64 value to ensure that `-0.0` is converted to `0.0`.
#[inline]
#[must_use]
pub const fn canonicalize_f64(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Maps a finite `f64` to a `u64` whose natural order matches numerical order.
///
/// Negative and positive zero both map to the same value.
#[must_use]
pub const fn f64_to_ordered_bits(value: f64) -> u64 {
    let bits = canonicalize_f64(value).to_bits();
    if (bits >> 63) != 0 {
        !bits
    } else {
        bits ^ (1_u64 << 63)
    }
}

#[cfg(test)]
mod tests {
    use super::canonicalize_f64;

    #[test]
    fn canonicalizes_negative_zero() {
        let result = canonicalize_f64(-0.0);

        assert_eq!(result.to_bits(), 0.0f64.to_bits());
        assert!(!result.is_sign_negative());
    }

    #[test]
    fn preserves_nonzero_values() {
        assert_eq!(canonicalize_f64(42.5).to_bits(), 42.5f64.to_bits());
        assert_eq!(canonicalize_f64(-42.5).to_bits(), (-42.5f64).to_bits());
    }
}
