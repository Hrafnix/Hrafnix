//! Public metadata and decoration conversions, edits, and string interning.

use hrafnix_gui_common::{Icon, constant, editable};
use hrafnix_shareable_string::SharedStringStore;

#[test]
fn component_metadata_preserves_paths_and_edits_independently() {
    for path in [
        "",
        "../icons/missing \u{3b1}.svg",
        r"C:\icons\missing.png",
        " spaced ",
    ] {
        let original = constant::GuiMetadata::new(
            constant::Dimension::new(0, u16::MAX),
            Icon::File(path.into()),
        );
        let mut edited = editable::GuiMetadata::from(original.clone());
        assert_eq!(edited.icon(), &Icon::File(path.into()));
        assert_eq!(edited.dimensions(), editable::Dimension::new(0, u16::MAX));
        assert_eq!(constant::GuiMetadata::from(edited.clone()), original);

        edited.set_dimensions(editable::Dimension::new(123, 456));
        edited.set_icon(Icon::File("new.svg".into()));
        let updated = constant::GuiMetadata::from(edited);
        assert_eq!(updated.dimensions(), constant::Dimension::new(123, 456));
        assert_eq!(updated.icon(), &Icon::File("new.svg".into()));
        assert_eq!(original.icon(), &Icon::File(path.into()));
        assert_eq!(original.dimensions(), constant::Dimension::new(0, u16::MAX));
    }
}

#[test]
fn builtin_icon_references_preserve_conversions_and_can_be_edited() {
    let original = constant::GuiMetadata::new(constant::Dimension::new(10, 20), Icon::Builtin);
    let mut edited = editable::GuiMetadata::from(original.clone());
    assert_eq!(edited.icon(), &Icon::Builtin);
    assert_eq!(constant::GuiMetadata::from(edited.clone()), original);
    edited.set_icon(Icon::File("custom.svg".into()));
    assert_eq!(
        constant::GuiMetadata::from(edited).icon(),
        &Icon::File("custom.svg".into())
    );
    assert_eq!(original.icon(), &Icon::Builtin);
}

#[test]
fn port_metadata_preserves_coordinates_without_clamping_and_edits_independently() {
    let original = constant::PortGuiMetadata::new(constant::PortLocation::new(u16::MAX, 0));
    let mut edited = editable::PortGuiMetadata::from(original);
    assert_eq!(edited.location(), editable::PortLocation::new(u16::MAX, 0));
    assert_eq!(constant::PortGuiMetadata::from(edited), original);

    edited.set_location(editable::PortLocation::new(0, u16::MAX));
    let updated = constant::PortGuiMetadata::from(edited);
    assert_eq!(updated.location(), constant::PortLocation::new(0, u16::MAX));
    assert_eq!(
        original.location(),
        constant::PortLocation::new(u16::MAX, 0)
    );
}

#[test]
fn background_decorations_preserve_all_fields_and_edit_independently() {
    let original = constant::BackgroundDecoration::new(
        " frame \u{3b1} ".into(),
        constant::Position::new(i32::MIN, i32::MAX),
        constant::Dimension::new(0, u16::MAX),
        constant::BackgroundDecorationKind::Frame,
    );
    let mut edited = editable::BackgroundDecoration::from(original.clone());
    assert_eq!(edited.id().as_str(), original.id().as_str());
    assert_eq!(
        edited.position(),
        editable::Position::new(i32::MIN, i32::MAX)
    );
    assert_eq!(edited.dimensions(), editable::Dimension::new(0, u16::MAX));
    assert_eq!(edited.kind(), &editable::BackgroundDecorationKind::Frame);
    assert_eq!(
        constant::BackgroundDecoration::from(edited.clone()),
        original
    );

    edited.set_id("edited".into());
    edited.set_position(editable::Position::new(12, -34));
    edited.set_dimensions(editable::Dimension::new(56, 78));
    edited.set_kind(editable::BackgroundDecorationKind::Frame);
    let updated = constant::BackgroundDecoration::from(edited);
    assert_eq!(updated.id().as_str(), "edited");
    assert_eq!(updated.position(), constant::Position::new(12, -34));
    assert_eq!(updated.dimensions(), constant::Dimension::new(56, 78));
    assert_eq!(updated.kind(), &constant::BackgroundDecorationKind::Frame);
    assert_eq!(original.id().as_str(), " frame \u{3b1} ");
    assert_eq!(
        original.position(),
        constant::Position::new(i32::MIN, i32::MAX)
    );
    assert_eq!(original.dimensions(), constant::Dimension::new(0, u16::MAX));
}

