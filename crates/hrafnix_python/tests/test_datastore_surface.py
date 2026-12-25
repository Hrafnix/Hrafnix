import tempfile
import unittest
from pathlib import Path
from typing import get_args

from hrafnix import ParameterDefinition, Project
from hrafnix._types import ItemKind


class DatastoreSurfaceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def _kitchen_sink_parameters(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("kitchen.hxc")
        block.update_parameter_definitions(
            [
                ParameterDefinition.integer("p_int", "Int"),
                ParameterDefinition.number("p_num", "Num"),
                ParameterDefinition.number_with_units("p_len", "Len", "u_length_meter"),
                ParameterDefinition.string("p_text", "Text", '"hi"'),
                ParameterDefinition.choice(
                    "p_mode", "Mode", [("fast", "Fast"), ("slow", "Slow")], "fast"
                ),
                ParameterDefinition.boolean("p_flag", "Flag", "false"),
                ParameterDefinition.file("p_data", "Data", "a.csv", is_input=True),
                ParameterDefinition.folder("p_out", "Out"),
                ParameterDefinition.unit("p_units", "Units", "u_length_centimeter"),
                ParameterDefinition.separator("p_section", "Section"),
                ParameterDefinition.map(
                    "p_map",
                    "Map",
                    [ParameterDefinition.string("label", "Label", '"x"')],
                ),
                ParameterDefinition.table(
                    "p_table", "Table", [ParameterDefinition.number("x", "X")]
                ),
                ParameterDefinition.table_with_units(
                    "p_wtable",
                    "WTable",
                    [ParameterDefinition.number_with_units("x", "X", "u_length_meter")],
                ),
            ]
        )
        block.save()
        model = project.open_model("m.hxm")
        instance = model.add_component("kitchen", block, (0, 0))
        return instance.parameters

    def test_item_kind_covers_every_definition_kind(self):
        # Why: item_kind() lets editors dispatch on the stored schema without re-reading definitions.

        # Verify every ItemKind variant is covered and reports its exact ItemKind string.
        params = self._kitchen_sink_parameters()
        expected = {
            "p_int": "integer",
            "p_num": "number",
            "p_len": "number_with_units",
            "p_text": "string",
            "p_mode": "choice",
            "p_flag": "boolean",
            "p_data": "file",
            "p_out": "folder",
            "p_units": "unit",
            "p_section": "separator",
            "p_map": "map",
            "p_table": "table",
            "p_wtable": "table_with_units",
        }
        self.assertEqual(set(expected.values()), set(get_args(ItemKind)))
        for key, kind in expected.items():
            with self.subTest(key=key):
                self.assertEqual(params.item_kind(key), kind)

    def test_choice_item_surface(self):
        # Why: choices() exposes the selectable values for choice items and rejects misuse.

        # Verify the value list, the missing-key error, and the wrong-kind error.
        params = self._kitchen_sink_parameters()
        self.assertEqual(params.choices("p_mode"), ["fast", "slow"])
        with self.assertRaises(KeyError):
            params.choices("p_missing")
        with self.assertRaisesRegex(TypeError, "is not a choice"):
            params.choices("p_num")

    def test_unit_surface(self):
        # Why: Units are only meaningful for unit-bearing items; the accessors must say so explicitly.

        # Verify None for plain items, the stored unit for unit items, and the wrong-kind error.
        params = self._kitchen_sink_parameters()
        self.assertIsNone(params.units("p_num"))
        self.assertEqual(params.units("p_len"), "u_length_meter")
        with self.assertRaisesRegex(TypeError, "does not have units"):
            params.allowed_units("p_num")

    def test_unit_values_lists_only_unit_bearing_items(self):
        # Why: unit_values() gives editors the unit-bearing subset in one call.

        # Verify the exact unit maps for global settings and a built-in instance.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        params = model.add_builtin_component(
            "mass", "mechanical", "mass", (0, 0)
        ).parameters
        self.assertEqual(
            model.global_settings().unit_values(),
            {
                "g_start_time": "u_time_second",
                "g_stop_time": "u_time_second",
                "g_time_step": "u_time_second",
            },
        )
        self.assertEqual(
            params.unit_values(),
            {
                "p_initial_position": "u_length_meter",
                "p_initial_velocity": "u_speed_meter_per_second",
                "p_mass": "u_mass_kilogram",
            },
        )

    def test_reset_item_restores_value_and_units(self):
        # Why: reset_item() is the per-key undo for edits made through the datastore views.

        # Verify value and units return to their defaults and unknown keys raise KeyError.
        model = Project.create(self.root, "example").open_model("m.hxm")
        settings = model.global_settings()
        settings["g_time_step"] = "0.5"
        settings.set_units("g_time_step", "u_time_millisecond")
        settings.reset_item("g_time_step")
        self.assertEqual(settings["g_time_step"], "0.001")
        self.assertEqual(settings.units("g_time_step"), "u_time_second")
        with self.assertRaises(KeyError):
            settings.reset_item("g_missing")

    def test_reset_to_defaults_restores_parameters(self):
        # Why: reset_to_defaults() reverts every parameter to its definition default.

        # Verify an edited string parameter returns to its default value.
        params = self._kitchen_sink_parameters()
        params["p_text"] = '"changed"'
        self.assertEqual(params["p_text"], '"changed"')
        params.reset_to_defaults()
        self.assertEqual(params["p_text"], '"hi"')

    def test_separator_rejects_scalar_access(self):
        # Why: Separators are layout-only; scalar accessors must refuse them explicitly.

        # Verify value reads/writes raise TypeError and units() returns None.
        params = self._kitchen_sink_parameters()
        with self.assertRaisesRegex(TypeError, "is not a scalar value"):
            params.value("p_section")
        with self.assertRaisesRegex(TypeError, "is not a scalar value"):
            params["p_section"] = "x"
        self.assertIsNone(params.units("p_section"))

    def test_boolean_items_store_lowercase_literals(self):
        # Why: Boolean parameters store the lowercase literal strings the file format requires.

        # Verify Python bools serialize to "true"/"false".
        params = self._kitchen_sink_parameters()
        self.assertEqual(params.item_kind("p_flag"), "boolean")
        params["p_flag"] = True
        self.assertEqual(params["p_flag"], "true")
        params["p_flag"] = False
        self.assertEqual(params["p_flag"], "false")

    def test_file_folder_and_unit_items_round_trip(self):
        # Why: Path-like and unit items store plain strings that round-trip verbatim.

        # Verify the defaults survive the datastore view unchanged.
        params = self._kitchen_sink_parameters()
        self.assertEqual(params["p_data"], "a.csv")
        self.assertEqual(params["p_out"], "")
        self.assertEqual(params["p_units"], "u_length_centimeter")

    def test_structured_access_rejects_scalar_helpers(self):
        # Why: Scalar and structured accessors must reject items of the wrong kind.

        # Verify the wrong-kind TypeErrors for value/table/map accessors.
        params = self._kitchen_sink_parameters()
        with self.assertRaisesRegex(TypeError, "is not a scalar value"):
            params.value("p_map")
        with self.assertRaisesRegex(TypeError, "is not a table"):
            params.table("p_num")
        with self.assertRaisesRegex(TypeError, "is not a map"):
            params.map("p_num")

    def test_map_field_units_and_entry_errors(self):
        # Why: Map fields carry per-field units, and entry management has its own error contract.

        # Verify units persist through a reload, string fields refuse units, and duplicate/missing entries raise.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.update_parameter_definitions(
            [
                ParameterDefinition.map(
                    "p_map",
                    "Map",
                    [
                        ParameterDefinition.number_with_units(
                            "count", "Count", "u_length_meter"
                        ),
                        ParameterDefinition.string("label", "Label", '"x"'),
                    ],
                )
            ]
        )
        block.save()
        model = project.open_model("m.hxm")
        instance = model.add_component("b", block, (0, 0))
        entries = instance.parameters.map("p_map")
        entries.add_entry("first")
        entries.set_value("first", "count", 25)
        self.assertEqual(entries.value("first", "count"), "25.0")
        entries.set_units("first", "count", "u_length_centimeter")
        self.assertEqual(entries.units("first", "count"), "u_length_centimeter")
        model.update_component_parameters("b", instance.parameters)
        model.save()
        model.reload()
        reopened = model.component("b").parameters.map("p_map")
        self.assertEqual(reopened.value("first", "count"), "25.0")
        self.assertEqual(reopened.units("first", "count"), "u_length_centimeter")
        with self.assertRaisesRegex(TypeError, "is not a number with units"):
            reopened.set_units("first", "label", "u_length_meter")
        with self.assertRaises(KeyError):
            reopened.remove_entry("missing")
        with self.assertRaisesRegex(ValueError, "already exists"):
            reopened.add_entry("first")

    def test_table_set_rows_empty_clears(self):
        # Why: An empty row list is the explicit "clear the table" operation.

        # Verify rows round-trip through mixed scalar inputs and set_rows([]) empties the table.
        params = self._kitchen_sink_parameters()
        table = params.table("p_table")
        table.set_rows([[1], ["2.0"]])
        self.assertEqual(table.rows(), [["1.0"], ["2.0"]])
        table.set_rows([])
        self.assertEqual(table.rows(), [])

    def test_datastore_values_compare_by_content(self):
        # Why: Datastore views are value objects; equality lets editors diff snapshots cheaply.

        # Verify equal fetches compare equal and an edit breaks equality.
        model = Project.create(self.root, "example").open_model("m.hxm")
        instance = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        first = instance.parameters
        second = model.component("mass").parameters
        self.assertEqual(first, second)
        first["p_mass"] = "2.0"
        self.assertNotEqual(first, second)
        settings = model.global_settings()
        self.assertEqual(settings, model.global_settings())

    def test_definition_updates_replace_reorder_and_clear(self):
        # Why: update_parameter_definitions() replaces the ordered schema wholesale.

        # Verify reordering, kind replacement, and clearing all take effect.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        first = [
            ParameterDefinition.number("p_a", "A"),
            ParameterDefinition.number("p_b", "B"),
        ]
        block.update_parameter_definitions(first)
        self.assertEqual([d.key for d in block.parameter_definitions()], ["p_a", "p_b"])
        block.update_parameter_definitions(list(reversed(first)))
        self.assertEqual([d.key for d in block.parameter_definitions()], ["p_b", "p_a"])
        block.update_parameter_definitions(
            [ParameterDefinition.string("p_a", "A", '"text"')]
        )
        (definition,) = block.parameter_definitions()
        self.assertEqual(definition.kind, "string")
        block.update_parameter_definitions([])
        self.assertEqual(block.parameter_definitions(), [])
