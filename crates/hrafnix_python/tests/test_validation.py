import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import Diagnostic, HrafnixError, Project


class ValidationTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_model_validation_modes_and_filename_errors(self):
        # Why: Validation should accept all supported modes, reject unknown modes, and enforce single-segment model filenames.

        # Verify all supported validation modes succeed on a new model.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        for mode in ("save", "structure", "expression", "full"):
            with self.subTest(mode=mode):
                self.assertEqual(model.validate(mode), [])
        self.assertEqual(model.validate(), [])

        # Verify unknown validation modes and nested filenames raise errors.
        with self.assertRaises(ValueError):
            model.validate("unknown")  # type: ignore
        with self.assertRaises(HrafnixError):
            project.open_model("nested/example.hxm")

    def test_validation_returns_structured_diagnostics(self):
        # Why: Expression validation failures should surface structured Diagnostic metadata while structural validation passes.

        # Save a model, inject a failing constraint into its JSON, and reload.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.save()
        path = Path(model.file_path)
        definition = json.loads(path.read_text(encoding="utf-8"))
        definition["model"]["constraint_definition"] = [
            {"expression": "false", "message": "Capacity is exceeded."}
        ]
        path.write_text(json.dumps(definition), encoding="utf-8")
        model.reload()

        # Verify structure mode passes while full validation reports the structured diagnostic.
        self.assertEqual(model.validate("structure"), [])
        (diagnostic,) = model.validate()
        self.assertIsInstance(diagnostic, Diagnostic)
        self.assertEqual(
            diagnostic.key, "expression_engine_evaluation_constraint_failed"
        )
        self.assertEqual(diagnostic.level, "error")
        self.assertEqual(diagnostic.file_path, str(path))
        self.assertIn("Capacity is exceeded.", diagnostic.message)
        self.assertFalse(model.is_dirty)

    def test_diagnostics_identify_offending_item(self):
        # Why: Validation diagnostics should pinpoint the exact global setting or component parameter that violated a constraint.

        # Set an invalid global setting value and verify item_path and diagnostic metadata.
        model = Project.create(self.root, "example").open_model("paths.hxm")
        settings = model.global_settings()
        settings["g_time_step"] = "0.0"
        model.update_global_settings(settings)
        diagnostic = next(d for d in model.validate() if d.item_path)
        self.assertEqual(diagnostic.item_path, "g_time_step")
        self.assertEqual(
            diagnostic.key, "expression_engine_evaluation_value_not_above_minimum"
        )
        self.assertEqual(diagnostic.category, "Expression Evaluation")
        self.assertEqual(diagnostic.occurrence_count, 1)
        self.assertIn("0.0", diagnostic.extra_detail or "")
        self.assertIn("must be greater than", diagnostic.message)

        # Reset global settings, set an invalid component parameter, and verify object_path and item_path.
        settings.reset_to_defaults()
        model.update_global_settings(settings)
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        mass.parameters["p_mass"] = 0.0
        model.update_component(mass)
        diagnostic = next(d for d in model.validate() if d.item_path)
        self.assertEqual(
            (diagnostic.object_path, diagnostic.item_path),
            ("mass", "p_mass"),
        )