#[test]
fn text_payloads_preserve_values_and_edit_independently() {
    let original = constant::TextDecoration::new(
        " Title \u{3b1}\n ".into(),
        constant::FontSize::new(u16::MAX),
    );
    let mut edited = editable::TextDecoration::from(original.clone());
    assert_eq!(edited.text().as_str(), original.text().as_str());
    assert_eq!(edited.font_size(), editable::FontSize::new(u16::MAX));
    assert_eq!(constant::TextDecoration::from(edited.clone()), original);

    edited.set_text("updated".into());
    edited.set_font_size(editable::FontSize::new(1234));
    let updated = constant::TextDecoration::from(edited);
    assert_eq!(updated.text().as_str(), "updated");
    assert_eq!(updated.font_size().size(), 1234);
    assert_eq!(original.text().as_str(), " Title \u{3b1}\n ");
    assert_eq!(original.font_size().size(), u16::MAX);
}

#[test]
fn image_payloads_preserve_paths_and_every_fit_mode() {
    for (fit, editable_fit) in [
        (constant::ImageFit::Contain, editable::ImageFit::Contain),
        (constant::ImageFit::Cover, editable::ImageFit::Cover),
        (constant::ImageFit::Fill, editable::ImageFit::Fill),
    ] {
        assert_eq!(editable::ImageFit::from(fit), editable_fit);
        assert_eq!(constant::ImageFit::from(editable_fit), fit);
        for path in ["", "../missing \u{3b1}.png", r"C:\missing.png", " spaced "] {
            let original = constant::ImageDecoration::new(path.into(), fit);
            let mut edited = editable::ImageDecoration::from(original.clone());
            assert_eq!(edited.path().as_str(), path);
            assert_eq!(edited.fit(), editable_fit);
            assert_eq!(constant::ImageDecoration::from(edited.clone()), original);

            edited.set_path("updated.png".into());
            edited.set_fit(editable::ImageFit::Cover);
            let updated = constant::ImageDecoration::from(edited);
            assert_eq!(updated.path().as_str(), "updated.png");
            assert_eq!(updated.fit(), constant::ImageFit::Cover);
            assert_eq!(original.path().as_str(), path);
            assert_eq!(original.fit(), fit);
        }
    }
}

