import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import GlobalSettings, Project


class DatastoreTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_inspect_and_edit_model_global_settings(self):
        # Why: Model global settings should expose canonical defaults, reject unknown keys, and persist value and unit edits.

        # Create a model and verify its default timing settings.
        project = Project.create(self.root, "example")
        project.save()

        model = project.open_model("timing.hxm")
        settings = model.global_settings()
        self.assertIsInstance(settings, GlobalSettings)
        self.assertEqual(settings["g_start_time"], "0.0")
        self.assertEqual(settings["g_stop_time"], "10.0")
        self.assertEqual(settings["g_time_step"], "0.001")
        self.assertEqual(settings.units("g_time_step"), "u_time_second")
        model.save()

        # Verify setting an unknown key raises KeyError without dirtying the model.
        with self.assertRaises(KeyError):
            settings["g_missing"] = "1.0"
        self.assertFalse(model.is_dirty)

        # Update values and units, validate, and verify snapshot reflects the changes.
        settings["g_stop_time"] = "5.0"
        settings["g_time_step"] = "10.0"
        settings.set_units("g_time_step", "u_time_millisecond")
        model.update_global_settings(settings)
        self.assertEqual(model.validate(), [])
        snap = model.snapshot()
        self.assertEqual(snap.global_settings()["g_stop_time"], "5.0")
        self.assertEqual(
            snap.global_settings().units("g_time_step"), "u_time_millisecond"
        )
        model.save()

        # Reopen the model and verify the edited values and units persisted.
        reopened = Project.open(self.root).open_model("timing.hxm")
        self.assertEqual(reopened.global_settings()["g_stop_time"], "5.0")
        self.assertEqual(
            reopened.global_settings().units("g_time_step"), "u_time_millisecond"
        )

    def test_datastore_mapping_protocol_and_typed_values(self):
        # Why: Datastore objects should behave like Python mappings and accept typed numeric values while rejecting NaN.

        # Verify mapping views, fallback lookup, description, and allowed units.
        model = Project.create(self.root, "example").open_model("dict.hxm")
        settings = model.global_settings()
        self.assertEqual(list(settings), settings.keys())
        self.assertEqual(dict(settings.items()), settings.to_dict())
        self.assertEqual(settings.values(), list(settings.to_dict().values()))
        fallback: str = settings.get("missing", "fallback")
        self.assertEqual(fallback, "fallback")
        self.assertIsNone(settings.get("missing"))
        self.assertEqual(settings.description("g_time_step"), "Simulation time step")
        self.assertIn("u_time_millisecond", settings.allowed_units("g_time_step"))
        with self.assertRaises(KeyError):
            settings.allowed_units("missing")

        # Assign Python int/float values, reject NaN, and confirm validation passes.
        settings["g_stop_time"] = 5
        settings["g_time_step"] = 0.25
        self.assertEqual(settings["g_stop_time"], "5.0")
        self.assertEqual(settings["g_time_step"], "0.25")
        with self.assertRaises(ValueError):
            settings["g_time_step"] = float("nan")
        model.update_global_settings(settings)
        self.assertEqual(model.validate(), [])

    def test_datastore_integer_overflow_leaves_value_unchanged(self):
        # Why: Out-of-range Python integers should raise OverflowError without mutating the stored value.

        # Set the maximum valid signed 64-bit integer value.
        model = Project.create(self.root, "example").open_model("integer.hxm")
        settings = model.global_settings()
        key = "g_stop_time"
        settings[key] = 2**63 - 1
        self.assertEqual(settings[key], "9223372036854775807.0")

        # Attempt overflowing assignments and verify the prior value is preserved.
        for value in (2**63 + 1, -(2**63) - 1):
            with self.subTest(value=value), self.assertRaises(OverflowError):
                settings[key] = value
        self.assertEqual(settings[key], "9223372036854775807.0")

    def test_datastore_i64_min_integer_validates(self):
        # Why: Assigning i64::MIN to an integer parameter should format into a valid expression that passes validation.

        # Create a component with an unconstrained integer parameter definition.
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("typed_int.hxc")
        block.save()
        raw = json.loads(Path(block.file_path).read_text(encoding="utf-8"))
        raw["component"]["parameter_definition"] = [
            {
                "key": "p_count",
                "type": "integer",
                "description": "Count",
                "default": "0",
                "constraint": {"type": "none"},
            },
        ]
        Path(block.file_path).write_text(json.dumps(raw), encoding="utf-8")
        block.reload()

        # Assign i64::MIN on a placed instance and verify formatting and validation.
        model = project.open_model("typed_int.hxm")
        instance = model.add_component("typed", block, (0, 0))
        instance.parameters["p_count"] = -(2**63)
        self.assertEqual(instance.parameters["p_count"], "-9223372036854775807 - 1")
        model.update_component(instance)
        self.assertEqual(model.validate(), [])

    def test_datastore_separator_description(self):
        # Why: Separator items in parameter definitions should expose their item kind and description metadata.

        # Create a component containing a separator parameter definition.
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("separator.hxc")
        block.save()
        raw = json.loads(Path(block.file_path).read_text(encoding="utf-8"))
        raw["component"]["parameter_definition"] = [
            {
                "key": "p_section",
                "type": "separator",
                "description": "Integer bounds",
            },
        ]
        Path(block.file_path).write_text(json.dumps(raw), encoding="utf-8")
        block.reload()

        # Place the component and inspect the separator's kind and description.
        model = project.open_model("separator.hxm")
        instance = model.add_component("sep", block, (0, 0))
        self.assertEqual(instance.parameters.item_kind("p_section"), "separator")
        self.assertEqual(instance.parameters.description("p_section"), "Integer bounds")

    def test_datastore_scalar_views_follow_definition_order(self):
        # Why: Datastore views (items, values, to_dict) should preserve the canonical parameter definition order.

        # Place a builtin component and compare all mapping views against keys().
        model = Project.create(self.root, "example").open_model("order.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        parameters = mass.parameters
        expected = [(key, parameters[key]) for key in parameters.keys()]
        self.assertEqual(parameters.items(), expected)
        self.assertEqual(parameters.values(), [value for _, value in expected])
        self.assertEqual(list(parameters.to_dict().items()), expected)
