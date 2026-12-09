//! Shared rotation calculations.

use hrafnix_gui_common::{constant, editable};

#[test]
fn all_unsigned_rotations_round_identically_in_both_sets() {
    for degrees in 0..=u16::MAX {
        let expected = (u32::from(degrees).saturating_add(45) / 90 % 4).saturating_mul(90);
        assert_eq!(
            u32::from(constant::Rotation::from_degrees(degrees).degrees()),
            expected
        );
        assert_eq!(
            u32::from(editable::Rotation::from_degrees(degrees).degrees()),
            expected
        );
    }
}
