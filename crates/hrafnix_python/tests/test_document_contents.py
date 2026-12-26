import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    BackgroundDecoration,
    Constraint,
    ForegroundDecoration,
    HrafnixError,
    Project,
    Translations,
)


class DocumentContentsTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_edit_constraints_for_models_and_components(self):
        # Why: Both models and components should evaluate, update, snapshot, and persist constraint definitions.
        project = Project.create(self.root, "example")
        project.save()

        for kind, filename in (("model", "rules.hxm"), ("component", "rules.hxc")):
            with self.subTest(kind=kind):
                # Add a failing constraint and confirm validation reports its message.
                doc = getattr(project, f"open_{kind}")(filename)
                constraint = Constraint("false", "Must hold.")
                doc.update_constraints([constraint])
                self.assertEqual(doc.constraints(), [constraint])
                diagnostics = doc.validate()
                self.assertTrue(
                    any("Must hold." in item.message for item in diagnostics)
                )

                # Update the constraint to pass and verify validation succeeds.
                (fetched,) = doc.constraints()
                self.assertEqual(fetched.expression, "false")
                self.assertIn("Constraint(", repr(fetched))
                self.assertNotEqual(fetched, "not a constraint")
                fetched.expression = "true"
                fetched.message = "Always holds."
                doc.update_constraints((fetched,))
                self.assertEqual(doc.validate(), [])

                # Verify the updated constraint appears in snapshots.
                snap = doc.snapshot()
                self.assertEqual(snap.constraints(), [fetched])

                # Save and reopen to confirm persistence on disk.
                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(reopened.constraints(), [fetched])

    def test_edit_translations_for_models_and_components(self):
        # Why: Translation tables should be editable, snapshotted, and persisted for both models and components.
        project = Project.create(self.root, "example")
        project.save()

        for kind, filename in (("model", "i18n.hxm"), ("component", "i18n.hxc")):
            with self.subTest(kind=kind):
                # Set the base language and add a translated entry.
                doc = getattr(project, f"open_{kind}")(filename)
                translations = doc.translations()
                self.assertIsInstance(translations, Translations)
                translations.language = "en"
                translations.set_entry("Hello", "de", "Hallo")
                doc.update_translations(translations)
                self.assertEqual(doc.translations(), translations)

                # Verify snapshots capture the updated translations.
                snap = doc.snapshot()
                self.assertEqual(snap.translations(), translations)

                # Save and reopen to confirm persistence on disk.
                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(reopened.translations(), translations)

    def test_edit_foreground_and_background_decorations(self):
        # Why: Foreground and background decorations should enforce unique IDs, support full CRUD, and persist across saves.
        project = Project.create(self.root, "example")
        project.save()

        # Verify invalid image fit modes are rejected on construction.
        with self.assertRaises(ValueError):
            ForegroundDecoration.from_image("bad", (0, 0), (10, 10), "a.png", "stretch")  # type: ignore

        for kind, filename in (("model", "decor.hxm"), ("component", "decor.hxc")):
            with self.subTest(kind=kind):
                # Add text, image, and frame decorations and verify duplicate IDs fail.
                doc = getattr(project, f"open_{kind}")(filename)
                label = doc.add_foreground_decoration(
                    ForegroundDecoration.from_text(
                        "title", (10, 20), (100, 30), "Oscillator", 1400
                    )
                )
                diagram = doc.add_foreground_decoration(
                    ForegroundDecoration.from_image(
                        "diagram", (10, 60), (80, 40), "diagram.png", "cover"
                    )
                )
                frame = doc.add_background_decoration(
                    BackgroundDecoration.from_frame("box", (0, 0), (200, 120))
                )

                with self.assertRaises(HrafnixError):
                    doc.add_background_decoration(
                        BackgroundDecoration.from_frame("title", (0, 0), (10, 10))
                    )

                self.assertEqual(doc.foreground_decoration("title"), label)
                self.assertEqual(doc.foreground_decoration("diagram"), diagram)
                self.assertEqual(doc.background_decoration("box"), frame)
                self.assertEqual(label.kind, "text")
                self.assertEqual(label.font_size, 1400)
                self.assertEqual(diagram.kind, "image")
                self.assertEqual(diagram.image_path, "diagram.png")
                self.assertEqual(frame.kind, "frame")
                self.assertIn("ForegroundDecoration.from_text(", repr(label))
                self.assertIn("BackgroundDecoration.from_frame(", repr(frame))
                self.assertNotEqual(label, "not a decoration")
                self.assertNotEqual(frame, "not a decoration")

                # Update and rename the foreground text and image decorations.
                label.position = (12, 24)
                label.dimensions = (110, 32)
                label.text = "Spring-Mass"
                label.font_size = 1600
                doc.update_foreground_decoration(label)
                doc.rename_foreground_decoration("title", "heading")
                self.assertEqual(
                    doc.foreground_decoration("heading").text, "Spring-Mass"
                )
                diagram.image_path = "updated.png"
                diagram.image_fit = "fill"
                doc.update_foreground_decoration(diagram)
                self.assertEqual(
                    doc.foreground_decoration("diagram").image_path, "updated.png"
                )

                # Update and rename the background frame decoration.
                frame.position = (5, 5)
                frame.dimensions = (220, 140)
                doc.update_background_decoration(frame)
                doc.rename_background_decoration("box", "panel")
                self.assertEqual(
                    doc.background_decoration("panel").dimensions, (220, 140)
                )

                # Verify snapshots reflect both foreground and background decoration IDs.
                snap = doc.snapshot()
                self.assertEqual(
                    [d.id for d in snap.foreground_decorations()],
                    ["heading", "diagram"],
                )
                self.assertEqual(
                    [d.id for d in snap.background_decorations()], ["panel"]
                )

                # Save and reopen to confirm decoration properties persist.
                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(
                    reopened.foreground_decoration("diagram").image_fit, "fill"
                )
                self.assertEqual(
                    reopened.background_decoration("panel").position, (5, 5)
                )

                # Remove decorations and confirm they are deleted.
                removed_fg = doc.remove_foreground_decoration("diagram")
                self.assertEqual(removed_fg.id, "diagram")
                removed_bg = doc.remove_background_decoration("panel")
                self.assertEqual(removed_bg.id, "panel")
                self.assertEqual(doc.background_decorations(), [])
