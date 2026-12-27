import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    BackgroundDecoration,
    BuiltinComponentInfo,
    Constraint,
    ForegroundDecoration,
    InterfaceComponent,
    ParameterDefinition,
    Port,
    Project,
    VariableDefinition,
)


class BuiltinDiscoveryTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.project = Project.create(Path(directory.name), "example")

    def test_plugins_versions_and_single_lookup(self):
        # Why: Scripts need direct registry discovery before placing built-in components.

        # Verify plugin listing is sorted and includes mechanical, and version lookup works.
        plugins = self.project.list_builtin_plugins()
        self.assertEqual(plugins, sorted(plugins))
        self.assertIn("mechanical", plugins)
        versions = self.project.list_builtin_versions("mechanical", "mass")
        self.assertEqual(versions, sorted(versions))
        self.assertIn(1, versions)

        # Verify get_builtin_component resolves latest and explicit versions and rejects unknown keys.
        latest = self.project.get_builtin_component("mechanical", "mass")
        explicit = self.project.get_builtin_component(
            "mechanical", "mass", version=versions[-1]
        )
        self.assertIsInstance(latest, BuiltinComponentInfo)
        self.assertEqual(latest, explicit)
        with self.assertRaises(ValueError):
            self.project.list_builtin_versions("no_such_plugin", "mass")
        with self.assertRaises(ValueError):
            self.project.list_builtin_versions("mechanical", "no_such_component")
        with self.assertRaises(ValueError) as missing_version:
            self.project.get_builtin_component("mechanical", "mass", version=9999)
        self.assertIn("mechanical.mass@9999", str(missing_version.exception))

    def test_builtin_info_exposes_full_declared_interface(self):
        # Why: Editors and agents need full port, parameter, variable, constraint, and deprecation metadata.

        # Verify the mass built-in exposes typed ports, parameter definitions, and metadata.
        mass = self.project.get_builtin_component("mechanical", "mass")
        self.assertEqual([port.id for port in mass.ports], mass.port_ids)
        self.assertTrue(all(isinstance(port, Port) for port in mass.ports))
        self.assertEqual(
            [param.key for param in mass.parameters],
            mass.parameter_keys,
        )
        self.assertTrue(
            all(isinstance(param, ParameterDefinition) for param in mass.parameters)
        )
        self.assertTrue(
            all(isinstance(var, VariableDefinition) for var in mass.variables)
        )
        param = mass.parameters[0]
        self.assertTrue(param.description)
        self.assertIsNotNone(param.unit_id)
        self.assertIsNone(param.fields)
        self.assertIsNone(param.columns)
        self.assertEqual(param, mass.parameters[0])
        self.assertNotEqual(param, "not a parameter")
        self.assertIn("ParameterDefinition(", repr(param))
        self.assertTrue(
            all(isinstance(constraint, Constraint) for constraint in mass.constraints)
        )
        self.assertIsInstance(mass.search_terms, list)
        self.assertTrue(mass.minimum_version)
        self.assertFalse(mass.deprecated)
        self.assertIsNone(mass.deprecation_scope)
        self.assertIsNone(mass.deprecation_reason)
        self.assertIsNone(mass.removal_version)
        self.assertIsNone(mass.suggested_action)
        self.assertIsNone(mass.suggested_component)

    def test_search_builtin_components_matches_and_handles_blank_query(self):
        # Why: Relevance-ranked search lets users and agents find components by name or keyword.

        # Verify matching queries return expected built-ins and blank queries return nothing.
        results = self.project.search_builtin_components("spring")
        self.assertTrue(results)
        self.assertTrue(
            any(
                item.plugin == "mechanical" and "spring" in item.component_key
                for item in results
            )
        )
        self.assertEqual(self.project.search_builtin_components("   "), [])

    def test_builtin_search_terms_are_english_text(self):
        # Why: Search terms are catalog keys internally; Python callers need readable English.

        # Verify gain reports translated terms rather than palette_search_* keys.
        gain = self.project.get_builtin_component("signal", "gain")
        self.assertIn("Amplifier", gain.search_terms)
        self.assertFalse(
            any(term.startswith("palette_search_") for term in gain.search_terms)
        )


class DocumentIntrospectionTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_component_instance_exposes_interface_and_metadata(self):
        # Why: Placed instances should expose their full ports, required groups, metadata, variables, and constraints.

        # Place a built-in mass and verify its read-only inspection properties.
        project = Project.create(self.root, "example")
        project.save()
        model = project.open_model("m.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (10, 20))
        self.assertEqual(mass.name, "Mass")
        self.assertTrue(mass.description)
        self.assertEqual(mass.author, "")
        self.assertTrue(mass.minimum_version)
        self.assertEqual([port.id for port in mass.ports], ["a", "b"])
        self.assertEqual(mass.ports[0].role, "power-q")
        self.assertTrue(mass.ports[0].required)
        self.assertTrue(
            all(isinstance(var, VariableDefinition) for var in mass.variables)
        )
        self.assertTrue(all(isinstance(c, Constraint) for c in mass.constraints))

        # Place a local component with a derived required port group and verify it appears on the instance.
        block = project.open_component("block.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        block.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        block.add_builtin_component("inner", "mechanical", "mass", (80, 0))
        block.connect(("node", "anchor"), ("inner", "a"))
        block.save()
        placed = model.add_component("sub", block, (100, 20))
        self.assertEqual(placed.required_port_groups, [["anchor"]])

    def test_model_and_component_definition_and_describe_snapshots(self):
        # Why: describe() provides a JSON-compatible document snapshot for logging, diffing, and agents.

        # Build a model with components, connections, decorations, constraints, and translations.
        project = Project.create(self.root, "example")
        project.save()
        model = project.open_model("spring_mass.hxm")
        model.name = "Spring Mass"
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        wire = model.connect(("support", "mechanical"), ("mass", "a"))
        wire.append_midpoint((40, 0))
        model.update_connection(wire)
        model.update_constraints([Constraint("true", "Always")])
        model.add_foreground_decoration(
            ForegroundDecoration.from_text("title", (0, -40), (80, 20), "Note", 12)
        )
        model.add_background_decoration(
            BackgroundDecoration.from_frame("box", (-10, -10), (140, 60))
        )

        # Verify model and snapshot definition accessors and JSON-serializable describe() output.
        self.assertEqual(model.parameter_definitions(), [])
        self.assertEqual(model.variable_definitions(), [])
        snapshot = model.snapshot()
        self.assertEqual(snapshot.parameter_definitions(), [])
        self.assertEqual(snapshot.variable_definitions(), [])
        described = model.describe()
        self.assertEqual(described, snapshot.describe())
        round_tripped = json.loads(json.dumps(described))
        self.assertEqual(round_tripped["metadata"]["name"], "Spring Mass")
        self.assertEqual(
            [item["id"] for item in round_tripped["components"]],
            ["support", "mass"],
        )
        self.assertEqual(
            round_tripped["connections"][0]["midpoints"],
            [[40, 0]],
        )
        self.assertEqual(
            round_tripped["foreground_decorations"][0]["kind"],
            "text",
        )
        self.assertEqual(
            round_tripped["background_decorations"][0]["kind"],
            "frame",
        )
        self.assertEqual(
            round_tripped["constraints"],
            [{"expression": "true", "message": "Always"}],
        )

        # Build a component and verify its snapshot definitions and JSON-serializable describe() output.
        block = project.open_component("block.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        block.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        block.update_parameter_definitions(
            [ParameterDefinition.number("p_gain", "Gain")]
        )
        block_snapshot = block.snapshot()
        self.assertEqual(
            [d.key for d in block_snapshot.parameter_definitions()], ["p_gain"]
        )
        self.assertEqual(block.variable_definitions(), [])
        self.assertEqual(block_snapshot.variable_definitions(), [])
        block_described = block.describe()
        self.assertEqual(block_described, block_snapshot.describe())
        block_json = json.loads(json.dumps(block_described))
        self.assertEqual([p["id"] for p in block_json["ports"]], ["anchor"])
        self.assertEqual(
            [i["id"] for i in block_json["interface_components"]], ["node"]
        )
        self.assertEqual(
            [p["key"] for p in block_json["parameter_definitions"]], ["p_gain"]
        )

        # Verify describe() reports derived required flags and groups for unsaved wiring edits.
        block.add_builtin_component("inner", "mechanical", "mass", (80, 0))
        block.connect(("node", "anchor"), ("inner", "a"))
        wired_described = block.describe()
        wired_json = json.loads(json.dumps(wired_described))
        self.assertEqual(wired_described, wired_json)
        wired_ports = wired_json["ports"]
        self.assertEqual(
            [p["required"] for p in wired_ports],
            [p.required for p in block.ports()],
        )
        self.assertEqual([p["required"] for p in wired_ports], [True])
        self.assertEqual(
            wired_json["required_port_groups"],
            block.required_port_groups(),
        )
        self.assertEqual(wired_json["required_port_groups"], [["anchor"]])

    def test_describe_preserves_scalar_definition_metadata(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        cases = [
            (
                ParameterDefinition.number("p_value", "Value", maximum=(10, True)),
                ParameterDefinition.number("p_value", "Value", maximum=(20, False)),
                "bounds",
                [None, [20, False]],
            ),
            (
                ParameterDefinition.number_with_units(
                    "p_value", "Value", "u_length_meter"
                ),
                ParameterDefinition.number_with_units(
                    "p_value", "Value", "u_length_centimeter"
                ),
                "unit_id",
                "u_length_centimeter",
            ),
            (
                ParameterDefinition.boolean(
                    "p_value", "Value", true_description="On", false_description="Off"
                ),
                ParameterDefinition.boolean(
                    "p_value", "Value", true_description="Yes", false_description="No"
                ),
                "boolean_labels",
                ["Yes", "No"],
            ),
            (
                ParameterDefinition.choice("p_value", "Value", [("a", "A")], "a"),
                ParameterDefinition.choice(
                    "p_value", "Value", [("a", "A"), ("b", "B")], "a"
                ),
                "choices",
                [["a", "A"], ["b", "B"]],
            ),
        ]
        for original, edited, property_name, expected in cases:
            with self.subTest(property=property_name):
                block.update_parameter_definitions([original])
                baseline = block.snapshot()
                block.update_parameter_definitions([edited])
                described = block.describe()
                self.assertNotEqual(baseline.describe(), described)
                self.assertEqual(described, block.snapshot().describe())
                rendered = json.loads(json.dumps(described))
                self.assertEqual(described, rendered)
                self.assertEqual(
                    rendered["parameter_definitions"][0][property_name], expected
                )

    def test_describe_preserves_nested_definition_schemas_and_defaults(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")

        def definition(column_key, value, requirement):
            return ParameterDefinition.map(
                "p_map",
                "Map",
                [
                    ParameterDefinition.table(
                        "table",
                        "Table",
                        [ParameterDefinition.number(column_key, "Column")],
                        default_rows=[[value]],
                        requirements={column_key: requirement},
                    )
                ],
                default_entries={"first": [[[value]]]},
            )

        block.update_parameter_definitions([definition("x", "1", "increasing")])
        baseline = block.snapshot()
        block.update_parameter_definitions([definition("y", "2", "decreasing")])
        described = block.describe()
        self.assertNotEqual(baseline.describe(), described)
        self.assertEqual(described, block.snapshot().describe())
        rendered = json.loads(json.dumps(described))["parameter_definitions"][0]
        self.assertEqual(rendered["default_entries"], {"first": [[["2"]]]})
        table = rendered["fields"][0]
        self.assertEqual([column["key"] for column in table["columns"]], ["y"])
        self.assertEqual(table["default_rows"], [["2"]])
        self.assertEqual(table["requirements"], {"y": "decreasing"})

    def test_describe_preserves_refreshed_instance_parameter_schemas(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        parents = [
            project.open_model("m.hxm"),
            project.open_component("parent.hxc"),
        ]

        def scalar(maximum):
            return ParameterDefinition.number("p_gain", "Gain", maximum=(maximum, True))

        def nested(maximum):
            return ParameterDefinition.map(
                "p_map",
                "Map",
                [
                    ParameterDefinition.table(
                        "table",
                        "Table",
                        [ParameterDefinition.number("x", "X", maximum=(maximum, True))],
                    )
                ],
            )

        for factory in [scalar, nested]:
            for parent in parents:
                with self.subTest(factory=factory.__name__, parent=parent.file_name):
                    block.update_parameter_definitions([factory(10)])
                    block.save()
                    parent.add_component("block", block, (0, 0))
                    baseline = parent.snapshot()
                    block.update_parameter_definitions([factory(20)])
                    block.save()
                    parent.refresh_component("block")
                    described = parent.describe()
                    self.assertNotEqual(baseline.describe(), described)
                    self.assertEqual(described, parent.snapshot().describe())
                    rendered = json.loads(json.dumps(described))["components"][0]
                    self.assertEqual(
                        rendered["parameters"],
                        json.loads(json.dumps(baseline.describe()))["components"][0][
                            "parameters"
                        ],
                    )
                    self.assertEqual(
                        rendered["parameter_definitions"],
                        json.loads(json.dumps(block.describe()))[
                            "parameter_definitions"
                        ],
                    )
                    parent.remove_component("block")

    def test_describe_preserves_refreshed_instance_gui_metadata(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.save()
        model = project.open_model("m.hxm")
        model.add_component("block", block, (0, 0))
        baseline = model.snapshot()
        gui = block.gui_metadata()
        gui.width = 120
        gui.height = 80
        gui.icon = "resized.svg"
        block.update_gui_metadata(gui)
        block.save()
        model.refresh_component("block")
        described = model.describe()
        self.assertNotEqual(baseline.describe(), described)
        self.assertEqual(described, model.snapshot().describe())
        rendered = json.loads(json.dumps(described))["components"][0]
        self.assertEqual(
            rendered["gui_metadata"],
            {"width": 120, "height": 80, "icon": "resized.svg"},
        )

    def test_describe_preserves_refreshed_instance_metadata(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.author = "Original Author"
        block.save()
        model = project.open_model("m.hxm")
        placed = model.add_component("block", block, (0, 0))
        self.assertEqual(placed.author, "Original Author")
        self.assertEqual(placed.minimum_version, block.minimum_version)
        baseline = model.snapshot()

        block.author = "Updated Author"
        block.save()
        model.refresh_component("block")
        refreshed = model.component("block")
        self.assertEqual(refreshed.author, "Updated Author")
        self.assertEqual(refreshed.minimum_version, block.minimum_version)

        described = model.describe()
        self.assertNotEqual(baseline.describe(), described)
        self.assertEqual(described, model.snapshot().describe())
        rendered = json.loads(json.dumps(described))["components"][0]
        self.assertEqual(rendered["author"], "Updated Author")
        self.assertEqual(rendered["minimum_version"], block.minimum_version)

    def test_describe_preserves_nested_table_parameter_overrides(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.update_parameter_definitions(
            [
                ParameterDefinition.map(
                    "p_map",
                    "Map",
                    [
                        ParameterDefinition.table(
                            "plain", "Plain", [ParameterDefinition.number("x", "X")]
                        ),
                        ParameterDefinition.table_with_units(
                            "unitful",
                            "Unitful",
                            [
                                ParameterDefinition.number_with_units(
                                    "x", "X", "u_length_meter"
                                )
                            ],
                        ),
                    ],
                )
            ]
        )
        block.save()
        model = project.open_model("m.hxm")
        instance = model.add_component("block", block, (0, 0))
        parameters = instance.parameters
        entries = parameters.map("p_map")
        entries.add_entry("first")
        plain = entries.table("first", "plain")
        unitful = entries.table("first", "unitful")
        plain.set_rows([["1"]])
        unitful.set_rows([["2"]])
        model.update_component_parameters("block", parameters)
        baseline = model.describe()

        plain.set_parameter("p_plain_source")
        unitful.set_parameter("p_unitful_source")
        model.update_component_parameters("block", parameters)
        described = model.describe()
        self.assertNotEqual(baseline, described)
        self.assertEqual(described, model.snapshot().describe())
        before = json.loads(json.dumps(baseline))["components"][0]["parameters"][0][
            "entries"
        ]["first"]
        self.assertIsNone(before["plain"]["parameter"])
        self.assertIsNone(before["unitful"]["parameter"])
        rendered = json.loads(json.dumps(described))
        fields = rendered["components"][0]["parameters"][0]["entries"]["first"]
        self.assertEqual(
            fields["plain"], {"rows": [["1"]], "parameter": "p_plain_source"}
        )
        self.assertEqual(
            fields["unitful"],
            {
                "rows": [["2"]],
                "units": ["u_length_meter"],
                "parameter": "p_unitful_source",
            },
        )

    def test_describe_preserves_external_package_versions(self):
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.save()
        model = project.open_model("m.hxm")
        model.add_component("block", block, (0, 0))
        model.save()
        path = Path(model.file_path)
        saved = json.loads(path.read_text(encoding="utf-8"))
        package_version = {"major": 1, "minor": 0, "patch": 0}
        source = {
            "type": "external_file",
            "path": "block.hxc",
            "package": {
                "name": "@example/lib",
                "version": package_version,
            },
        }
        saved["model"]["components"][0]["source"] = source
        path.write_text(json.dumps(saved), encoding="utf-8")
        first = Project.open(self.root).open_model("m.hxm").snapshot()
        package_version["major"] = 2
        path.write_text(json.dumps(saved), encoding="utf-8")
        second = Project.open(self.root).open_model("m.hxm")

        baseline = first.describe()
        described = second.describe()
        self.assertNotEqual(baseline, described)
        self.assertEqual(described, second.snapshot().describe())
        self.assertEqual(
            json.loads(json.dumps(baseline))["components"][0]["package_version"],
            "1.0.0",
        )
        rendered = json.loads(json.dumps(described))["components"][0]
        self.assertEqual(rendered["package"], "@example/lib")
        self.assertEqual(rendered["package_version"], "2.0.0")
        self.assertEqual(rendered["source_path"], "block.hxc")

    def test_variable_definition_exposes_full_schema_properties(self):
        # Why: VariableDefinition should expose the same schema metadata as ParameterDefinition and describe().

        # Save a component with a bounded unit-bearing parameter, copy its schema into variable_definition, and reopen.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.update_parameter_definitions(
            [
                ParameterDefinition.number_with_units(
                    "p_length",
                    "Length",
                    "u_length_meter",
                    default="1.0",
                    minimum=(0.0, True),
                    maximum=(10.0, False),
                )
            ]
        )
        block.save()
        path = Path(block.file_path)
        saved = json.loads(path.read_text(encoding="utf-8"))
        var_schema = dict(saved["component"]["parameter_definition"][0])
        var_schema["key"] = "v_length"
        saved["component"]["variable_definition"] = [var_schema]
        path.write_text(json.dumps(saved), encoding="utf-8")

        reopened = Project.open(self.root).open_component("block.hxc")
        (var,) = reopened.variable_definitions()
        self.assertIsInstance(var, VariableDefinition)
        self.assertEqual(var.key, "v_length")
        self.assertEqual(var.kind, "number_with_units")
        self.assertEqual(var.description, "Length")
        self.assertEqual(var.default, "1.0")
        self.assertEqual(var.unit_id, "u_length_meter")
        self.assertEqual(var.bounds, ((0.0, True), (10.0, False)))
        self.assertIsNone(var.boolean_labels)
        self.assertIsNone(var.choices)
        self.assertIsNone(var.is_input)
        self.assertIsNone(var.extension_filter)
        self.assertIsNone(var.fields)
        self.assertIsNone(var.default_entries)
        self.assertIsNone(var.columns)
        self.assertIsNone(var.requirements)
        self.assertIsNone(var.default_rows)
        self.assertEqual(var, reopened.variable_definitions()[0])
        self.assertNotEqual(var, "not a variable")
        self.assertIn("VariableDefinition(", repr(var))
        described = json.loads(json.dumps(reopened.describe()))["variable_definitions"][
            0
        ]
        self.assertEqual(described["unit_id"], var.unit_id)
        self.assertEqual(described["bounds"], [[0.0, True], [10.0, False]])
