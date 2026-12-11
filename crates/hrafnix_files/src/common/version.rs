use crate::common::error::newer_hrafnix_required_error;
use camino::Utf8Path;
use hrafnix_domain::minimum_version::MinimumVersion;
use hrafnix_message::message::Message;

/// Rejects a loaded file whose derived requirement is newer than this Hrafnix build.
pub(crate) fn ensure_version_supported(
    path: &Utf8Path,
    required: MinimumVersion,
) -> Result<(), Message> {
    if required.is_newer_than(MinimumVersion::CURRENT) {
        Err(newer_hrafnix_required_error(path, required))
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::ensure_version_supported;
    use camino::Utf8Path;
    use hrafnix_domain::minimum_version::MinimumVersion;

    #[test]
    fn requirements_up_to_the_current_version_are_supported() {
        let path = Utf8Path::new("/project/models/example.hxm");
        assert_eq!(
            ensure_version_supported(path, MinimumVersion::new(0, 0)),
            Ok(())
        );
        assert_eq!(
            ensure_version_supported(path, MinimumVersion::CURRENT),
            Ok(())
        );
        let error =
            ensure_version_supported(path, MinimumVersion::new(u16::MAX, u16::MAX)).unwrap_err();
        let params = error.translate_data().message_params();
        assert_eq!(params["required"], "65535.65535");
        assert_eq!(params["current"], MinimumVersion::CURRENT.to_string());
        assert_eq!(params["path"], path.as_str());
    }
}
