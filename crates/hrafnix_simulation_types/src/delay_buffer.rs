//! Bounded, fallible buffer allocation helpers for simulation components.

use hrafnix_message::message::{MessageBuilder, MessageCategory, MessageLevel};
use hrafnix_message::message_collector::MessageCollector;

/// Maximum byte size allowed for a single delay history buffer (128 MiB).
pub const MAX_DELAY_BUFFER_BYTES: usize = 128 * 1024 * 1024;
/// Maximum number of `f64` samples allowed in a single delay history buffer.
pub const MAX_DELAY_BUFFER_SAMPLES: usize = MAX_DELAY_BUFFER_BYTES / std::mem::size_of::<f64>();

/// Builds the initialization error reported when a delay history buffer cannot be allocated.
fn delay_buffer_allocation_error() -> MessageCollector {
    let mut errors = MessageCollector::new();
    errors.push(
        MessageBuilder::new(
            MessageLevel::Error,
            MessageCategory::Component,
            "simulation_delay_buffer_allocation_failed",
        )
        .build(),
    );
    errors
}

/// Converts a non-negative finite `f64` below `2^53` to `usize` (truncating toward zero)
/// without `as` casts.
fn f64_to_bounded_usize(value: f64) -> Option<usize> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    if value < 1.0 {
        return Some(0);
    }
    let bits = value.to_bits();
    let exp = ((bits >> 52) & 0x7FF).checked_sub(1023)?;
    let shift = 52_u64.checked_sub(exp)?;
    let mantissa = (bits & ((1_u64 << 52).saturating_sub(1))) | (1_u64 << 52);
    let integer_part = mantissa >> shift;
    usize::try_from(integer_part).ok()
}

/// Validates `sample_count_f` and fallibly allocates a delay history buffer filled with `initial`.
///
/// # Errors
///
/// Returns a [`MessageCollector`] with `simulation_delay_buffer_allocation_failed` if
/// `sample_count_f` is non-finite, negative, exceeds [`MAX_DELAY_BUFFER_SAMPLES`] or `isize::MAX`
/// bytes, or cannot be reserved in memory.
pub fn allocate_delay_buffer(
    sample_count_f: f64,
    initial: f64,
) -> Result<Vec<f64>, MessageCollector> {
    let Some(sample_count) =
        f64_to_bounded_usize(sample_count_f).filter(|&count| count <= MAX_DELAY_BUFFER_SAMPLES)
    else {
        return Err(delay_buffer_allocation_error());
    };
    let byte_size = sample_count
        .checked_mul(std::mem::size_of::<f64>())
        .filter(|&bytes| {
            bytes <= MAX_DELAY_BUFFER_BYTES
                && usize::try_from(isize::MAX).is_ok_and(|limit| bytes <= limit)
        });
    if byte_size.is_none() {
        return Err(delay_buffer_allocation_error());
    }

    let mut buffer = Vec::new();
    buffer
        .try_reserve_exact(sample_count)
        .map_err(|_| delay_buffer_allocation_error())?;
    buffer.resize(sample_count, initial);
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_valid_buffer_filled_with_initial_value() {
        assert_eq!(allocate_delay_buffer(0.0, 1.0).unwrap(), Vec::<f64>::new());
        assert_eq!(allocate_delay_buffer(0.9, 1.0).unwrap(), Vec::<f64>::new());
        assert_eq!(allocate_delay_buffer(1.0, 3.0).unwrap(), vec![3.0]);
        assert_eq!(allocate_delay_buffer(4.0, 2.5).unwrap(), vec![2.5; 4]);
    }

    #[test]
    fn rejects_invalid_and_oversized_counts() {
        let just_over = f64::from(u32::try_from(MAX_DELAY_BUFFER_SAMPLES + 1).unwrap());
        for bad in [-1.0, f64::NAN, f64::INFINITY, just_over, 1e20] {
            let errors = allocate_delay_buffer(bad, 0.0).unwrap_err();
            assert_eq!(
                errors.first().unwrap().translate_data().message_key(),
                "simulation_delay_buffer_allocation_failed"
            );
        }
    }
}
