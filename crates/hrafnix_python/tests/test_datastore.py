import math
import sys
import tempfile
import unittest
from pathlib import Path

from hrafnix import GlobalSettings, HrafnixError, ParameterDefinition, Project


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
        block.update_parameter_definition(
            [ParameterDefinition.integer("p_count", "Count")]
        )
        block.save()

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
        block.update_parameter_definition(
            [ParameterDefinition.separator("p_section", "Integer bounds")]
        )
        block.save()

        # Place the component and inspect the separator's kind and description.
        model = project.open_model("separator.hxm")
        instance = model.add_component("sep", block, (0, 0))
        self.assertEqual(instance.parameters.item_kind("p_section"), "separator")
        self.assertEqual(instance.parameters.description("p_section"), "Integer bounds")

    def test_native_definition_metadata_and_rejected_updates(self):
        # Why: Native parameter definitions must preserve kind-specific metadata and reject invalid replacements atomically.

        # Author scalar definitions with a bound that cannot round-trip through a float.
        project = Project.create(self.root, "example")
        block = project.open_component("metadata.hxc")
        definitions = [
            ParameterDefinition.integer("p_count", "Count", minimum=(2**62 + 1, True)),
            ParameterDefinition.boolean(
                "p_enabled", "Enabled", "true", true_description="On"
            ),
            ParameterDefinition.choice(
                "p_mode", "Mode", [("fast", "Fast"), ("slow", "Slow")], "fast"
            ),
            ParameterDefinition.file(
                "p_data", "Data", extension_filter="*.csv", is_input=True
            ),
            ParameterDefinition.folder("p_output", "Output"),
            ParameterDefinition.unit("p_units", "Lengths", "u_length_centimeter"),
        ]
        # Reject a key outside the parameter namespace and save the unchanged definitions.
        block.update_parameter_definition(definitions)
        with self.assertRaises(HrafnixError):
            block.update_parameter_definition(
                [ParameterDefinition.string("invalid_key", "Invalid")]
            )
        self.assertEqual(block.parameter_definition(), definitions)
        block.save()

        # Reload the component from disk and inspect its typed metadata.
        block.reload()
        count, enabled, mode, data, output, units = block.parameter_definition()
        self.assertEqual(count.bounds, ((2**62 + 1, True), None))
        self.assertEqual(enabled.boolean_labels, ("On", "False"))
        self.assertEqual(mode.choices, [("fast", "Fast"), ("slow", "Slow")])
        self.assertEqual(data.extension_filter, "*.csv")
        self.assertTrue(data.is_input)
        self.assertFalse(output.is_input)
        self.assertEqual(units.default, "u_length_centimeter")

    def test_native_structured_definitions_reject_invalid_children(self):
        # Why: Invalid columns and map defaults should raise errors instead of being silently normalized.

        # Try duplicate column keys, a wide default row, and a unitless column in a unit-bearing table.
        number = ParameterDefinition.number("x", "X")
        with self.assertRaisesRegex(ValueError, "duplicate column key"):
            ParameterDefinition.table("p_samples", "Samples", [number, number])
        with self.assertRaisesRegex(ValueError, "default row 0"):
            ParameterDefinition.table(
                "p_samples", "Samples", [number], default_rows=[["1", "2"]]
            )
        with self.assertRaisesRegex(TypeError, "number with units"):
            ParameterDefinition.table_with_units("p_samples", "Samples", [number])

        # Reject table rows supplied as the default for a scalar map field.
        with self.assertRaisesRegex(TypeError, "wrong default value kind"):
            ParameterDefinition.map(
                "p_entries", "Entries", [number], default_entries={"first": [[["1"]]]}
            )

        # Reject a literal unit default from another family; expressions are left to validate().
        with self.assertRaisesRegex(ValueError, "same family"):
            ParameterDefinition.unit(
                "p_unit", "Unit", "u_length_meter", "u_mass_kilogram"
            )
        ParameterDefinition.unit("p_unit", "Unit", "u_length_meter", "p_other")

    def test_native_numeric_definitions_reject_invalid_bounds(self):
        # Why: Inverted or empty numeric ranges should raise ValueError rather than silently normalizing.

        # Reject inverted integer and float ranges.
        with self.assertRaisesRegex(ValueError, "minimum bound"):
            ParameterDefinition.integer(
                "p_count", "Count", minimum=(10, True), maximum=(0, False)
            )
        with self.assertRaisesRegex(ValueError, "minimum bound"):
            ParameterDefinition.number(
                "p_ratio", "Ratio", minimum=(10.0, True), maximum=(0.0, False)
            )
        with self.assertRaisesRegex(ValueError, "minimum bound"):
            ParameterDefinition.number_with_units(
                "p_length",
                "Length",
                "u_length_meter",
                minimum=(5.0, True),
                maximum=(1.0, True),
            )

        # Reject empty equal or adjacent exclusive ranges, while accepting valid singleton and open ranges.
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.integer(
                "p_count", "Count", minimum=(5, False), maximum=(5, True)
            )
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.integer(
                "p_count", "Count", minimum=(1, False), maximum=(2, False)
            )
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.number(
                "p_ratio", "Ratio", minimum=(5.0, False), maximum=(5.0, False)
            )
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.number(
                "p_ratio",
                "Ratio",
                minimum=(1.0, False),
                maximum=(math.nextafter(1.0, math.inf), False),
            )
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.integer("p_count", "Count", minimum=(2**63 - 1, False))
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.integer("p_count", "Count", maximum=(-(2**63), False))
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.number(
                "p_ratio", "Ratio", minimum=(sys.float_info.max, False)
            )
        with self.assertRaisesRegex(ValueError, "empty range"):
            ParameterDefinition.number(
                "p_ratio", "Ratio", maximum=(-sys.float_info.max, False)
            )
        self.assertEqual(
            ParameterDefinition.integer(
                "p_exact", "Exact", minimum=(5, True), maximum=(5, True)
            ).bounds,
            ((5, True), (5, True)),
        )
        self.assertEqual(
            ParameterDefinition.integer(
                "p_open", "Open", minimum=(1, False), maximum=(3, False)
            ).bounds,
            ((1, False), (3, False)),
        )

    def test_map_default_entries_report_inherited_field_defaults(self):
        # Why: Entries with omitted fields should read back with the defaults they inherit.
        fields = [
            ParameterDefinition.string("label", "Label", '"base"'),
            ParameterDefinition.number("x", "X", "2.0"),
            ParameterDefinition.table(
                "samples",
                "Samples",
                [ParameterDefinition.number("y", "Y")],
                default_rows=[["1.0"]],
            ),
        ]
        labels = ParameterDefinition.map(
            "p_labels", "Labels", fields, default_entries={"preset": ['"custom"']}
        )
        self.assertEqual(
            labels.default_entries, {"preset": ['"custom"', "2.0", [["1.0"]]]}
        )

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