#[test]
fn foreground_decorations_preserve_both_payload_variants_and_edit_independently() {
    for kind in [
        constant::ForegroundDecorationKind::Text(constant::TextDecoration::new(
            "Title".into(),
            constant::FontSize::new(1234),
        )),
        constant::ForegroundDecorationKind::Image(constant::ImageDecoration::new(
            "../missing.png".into(),
            constant::ImageFit::Fill,
        )),
    ] {
        let original = constant::ForegroundDecoration::new(
            "label".into(),
            constant::Position::new(i32::MIN, i32::MAX),
            constant::Dimension::new(u16::MAX, 0),
            kind.clone(),
        );
        let mut edited = editable::ForegroundDecoration::from(original.clone());
        assert_eq!(edited.id().as_str(), "label");
        assert_eq!(
            edited.position(),
            editable::Position::new(i32::MIN, i32::MAX)
        );
        assert_eq!(edited.dimensions(), editable::Dimension::new(u16::MAX, 0));
        assert_eq!(
            constant::ForegroundDecorationKind::from(edited.kind().clone()),
            kind
        );
        assert_eq!(
            constant::ForegroundDecoration::from(edited.clone()),
            original
        );

        edited.set_id("updated".into());
        edited.set_position(editable::Position::new(12, -34));
        edited.set_dimensions(editable::Dimension::new(56, 78));
        edited.set_kind(editable::ForegroundDecorationKind::Image(
            editable::ImageDecoration::new("updated.png".into(), editable::ImageFit::Cover),
        ));
        let updated = constant::ForegroundDecoration::from(edited);
        assert_eq!(updated.id().as_str(), "updated");
        assert_eq!(updated.position(), constant::Position::new(12, -34));
        assert_eq!(updated.dimensions(), constant::Dimension::new(56, 78));
        assert_eq!(
            updated.kind(),
            &constant::ForegroundDecorationKind::Image(constant::ImageDecoration::new(
                "updated.png".into(),
                constant::ImageFit::Cover
            ),)
        );
        assert_eq!(original.id().as_str(), "label");
        assert_eq!(
            original.position(),
            constant::Position::new(i32::MIN, i32::MAX)
        );
        assert_eq!(original.dimensions(), constant::Dimension::new(u16::MAX, 0));
        assert_eq!(original.kind(), &kind);
    }
}

#[test]
fn background_laundering_interns_strings_without_changing_values() {
    let store = SharedStringStore::new();
    let interned = store.get("frame");
    let original = constant::BackgroundDecoration::new(
        "frame".into(),
        constant::Position::new(0, 0),
        constant::Dimension::new(10, 20),
        constant::BackgroundDecorationKind::Frame,
    );
    let mut snapshot = original.clone();
    let mut edited = editable::BackgroundDecoration::from(original.clone());
    assert!(!snapshot.id().ptr_eq(&interned));
    assert!(!edited.id().ptr_eq(&interned));
    for _ in 0..2 {
        snapshot.launder(&store);
        edited.launder(&store);
        assert_eq!(snapshot, original);
        assert_eq!(
            constant::BackgroundDecoration::from(edited.clone()),
            original
        );
        assert!(snapshot.id().ptr_eq(&interned));
        assert!(edited.id().ptr_eq(&interned));
    }
}

#[test]
fn foreground_laundering_interns_nested_text_without_changing_values() {
    let store = SharedStringStore::new();
    let id = store.get("label");
    let text = store.get("Title");
    for kind in [
        constant::ForegroundDecorationKind::Text(constant::TextDecoration::new(
            "Title".into(),
            constant::FontSize::new(1234),
        )),
        constant::ForegroundDecorationKind::Image(constant::ImageDecoration::new(
            "../missing.png".into(),
            constant::ImageFit::Contain,
        )),
    ] {
        let original = constant::ForegroundDecoration::new(
            "label".into(),
            constant::Position::new(0, 0),
            constant::Dimension::new(10, 20),
            kind,
        );
        let mut snapshot = original.clone();
        let mut edited = editable::ForegroundDecoration::from(original.clone());
        assert!(!snapshot.id().ptr_eq(&id));
        assert!(!edited.id().ptr_eq(&id));
        if let constant::ForegroundDecorationKind::Text(value) = snapshot.kind() {
            assert!(!value.text().ptr_eq(&text));
        }
        for _ in 0..2 {
            snapshot.launder(&store);
            edited.launder(&store);
            assert_eq!(snapshot, original);
            assert_eq!(
                constant::ForegroundDecoration::from(edited.clone()),
                original
            );
            assert!(snapshot.id().ptr_eq(&id));
            assert!(edited.id().ptr_eq(&id));
            if let constant::ForegroundDecorationKind::Text(value) = snapshot.kind() {
                assert!(value.text().ptr_eq(&text));
            }
            if let editable::ForegroundDecorationKind::Text(value) = edited.kind() {
                assert!(value.text().ptr_eq(&text));
            }
        }
    }
}
