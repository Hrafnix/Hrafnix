import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    BuiltinComponentInfo,
    ComponentInstance,
    Connection,
    HrafnixError,
    InterfaceComponent,
    ParameterValues,
    Port,
    Project,
    list_builtin_components,
)


class InstanceAndConnectionTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_build_and_save_spring_mass_model(self):
        project = Project.create(self.root, "example")
        model = project.open_model("spring_mass.hxm")
        model.name = "Spring-mass oscillator"
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.add_builtin_component("spring", "mechanical", "linear_spring", (80, 4))
        mass = model.add_builtin_component("mass", "mechanical", "mass", (160, 0))
        mass.parameters["p_initial_position"] = "0.1"
        model.update_component(mass)

        model.connect(("support", "mechanical"), ("spring", "a"))
        model.connect(("spring", "b"), ("mass", "a"))

        self.assertEqual(model.validate(mode="full"), [])
        project.save()
        model.save()
        reopened = Project.open(self.root).open_model("spring_mass.hxm")
        self.assertEqual(reopened.validate(), [])
        reopened.check_component_sources()

        saved = json.loads(Path(reopened.file_path).read_text(encoding="utf-8"))[
            "model"
        ]
        components = {item["id"]: item for item in saved["components"]}
        self.assertEqual(
            {key: item["source"]["component_key"] for key, item in components.items()},
            {"support": "fixed_support", "spring": "linear_spring", "mass": "mass"},
        )
        self.assertIn(
            ("p_initial_position", "0.1", "u_length_meter"),
            [
                (item["key"], item["value"], item["units"])
                for item in components["mass"]["parameters"]
            ],
        )
        self.assertEqual(
            [
                (
                    wire["source_component"],
                    wire["source_port"],
                    wire["destination_component"],
                    wire["destination_port"],
                )
                for wire in saved["connections"]
            ],
            [("support", "mechanical", "spring", "a"), ("spring", "b", "mass", "a")],
        )

    def test_edit_and_resave_spring_mass_model(self):
        project = Project.create(self.root, "example")
        model = project.open_model("spring_mass.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.add_builtin_component("spring", "mechanical", "linear_spring", (80, 4))
        model.add_builtin_component("mass", "mechanical", "mass", (160, 0))
        model.connect(("support", "mechanical"), ("spring", "a"))
        model.connect(("spring", "b"), ("mass", "a"))
        project.save()
        model.save()
        path = Path(model.file_path)
        expected = json.loads(path.read_text(encoding="utf-8"))

        edited = Project.open(self.root).open_model("spring_mass.hxm")
        self.assertFalse(edited.is_dirty)
        mass_params = edited.component("mass").parameters
        mass_params["p_mass"] = "0.0"
        edited.update_component_parameters("mass", mass_params)
        self.assertTrue(any(item.level == "error" for item in edited.validate()))

        mass_params["p_mass"] = "2.0"
        mass_params["p_initial_position"] = "0.2"
        edited.update_component_parameters("mass", mass_params)
        spring_params = edited.component("spring").parameters
        spring_params["p_stiffness"] = "150.0"
        edited.update_component_parameters("spring", spring_params)
        self.assertTrue(edited.is_dirty)
        self.assertEqual(edited.validate(), [])
        edited.save()

        reopened = Project.open(self.root).open_model("spring_mass.hxm")
        self.assertEqual(reopened.validate(), [])
        overrides = {
            "mass": {"p_mass": "2.0", "p_initial_position": "0.2"},
            "spring": {"p_stiffness": "150.0"},
        }
        for instance in expected["model"]["components"]:
            parameters = overrides.get(instance["id"], {})
            for parameter in instance["parameters"]:
                if parameter["key"] in parameters:
                    parameter["value"] = parameters[parameter["key"]]
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), expected)

    def test_component_definition_can_edit_nested_instances_and_connections(self):
        project = Project.create(self.root, "example")
        component = project.open_component("supported_mass.hxc")
        support = component.add_builtin_component(
            "support", "mechanical", "fixed_support", (0, 4)
        )
        support.parameters["p_position"] = "0.1"
        component.update_component(support)

        mass = component.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        component.connect(("support", "mechanical"), ("mass", "a"))
        mass_params = mass.parameters
        mass_params["p_mass"] = "2.0"
        mass_params.set_units("p_initial_position", "u_length_centimeter")
        component.update_component_parameters("mass", mass_params)
        self.assertEqual(component.validate(), [])
        component.check_component_sources()
        component.save()

        with self.assertRaises(KeyError):
            mass_params["p_unknown"] = "4.0"
        self.assertFalse(component.is_dirty)

        reopened = project.open_component("supported_mass.hxc")
        self.assertEqual(reopened.validate(), [])
        self.assertEqual(
            reopened.component("mass").parameters.units("p_initial_position"),
            "u_length_centimeter",
        )
        saved = json.loads(Path(reopened.file_path).read_text(encoding="utf-8"))[
            "component"
        ]
        parameters = {
            instance["id"]: {
                item["key"]: item["value"] for item in instance["parameters"]
            }
            for instance in saved["components"]
        }
        self.assertEqual(parameters["support"]["p_position"], "0.1")
        self.assertEqual(parameters["mass"]["p_mass"], "2.0")
        (wire,) = saved["connections"]
        self.assertEqual(
            (wire["source_component"], wire["source_port"]), ("support", "mechanical")
        )
        self.assertEqual(
            (wire["destination_component"], wire["destination_port"]), ("mass", "a")
        )

    def test_invalid_component_parameter_edit_leaves_model_unchanged(self):
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        support = model.add_builtin_component(
            "support", "mechanical", "fixed_support", (0, 4)
        )
        model.save()

        with self.assertRaises(HrafnixError):
            model.update_component_parameters("missing", support.parameters)
        with self.assertRaises(KeyError):
            support.parameters["p_unknown"] = "2.0"
        self.assertFalse(model.is_dirty)

    def test_failed_placement_and_connection_leave_model_unchanged(self):
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.save()

        with self.assertRaises(HrafnixError):
            model.add_builtin_component(
                "mass", "mechanical", "mass", (80, 0), version=999
            )
        with self.assertRaises(HrafnixError):
            model.connect(("support", "mechanical"), ("mass", "a"))
        self.assertFalse(model.is_dirty)

    def test_inspect_and_edit_connections_for_models_and_components(self):
        project = Project.create(self.root, "example")
        project.save()
        for kind, filename in (("model", "wires.hxm"), ("component", "wires.hxc")):
            with self.subTest(kind=kind):
                doc = getattr(project, f"open_{kind}")(filename)
                doc.add_builtin_component(
                    "support", "mechanical", "fixed_support", (0, 4)
                )
                doc.add_builtin_component(
                    "spring", "mechanical", "linear_spring", (80, 4)
                )
                doc.add_builtin_component("mass", "mechanical", "mass", (160, 0))
                wire = doc.connect(("support", "mechanical"), ("spring", "a"))
                self.assertIsInstance(wire, Connection)
                self.assertEqual(wire.source, ("support", "mechanical"))
                self.assertEqual(wire.destination, ("spring", "a"))
                self.assertEqual(wire.midpoints, [])

                wire.midpoints = [(40, 4), (40, 4), (60, 4)]
                doc.update_connection(wire)
                (routed,) = doc.connections()
                self.assertEqual(routed.midpoints, [(40, 4), (60, 4)])

                routed.destination = ("mass", "a")
                routed.midpoints = [(40, 8), (80, 8)]
                doc.update_connection(routed)
                (reconnected,) = doc.connections()
                self.assertEqual(reconnected.destination, ("mass", "a"))
                self.assertEqual(reconnected.midpoints, [(40, 8), (80, 8)])

                invalid = doc.connections()[0]
                invalid.destination = ("missing", "a")
                invalid.midpoints = [(10, 10)]
                with self.assertRaises(HrafnixError):
                    doc.update_connection(invalid)
                self.assertEqual(doc.connections(), [reconnected])

                removed = doc.disconnect(("support", "mechanical"), ("mass", "a"))
                self.assertEqual(removed, reconnected)
                self.assertEqual(doc.connections(), [])

                with self.assertRaises(HrafnixError):
                    doc.disconnect(("support", "mechanical"), ("mass", "a"))

    def test_inspect_and_edit_component_instances_for_models_and_components(self):
        project = Project.create(self.root, "example")
        project.save()
        for kind, filename in (
            ("model", "instances.hxm"),
            ("component", "instances.hxc"),
        ):
            with self.subTest(kind=kind):
                doc = getattr(project, f"open_{kind}")(filename)
                doc.add_builtin_component(
                    "support", "mechanical", "fixed_support", (0, 4), rotation=90
                )
                mass = doc.add_builtin_component("mass", "mechanical", "mass", (80, 0))
                mass.parameters["p_mass"] = "3.0"
                doc.update_component(mass)
                doc.connect(("support", "mechanical"), ("mass", "a"))

                support = doc.component("support")
                self.assertIsInstance(support, ComponentInstance)
                self.assertEqual(support.id, "support")
                self.assertEqual(support.source_kind, "builtin")
                self.assertEqual(support.plugin, "mechanical")
                self.assertEqual(support.component_key, "fixed_support")
                self.assertEqual(support.version, 1)
                self.assertIsNone(support.source_path)
                self.assertEqual(support.position, (0, 4))
                self.assertEqual(support.rotation, 90)
                self.assertEqual(support.port_ids, ["mechanical"])
                mass = doc.component("mass")
                self.assertIsInstance(mass.parameters, ParameterValues)
                self.assertEqual(mass.parameters["p_mass"], "3.0")
                self.assertEqual(
                    [item.id for item in doc.components()], ["support", "mass"]
                )

                support.position = (10, 20)
                support.rotation = 180
                doc.update_component(support)
                moved = doc.component("support")
                self.assertEqual(moved.position, (10, 20))
                self.assertEqual(moved.rotation, 180)

                with self.assertRaises(ValueError):
                    support.rotation = 45  # type: ignore[assignment]
                with self.assertRaises(ValueError):
                    doc.add_builtin_component(
                        "bad", "mechanical", "mass", (0, 0), rotation=45
                    )

                doc.rename_component("mass", "body")
                self.assertEqual(doc.component("body").id, "body")
                (wire,) = doc.connections()
                self.assertEqual(wire.destination, ("body", "a"))

                removed = doc.remove_component("body")
                self.assertEqual(removed.id, "body")
                self.assertEqual(doc.connections(), [])
                self.assertEqual([item.id for item in doc.components()], ["support"])

    def test_place_and_refresh_local_component_instance(self):
        project = Project.create(self.root, "example")
        project.save()

        sub = project.open_component("sub.hxc")
        sub.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        sub.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        sub.connect(("support", "mechanical"), ("mass", "a"))
        sub.save()

        model = project.open_model("top.hxm")
        model.add_component("block", sub, (10, 20), rotation=270)
        placed = model.component("block")
        self.assertEqual(placed.source_kind, "file")
        self.assertEqual(placed.source_path, "sub.hxc")
        self.assertIsNone(placed.plugin)
        self.assertEqual(placed.position, (10, 20))
        self.assertEqual(placed.rotation, 270)
        self.assertEqual(model.validate(), [])

        sub.name = "Updated subcomponent"
        sub.add_port(Port("output", "Output", "output", domain="signal"))
        sub.add_interface_component(InterfaceComponent("out", "output", (160, 0)))
        sub.save()
        with model.edit_component("block") as block:
            block.position = (20, 30)
            removed_wires = model.refresh_component("block")
        self.assertEqual(removed_wires, [])
        self.assertEqual(model.component("block").position, (20, 30))
        self.assertEqual(model.component("block").port_ids, ["output"])
        model.check_component_sources()

    def test_placement_requires_definition_from_destination_project(self):
        source = Project.create(self.root / "source", "source-project")
        source.save()
        foreign = source.open_component("part.hxc")
        foreign.save()
        target = Project.create(self.root / "target", "target-project")
        target.save()
        local = target.open_component("part.hxc")
        local.save()
        reopened = Project.open(self.root / "target")
        for doc in (reopened.open_model("top.hxm"), reopened.open_component("top.hxc")):
            with self.subTest(file=doc.file_name):
                with self.assertRaisesRegex(ValueError, "destination project"):
                    doc.add_component("part", foreign, (0, 0))
                self.assertEqual(doc.components(), [])

                doc.add_component("part", local, (0, 0))
                self.assertEqual(doc.component("part").source_path, "part.hxc")
                doc.check_component_sources()

    def test_builtin_version_defaults_to_latest(self):
        model = Project.create(self.root, "example").open_model("latest.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        latest = max(
            item.version
            for item in list_builtin_components(plugin="mechanical")
            if item.component_key == "mass"
        )
        self.assertEqual(mass.version, latest)
        with self.assertRaises(HrafnixError):
            model.add_builtin_component("x", "mechanical", "no_such_part", (80, 0))

    def test_list_builtin_components(self):
        all_builtins = list_builtin_components()
        self.assertTrue(all_builtins)
        self.assertIsInstance(all_builtins[0], BuiltinComponentInfo)

        mechanical = list_builtin_components(plugin="mechanical")
        self.assertTrue(mechanical)
        self.assertTrue(all(item.plugin == "mechanical" for item in mechanical))
        mass_info = next(
            item
            for item in mechanical
            if item.component_key == "mass" and item.version == 1
        )
        self.assertIn("a", mass_info.port_ids)
        self.assertIn("p_mass", mass_info.parameter_keys)
