import json
import tempfile
import unittest
from importlib.resources import files
from pathlib import Path
from typing import get_type_hints

from hrafnix import (
    BackgroundDecoration,
    BuiltinComponentInfo,
    Component,
    ComponentInstance,
    ComponentSnapshot,
    Connection,
    Constraint,
    Diagnostic,
    ForegroundDecoration,
    GlobalSettings,
    GuiMetadata,
    HrafnixError,
    InterfaceComponent,
    Model,
    ModelSnapshot,
    ParameterValues,
    Port,
    Project,
    Translations,
    list_builtin_components,
)


class PackageTests(unittest.TestCase):
    def test_installed_package_includes_typing_files(self):
        package = files("hrafnix")
        self.assertTrue(package.joinpath("_internal.pyi").is_file())
        self.assertTrue(package.joinpath("py.typed").is_file())

    def test_public_wrapper_annotations_are_available_at_runtime(self):
        self.assertIs(get_type_hints(Project.open_model)["return"], Model)
        self.assertIs(get_type_hints(Project.open_component)["return"], Component)
        self.assertEqual(get_type_hints(Model.validate)["return"], list[Diagnostic])
        self.assertIs(get_type_hints(Model.copy_to_project)["project"], Project)
        self.assertIs(get_type_hints(Component.copy_to_project)["project"], Project)
        self.assertIs(get_type_hints(Model.global_settings)["return"], GlobalSettings)
        self.assertIs(
            get_type_hints(Component.update_component_parameters)["parameters"],
            ParameterValues,
        )

        for cls in (Project, Model, Component):
            for name, member in vars(cls).items():
                if name.startswith("_"):
                    continue
                target = member.fget if isinstance(member, property) else member
                if isinstance(target, (classmethod, staticmethod)):
                    target = target.__func__
                with self.subTest(cls=cls.__name__, member=name):
                    self.assertTrue(get_type_hints(target))


class DesignTests(unittest.TestCase):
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

    def test_open_failure_renders_diagnostic_without_a_project(self):
        with self.assertRaises(HrafnixError) as error:
            Project.open(self.root)
        (diagnostic,) = error.exception.diagnostics
        self.assertIn("hrafnix.toml", diagnostic.message)
        self.assertNotEqual(diagnostic.message, diagnostic.key)

    def test_project_manifest_and_metadata_round_trip(self):
        project = Project.create(self.root, "example")
        self.assertFalse(Path(project.manifest_path).exists())
        project.name = "@example/demo"
        project.version = "1.2.3"
        project.save()

        reopened = Project.open(self.root)
        self.assertEqual(reopened.working_directory, str(self.root))
        self.assertEqual(reopened.name, "@example/demo")
        self.assertEqual(reopened.version, "1.2.3")

        with self.assertRaises(HrafnixError) as error:
            reopened.version = "not-a-version"
        (diagnostic,) = error.exception.diagnostics
        self.assertIsInstance(diagnostic, Diagnostic)
        self.assertEqual(diagnostic.level, "error")
        self.assertNotEqual(diagnostic.message, diagnostic.key)
        self.assertEqual(diagnostic.occurrence_count, 1)
        self.assertEqual(reopened.version, "1.2.3")

    def test_document_lifecycle_for_both_document_types(self):
        project = Project.create(self.root, "example")
        project.save()
        for kind, cls, extension in (
            ("model", Model, "hxm"),
            ("component", Component, "hxc"),
        ):
            with self.subTest(kind=kind):
                open_document = getattr(project, f"open_{kind}")
                list_files = getattr(project, f"list_{kind}_files")
                filename = f"example.{extension}"
                document = open_document(filename)

                self.assertIsInstance(document, cls)
                self.assertTrue(document.is_in_memory)
                self.assertTrue(document.is_dirty)
                self.assertEqual(list_files(), [])
                self.assertEqual(document.name, "example")
                self.assertEqual(document.validate(mode="save"), [])
                self.assertFalse(Path(document.file_path).exists())

                document.name = "Example design"
                document.description = "A saved draft."
                document.author = "Engineering"
                document.save()
                self.assertFalse(document.is_in_memory)
                self.assertFalse(document.is_dirty)
                self.assertEqual(list_files(), [filename])

                document.name = "Unsaved name"
                self.assertTrue(document.is_dirty)
                document.revert_to_last_save()
                self.assertEqual(document.name, "Example design")
                self.assertFalse(document.is_dirty)

                with self.assertRaises(HrafnixError) as error:
                    document.save_as(f"../invalid.{extension}")
                self.assertTrue(error.exception.diagnostics)
                self.assertEqual(document.file_name, filename)

                copy_name = f"copy.{extension}"
                document.save_as(copy_name)
                self.assertEqual(document.file_name, copy_name)
                self.assertEqual(list_files(), [copy_name, filename])

                reopened_project = Project.open(self.root)
                reopened = getattr(reopened_project, f"open_{kind}")(copy_name)
                self.assertEqual(reopened.name, "Example design")
                self.assertEqual(reopened.description, "A saved draft.")
                self.assertEqual(reopened.author, "Engineering")

                reopened.name = "External edit"
                reopened.save()
                document.reload()
                self.assertEqual(document.name, "External edit")

    def test_model_metadata_edits_are_independent_and_reversible(self):
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.name = "Original model"
        model.description = "Original description"
        model.author = "Original author"
        model.save()
        saved_bytes = Path(model.file_path).read_bytes()
        original = (model.name, model.description, model.author)

        for index, field in enumerate(("name", "description", "author")):
            with self.subTest(field=field):
                updated = f"Updated {field}"
                setattr(model, field, updated)
                expected = list(original)
                expected[index] = updated
                self.assertEqual(
                    (model.name, model.description, model.author), tuple(expected)
                )
                self.assertTrue(model.is_dirty)
                self.assertEqual(Path(model.file_path).read_bytes(), saved_bytes)

                setattr(model, field, original[index])
                self.assertEqual(
                    (model.name, model.description, model.author), original
                )
                self.assertFalse(model.is_dirty)

    def test_saving_model_metadata_preserves_existing_model_contents(self):
        project = Project.create(self.root, "example")
        project.save()
        model = project.open_model("example.hxm")
        model.save()
        path = Path(model.file_path)
        definition = json.loads(path.read_text(encoding="utf-8"))
        definition["model"]["constraint_definition"] = [
            {"expression": "true", "message": "Capacity is exceeded."}
        ]
        path.write_text(json.dumps(definition), encoding="utf-8")
        model.reload()

        model.name = "Edited model"
        model.description = "Edited description"
        model.author = "Edited author"
        model.save()

        definition["model"]["metadata"].update(
            {
                "display-name": "Edited model",
                "description": "Edited description",
                "author": "Edited author",
            }
        )
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), definition)
        reopened = Project.open(self.root).open_model("example.hxm")
        self.assertEqual(reopened.name, "Edited model")
        self.assertEqual(reopened.description, "Edited description")
        self.assertEqual(reopened.author, "Edited author")
        self.assertFalse(model.is_dirty)

    def test_failed_model_reload_preserves_unsaved_edits(self):
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.save()
        model.description = "Unsaved description"
        Path(model.file_path).write_text("not valid JSON", encoding="utf-8")

        with self.assertRaises(HrafnixError):
            model.reload()

        self.assertEqual(model.description, "Unsaved description")
        self.assertTrue(model.is_dirty)
        model.revert_to_last_save()
        self.assertEqual(model.description, "")
        self.assertFalse(model.is_dirty)

    def test_model_validation_modes_and_filename_errors(self):
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        for mode in ("save", "structure", "expression", "full"):
            with self.subTest(mode=mode):
                self.assertEqual(model.validate(mode), [])
        self.assertEqual(model.validate(), [])
        with self.assertRaises(ValueError):
            model.validate("unknown")  # ty: ignore[invalid-argument-type]
        with self.assertRaises(HrafnixError):
            project.open_model("nested/example.hxm")

    def test_validation_returns_structured_diagnostics(self):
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

    def test_edit_component_gui_metadata(self):
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("spring_mass_block.hxc")
        gui = block.gui_metadata()
        self.assertIsInstance(gui, GuiMetadata)
        gui.width = 48
        gui.height = 32
        gui.icon = "spring_mass.svg"
        block.update_gui_metadata(gui)
        self.assertEqual((gui.width, gui.height, gui.icon), (48, 32, "spring_mass.svg"))
        block.save()

        reopened = Project.open(self.root).open_component("spring_mass_block.hxc")
        self.assertEqual(reopened.gui_metadata(), gui)
        self.assertEqual(reopened.validate(), [])

        self.assertIsNone(GuiMetadata(48, 32).icon)
        gui.icon = None
        block.update_gui_metadata(gui)
        self.assertIsNone(block.gui_metadata().icon)
        self.assertEqual(
            repr(block.gui_metadata()), "GuiMetadata(width=48, height=32, icon=None)"
        )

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

    def test_edit_component_ports(self):
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("ports.hxc")
        block.add_port(
            Port(
                "mount",
                "Mount",
                "power",
                domain="translational_mechanical",
                location=(0, 16),
            )
        )
        block.add_port(
            Port("extra", "Extra", "input", domain="signal", location=(48, 16))
        )
        with self.assertRaises(ValueError):
            Port("bad", "Bad", "power")
        with self.assertRaises(ValueError):
            Port("bad", "Bad", "petri-net", domain="signal")

        mount = block.port("mount")
        self.assertIsInstance(mount, Port)
        self.assertEqual(mount.display_name, "Mount")
        self.assertEqual(mount.role, "power")
        self.assertEqual(mount.domain, "translational_mechanical")
        self.assertEqual(mount.location, (0, 16))
        self.assertFalse(mount.required)

        extra = block.port("extra")
        extra.role = "output"
        block.update_port(extra)
        self.assertEqual(
            (block.port("extra").role, block.port("extra").domain), ("output", "signal")
        )
        extra.role = "power"
        with self.assertRaises(ValueError):
            block.update_port(extra)

        mount.display_name = "Anchor"
        mount.location = (0, 12)
        block.update_port(mount)
        self.assertEqual(block.port("mount").display_name, "Anchor")
        self.assertEqual(block.port("mount").location, (0, 12))

        block.rename_port("mount", "anchor")
        self.assertEqual([item.id for item in block.ports()], ["anchor", "extra"])
        removed_port = block.remove_port("extra")
        self.assertEqual(removed_port.id, "extra")

    def test_update_port_preserves_required_without_dirtying_saved_component(self):
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("wired.hxc")
        block.add_port(
            Port(
                "mount",
                "Mount",
                "power",
                domain="translational_mechanical",
                location=(0, 10),
            )
        )
        block.add_interface_component(InterfaceComponent("if_mount", "mount", (0, 0)))
        block.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        block.connect(("if_mount", "mount"), ("mass", "a"))
        block.save()

        self.assertFalse(block.is_dirty)
        self.assertTrue(block.port("mount").required)
        block.update_port(block.port("mount"))
        self.assertFalse(block.is_dirty)
        self.assertTrue(block.port("mount").required)

        reopened = Project.open(self.root).open_component("wired.hxc")
        self.assertFalse(reopened.is_dirty)
        self.assertTrue(reopened.port("mount").required)
        reopened.update_port(
            Port(
                "mount",
                "Mount",
                "power",
                domain="translational_mechanical",
                location=(0, 10),
            )
        )
        self.assertFalse(reopened.is_dirty)
        self.assertTrue(reopened.port("mount").required)

    def test_edit_component_interface_components(self):
        project = Project.create(self.root, "example")
        project.save()

        block = project.open_component("spring_mass_block.hxc")
        block.add_port(
            Port(
                "anchor",
                "Anchor",
                "power",
                domain="translational_mechanical",
                location=(0, 12),
            )
        )
        iface = block.add_interface_component(
            InterfaceComponent("if_anchor", "anchor", (0, 4), rotation=90)
        )
        self.assertIsInstance(iface, InterfaceComponent)
        self.assertEqual(
            (iface.id, iface.port, iface.position, iface.rotation),
            ("if_anchor", "anchor", (0, 4), 90),
        )
        iface.position = (0, 8)
        iface.rotation = 0
        block.update_interface_component(iface)
        block.rename_interface_component("if_anchor", "anchor_node")
        self.assertEqual(
            [item.id for item in block.interface_components()], ["anchor_node"]
        )

        block.add_builtin_component("spring", "mechanical", "linear_spring", (80, 4))
        block.add_builtin_component("mass", "mechanical", "mass", (160, 0))
        unwired_snapshot = block.snapshot()
        self.assertFalse(block.port("anchor").required)
        block.connect(("anchor_node", "anchor"), ("spring", "a"))
        block.connect(("spring", "b"), ("mass", "a"))
        self.assertEqual(block.required_port_groups(), [["anchor"]])
        self.assertTrue(block.port("anchor").required)
        self.assertTrue(block.ports()[0].required)
        self.assertTrue(block.snapshot().ports()[0].required)
        self.assertFalse(unwired_snapshot.ports()[0].required)
        removed_required = block.fork().remove_port("anchor")
        self.assertTrue(removed_required.required)
        other = project.open_component("reused_port.hxc")
        readded = other.add_port(removed_required)
        self.assertFalse(readded.required)
        self.assertFalse(other.port("anchor").required)
        other.save()
        saved_other = json.loads(Path(other.file_path).read_text(encoding="utf-8"))[
            "component"
        ]
        self.assertFalse(saved_other["ports"][0]["required"])
        self.assertEqual(block.validate(), [])
        block.save()
        reopened = Project.open(self.root).open_component("spring_mass_block.hxc")
        self.assertTrue(reopened.port("anchor").required)

        model = project.open_model("assembled.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.add_component("assembly", block, (80, 0))
        model.connect(("support", "mechanical"), ("assembly", "anchor"))
        self.assertEqual(model.validate(), [])
        model.save()

        removed_iface = block.remove_interface_component("anchor_node")
        self.assertEqual(removed_iface.id, "anchor_node")
        self.assertEqual(block.interface_components(), [])
        self.assertFalse(block.port("anchor").required)

    def test_project_directory_and_dependency_properties(self):
        project = Project.create(self.root / "src", "source-project")
        project.save()
        self.assertEqual(project.models_dir, str(self.root / "src" / "models"))
        self.assertEqual(project.components_dir, str(self.root / "src" / "components"))
        self.assertEqual(project.data_dir, str(self.root / "src" / "data"))
        self.assertEqual(
            project.dependencies_dir,
            str(self.root / "src" / ".hrafnix" / "dependencies"),
        )
        self.assertEqual(project.dependencies, {})

    def test_document_fork_and_copy_to_project(self):
        project = Project.create(self.root / "src", "source-project")
        project.save()
        target = Project.create(self.root / "dst", "target-project")
        target.save()

        for kind, filename, copy_name in (
            ("model", "example.hxm", "copied.hxm"),
            ("component", "example.hxc", "copied.hxc"),
        ):
            with self.subTest(kind=kind):
                doc = getattr(project, f"open_{kind}")(filename)
                doc.name = "Original"
                doc.save()

                forked = doc.fork()
                forked.name = "Forked"
                self.assertEqual(doc.name, "Original")
                self.assertEqual(forked.name, "Forked")

                copied = doc.copy_to_project(target, copy_name)
                self.assertTrue(copied.is_in_memory)
                self.assertEqual(copied.file_name, copy_name)
                self.assertEqual(copied.name, "Original")
                copied.save()
                self.assertEqual(getattr(target, f"list_{kind}_files")(), [copy_name])

    def test_distinct_model_and_component_snapshot_restore(self):
        project = Project.create(self.root, "example")
        project.save()

        model = project.open_model("snap.hxm")
        model.name = "Initial model"
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.save()

        saved_model_snap = model.snapshot()
        self.assertIsInstance(saved_model_snap, ModelSnapshot)
        self.assertEqual(saved_model_snap.name, "Initial model")
        self.assertEqual([c.id for c in saved_model_snap.components()], ["support"])

        model.name = "Intermediate model"
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))
        mid_model_snap = model.snapshot()
        self.assertEqual(len(mid_model_snap.connections()), 1)

        model.name = "Later model"
        model.remove_component("mass")
        self.assertEqual([c.id for c in model.components()], ["support"])

        model.restore_snapshot(mid_model_snap)
        self.assertEqual(model.name, "Intermediate model")
        self.assertEqual([c.id for c in model.components()], ["support", "mass"])
        self.assertEqual(len(model.connections()), 1)
        self.assertTrue(model.is_dirty)

        model.restore_snapshot(saved_model_snap)
        self.assertEqual(model.name, "Initial model")
        self.assertEqual([c.id for c in model.components()], ["support"])
        self.assertEqual(model.connections(), [])
        self.assertFalse(model.is_dirty)

        component = project.open_component("snap.hxc")
        component.name = "Initial component"
        component.add_port(
            Port("anchor", "Anchor", "power", domain="translational_mechanical")
        )
        component.add_interface_component(
            InterfaceComponent("if_anchor", "anchor", (0, 0))
        )
        component.save()

        comp_snap = component.snapshot()
        self.assertIsInstance(comp_snap, ComponentSnapshot)
        self.assertEqual(comp_snap.name, "Initial component")
        self.assertEqual([p.id for p in comp_snap.ports()], ["anchor"])
        self.assertEqual(
            [i.id for i in comp_snap.interface_components()], ["if_anchor"]
        )

        component.name = "Changed component"
        component.remove_port("anchor")
        self.assertEqual(component.ports(), [])

        with self.assertRaises(TypeError):
            model.restore_snapshot(comp_snap)  # ty: ignore[invalid-argument-type]
        with self.assertRaises(TypeError):
            component.restore_snapshot(saved_model_snap)  # ty: ignore[invalid-argument-type]

        component.restore_snapshot(comp_snap)
        self.assertEqual(component.name, "Initial component")
        self.assertEqual([p.id for p in component.ports()], ["anchor"])
        self.assertEqual(
            [i.id for i in component.interface_components()], ["if_anchor"]
        )
        self.assertFalse(component.is_dirty)

    def test_inspect_and_edit_model_global_settings(self):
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

        with self.assertRaises(KeyError):
            settings["g_missing"] = "1.0"
        self.assertFalse(model.is_dirty)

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

        reopened = Project.open(self.root).open_model("timing.hxm")
        self.assertEqual(reopened.global_settings()["g_stop_time"], "5.0")
        self.assertEqual(
            reopened.global_settings().units("g_time_step"), "u_time_millisecond"
        )

    def test_edit_constraints_for_models_and_components(self):
        project = Project.create(self.root, "example")
        project.save()

        for kind, filename in (("model", "rules.hxm"), ("component", "rules.hxc")):
            with self.subTest(kind=kind):
                doc = getattr(project, f"open_{kind}")(filename)
                constraint = Constraint("false", "Must hold.")
                doc.update_constraints([constraint])
                self.assertEqual(doc.constraints(), [constraint])
                diagnostics = doc.validate()
                self.assertTrue(
                    any("Must hold." in item.message for item in diagnostics)
                )

                (fetched,) = doc.constraints()
                fetched.expression = "true"
                fetched.message = "Always holds."
                doc.update_constraints([fetched])
                self.assertEqual(doc.validate(), [])

                snap = doc.snapshot()
                self.assertEqual(snap.constraints(), [fetched])

                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(reopened.constraints(), [fetched])

    def test_edit_translations_for_models_and_components(self):
        project = Project.create(self.root, "example")
        project.save()

        for kind, filename in (("model", "i18n.hxm"), ("component", "i18n.hxc")):
            with self.subTest(kind=kind):
                doc = getattr(project, f"open_{kind}")(filename)
                translations = doc.translations()
                self.assertIsInstance(translations, Translations)
                translations.language = "en"
                translations.set_entry("Hello", "de", "Hallo")
                doc.update_translations(translations)
                self.assertEqual(doc.translations(), translations)

                snap = doc.snapshot()
                self.assertEqual(snap.translations(), translations)

                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(reopened.translations(), translations)

    def test_edit_foreground_and_background_decorations(self):
        project = Project.create(self.root, "example")
        project.save()

        with self.assertRaises(ValueError):
            ForegroundDecoration.from_image("bad", (0, 0), (10, 10), "a.png", "stretch")  # ty: ignore[invalid-argument-type]

        for kind, filename in (("model", "decor.hxm"), ("component", "decor.hxc")):
            with self.subTest(kind=kind):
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

                label.position = (12, 24)
                label.dimensions = (110, 32)
                label.text = "Spring-Mass"
                label.font_size = 1600
                doc.update_foreground_decoration(label)
                doc.rename_foreground_decoration("title", "heading")
                self.assertEqual(
                    doc.foreground_decoration("heading").text, "Spring-Mass"
                )

                frame.position = (5, 5)
                frame.dimensions = (220, 140)
                doc.update_background_decoration(frame)
                doc.rename_background_decoration("box", "panel")
                self.assertEqual(
                    doc.background_decoration("panel").dimensions, (220, 140)
                )

                snap = doc.snapshot()
                self.assertEqual(
                    [d.id for d in snap.foreground_decorations()],
                    ["heading", "diagram"],
                )
                self.assertEqual(
                    [d.id for d in snap.background_decorations()], ["panel"]
                )

                doc.save()
                reopened = getattr(Project.open(self.root), f"open_{kind}")(filename)
                self.assertEqual(
                    reopened.foreground_decoration("diagram").image_fit, "cover"
                )
                self.assertEqual(
                    reopened.background_decoration("panel").position, (5, 5)
                )

                removed_fg = doc.remove_foreground_decoration("diagram")
                self.assertEqual(removed_fg.id, "diagram")
                removed_bg = doc.remove_background_decoration("panel")
                self.assertEqual(removed_bg.id, "panel")
                self.assertEqual(doc.background_decorations(), [])

    def test_repr_and_diagnostic_equality(self):
        project = Project.create(self.root, "example")
        model = project.open_model("repr.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        self.assertIn("Project(", repr(project))
        self.assertIn("Model(", repr(model))
        self.assertIn("ComponentInstance(", repr(mass))
        mass.parameters["p_mass"] = "3.0"
        self.assertNotEqual(mass, model.component("mass"))
        model.update_component(mass)
        self.assertEqual(mass, model.component("mass"))
        self.assertIn("ParameterValues(", repr(mass.parameters))
        self.assertIn("GlobalSettings(", repr(model.global_settings()))
        model.update_constraints([Constraint("false", "Broken")])
        self.assertEqual(model.validate(), model.validate())
        self.assertIn("Diagnostic(", repr(model.validate()[0]))

    def test_optional_fields_repr_like_python(self):
        port = Port("a", "A", "petri-net")
        self.assertEqual(
            repr(port),
            'Port(id="a", display_name="A", role="petri-net", domain=None, '
            "location=(0, 0), required=False)",
        )
        self.assertNotIn("Some(", repr(Port("b", "B", "input", domain="signal")))

    def test_port_domains_are_discoverable(self):
        self.assertIn("signal", Port.domains("input"))
        self.assertIn("translational_mechanical", Port.domains("power"))
        self.assertEqual(Port.domains("petri-net"), [])
        with self.assertRaises(ValueError):
            Port.domains("bogus")  # ty: ignore[invalid-argument-type]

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

    def test_datastore_mapping_protocol_and_typed_values(self):
        model = Project.create(self.root, "example").open_model("dict.hxm")
        settings = model.global_settings()
        self.assertEqual(list(settings), settings.keys())
        self.assertEqual(dict(settings.items()), settings.to_dict())
        self.assertEqual(settings.values(), list(settings.to_dict().values()))
        self.assertEqual(settings.get("missing", "fallback"), "fallback")
        self.assertEqual(settings.description("g_time_step"), "Simulation time step")
        self.assertIn("u_time_millisecond", settings.allowed_units("g_time_step"))
        with self.assertRaises(KeyError):
            settings.allowed_units("missing")

        settings["g_stop_time"] = 5
        settings["g_time_step"] = 0.25
        self.assertEqual(settings["g_stop_time"], "5.0")
        self.assertEqual(settings["g_time_step"], "0.25")
        with self.assertRaises(ValueError):
            settings["g_time_step"] = float("nan")
        model.update_global_settings(settings)
        self.assertEqual(model.validate(), [])

    def test_datastore_integer_overflow_leaves_value_unchanged(self):
        model = Project.create(self.root, "example").open_model("integer.hxm")
        settings = model.global_settings()
        key = "g_stop_time"
        settings[key] = 2**63 - 1
        self.assertEqual(settings[key], "9223372036854775807.0")
        for value in (2**63 + 1, -(2**63) - 1):
            with self.subTest(value=value), self.assertRaises(OverflowError):
                settings[key] = value
        self.assertEqual(settings[key], "9223372036854775807.0")

    def test_datastore_i64_min_integer_validates(self):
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

        model = project.open_model("typed_int.hxm")
        instance = model.add_component("typed", block, (0, 0))
        instance.parameters["p_count"] = -(2**63)
        self.assertEqual(instance.parameters["p_count"], "-9223372036854775807 - 1")
        model.update_component(instance)
        self.assertEqual(model.validate(), [])

    def test_datastore_separator_description(self):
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

        model = project.open_model("separator.hxm")
        instance = model.add_component("sep", block, (0, 0))
        self.assertEqual(instance.parameters.item_kind("p_section"), "separator")
        self.assertEqual(instance.parameters.description("p_section"), "Integer bounds")

    def test_datastore_scalar_views_follow_definition_order(self):
        model = Project.create(self.root, "example").open_model("order.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        parameters = mass.parameters
        expected = [(key, parameters[key]) for key in parameters.keys()]
        self.assertEqual(parameters.items(), expected)
        self.assertEqual(parameters.values(), [value for _, value in expected])
        self.assertEqual(list(parameters.to_dict().items()), expected)

    def test_diagnostics_identify_offending_item(self):
        model = Project.create(self.root, "example").open_model("paths.hxm")
        settings = model.global_settings()
        settings["g_time_step"] = "0.0"
        model.update_global_settings(settings)
        diagnostic = next(d for d in model.validate() if d.item_path)
        self.assertEqual(diagnostic.item_path, "g_time_step")
        self.assertEqual(
            diagnostic.key, "expression_engine_evaluation_value_not_above_minimum"
        )
        self.assertIn("must be greater than", diagnostic.message)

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

    def test_edit_context_managers_submit_on_clean_exit(self):
        project = Project.create(self.root, "example")
        model = project.open_model("ctx.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))

        with model.edit_component("mass") as mass:
            mass.parameters["p_mass"] = 2.5
        self.assertEqual(model.component("mass").parameters["p_mass"], "2.5")

        with self.assertRaises(RuntimeError):
            with model.edit_component("mass") as mass:
                mass.parameters["p_mass"] = 9.0
                raise RuntimeError("abort")
        self.assertEqual(model.component("mass").parameters["p_mass"], "2.5")

        with model.edit_global_settings() as settings:
            settings["g_stop_time"] = 3.0
        self.assertEqual(model.global_settings()["g_stop_time"], "3.0")

        with model.edit_connection(("support", "mechanical"), ("mass", "a")) as wire:
            wire.midpoints = [(40, 4)]
        self.assertEqual(model.connections()[0].midpoints, [(40, 4)])
        with self.assertRaises(KeyError):
            with model.edit_connection(("mass", "a"), ("support", "mechanical")):
                pass

        with model.edit_constraints() as constraints:
            constraints.append(Constraint("true", "Always"))
        self.assertEqual(len(model.constraints()), 1)

        block = project.open_component("block.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power", domain="translational_mechanical")
        )
        with block.edit_port("anchor") as port:
            port.display_name = "Mount"
        self.assertEqual(block.port("anchor").display_name, "Mount")
        with block.edit_gui_metadata() as gui:
            gui.width = 64
        self.assertEqual(block.gui_metadata().width, 64)

    def test_component_instance_edits_merge_placement_and_parameter_changes(self):
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                doc.add_builtin_component("mass", "mechanical", "mass", (0, 0))
                with doc.edit_component("mass") as outer:
                    outer.parameters["p_mass"] = 2.0
                    with doc.edit_component("mass") as inner:
                        inner.position = (20, 10)
                        inner.parameters["p_initial_position"] = 0.5
                mass = doc.component("mass")
                self.assertEqual(mass.position, (20, 10))
                self.assertEqual(mass.parameters["p_mass"], "2.0")
                self.assertEqual(mass.parameters["p_initial_position"], "0.5")

                with self.assertRaises(HrafnixError) as error:
                    with doc.edit_component("mass") as outer:
                        outer.position = (40, 10)
                        outer.parameters["p_mass"] = 4.0
                        with doc.edit_component("mass") as inner:
                            inner.parameters["p_mass"] = 3.0
                self.assertEqual(
                    error.exception.diagnostics[0].item_path,
                    "components/mass/parameters/p_mass",
                )
                self.assertEqual(doc.component("mass").position, (20, 10))
                self.assertEqual(doc.component("mass").parameters["p_mass"], "3.0")

    def test_connection_edits_reject_stale_routes_and_leave_new_endpoints(self):
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                doc.add_builtin_component(
                    "support", "mechanical", "fixed_support", (0, 4)
                )
                doc.add_builtin_component(
                    "spring", "mechanical", "linear_spring", (80, 4)
                )
                doc.add_builtin_component("mass", "mechanical", "mass", (160, 0))
                source, old, new = (
                    ("support", "mechanical"),
                    ("spring", "a"),
                    ("mass", "a"),
                )
                doc.connect(source, old)
                with self.assertRaises(HrafnixError):
                    with doc.edit_connection(source, old) as outer:
                        outer.midpoints = [(40, 4)]
                        with doc.edit_connection(source, old) as inner:
                            inner.destination = new
                            inner.midpoints = [(60, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (new, [(60, 4)]))
                with doc.edit_connection(source, new):
                    doc.disconnect(source, new)
                self.assertEqual(doc.connections(), [])

    def test_connection_edits_accept_identical_overlapping_reconnection(self):
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                doc.add_builtin_component(
                    "support", "mechanical", "fixed_support", (0, 4)
                )
                doc.add_builtin_component(
                    "spring", "mechanical", "linear_spring", (80, 4)
                )
                doc.add_builtin_component("mass", "mechanical", "mass", (160, 0))
                source, old, new = (
                    ("support", "mechanical"),
                    ("spring", "a"),
                    ("mass", "a"),
                )
                doc.connect(source, old)
                with doc.edit_connection(source, old) as outer:
                    outer.destination = new
                    outer.midpoints = [(60, 4)]
                    with doc.edit_connection(source, old) as inner:
                        inner.destination = new
                        inner.midpoints = [(60, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (new, [(60, 4)]))

                with self.assertRaises(HrafnixError):
                    with doc.edit_connection(source, new) as outer:
                        outer.destination = old
                        outer.midpoints = [(40, 4)]
                        with doc.edit_connection(source, new) as inner:
                            inner.destination = old
                            inner.midpoints = [(20, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (old, [(20, 4)]))

    def test_document_collection_edits_use_their_safe_merge_granularity(self):
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                doc.update_constraints([Constraint("true", "Baseline")])
                with self.assertRaises(HrafnixError):
                    with doc.edit_constraints() as outer:
                        outer[0].message = "Outer"
                        with doc.edit_constraints() as inner:
                            inner[0].message = "Inner"
                self.assertEqual(doc.constraints()[0].message, "Inner")

                with doc.edit_translations() as outer:
                    outer.set_entry("Hello", "de", "Hallo")
                    with doc.edit_translations() as inner:
                        inner.set_entry("Bye", "de", "Tschüss")
                self.assertEqual(
                    doc.translations().entries,
                    {"Hello": {"de": "Hallo"}, "Bye": {"de": "Tschüss"}},
                )

    def test_component_presentation_edits_preserve_independent_changes(self):
        doc = Project.create(self.root, "example").open_component("edit.hxc")
        with doc.edit_gui_metadata() as outer:
            outer.width = 64
            with doc.edit_gui_metadata() as inner:
                inner.height = 48
        self.assertEqual(
            (doc.gui_metadata().width, doc.gui_metadata().height), (64, 48)
        )

        for id in ("anchor", "other"):
            doc.add_port(Port(id, id, "power", domain="translational_mechanical"))
        with doc.edit_port("anchor") as outer:
            outer.display_name = "Anchor"
            with doc.edit_port("anchor") as inner:
                inner.location = (8, 4)
        self.assertEqual(
            (doc.port("anchor").display_name, doc.port("anchor").location),
            ("Anchor", (8, 4)),
        )

        doc.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        doc.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        doc.connect(("node", "anchor"), ("mass", "a"))
        with doc.edit_interface_component("node") as outer:
            outer.position = (0, 8)
            with doc.edit_interface_component("node") as inner:
                inner.port = "other"
        self.assertEqual(doc.interface_component("node").position, (0, 8))
        self.assertEqual(doc.connections()[0].source, ("node", "other"))

        doc.add_foreground_decoration(
            ForegroundDecoration.from_text("title", (0, 0), (40, 10), "Old", 1400)
        )
        doc.add_background_decoration(
            BackgroundDecoration.from_frame("frame", (0, 0), (80, 40))
        )
        for edit, read, id in (
            (doc.edit_foreground_decoration, doc.foreground_decoration, "title"),
            (doc.edit_background_decoration, doc.background_decoration, "frame"),
        ):
            with self.subTest(decoration=id), edit(id) as outer:
                outer.position = (4, 8)
                with edit(id) as inner:
                    inner.dimensions = (100, 60)
            self.assertEqual(
                (read(id).position, read(id).dimensions), ((4, 8), (100, 60))
            )

    def test_global_settings_edits_preserve_newer_unrelated_changes(self):
        model = Project.create(self.root, "example").open_model("settings.hxm")
        with model.edit_global_settings():
            with model.edit_global_settings() as inner:
                inner["g_stop_time"] = 3.0
        self.assertEqual(model.global_settings()["g_stop_time"], "3.0")

        with model.edit_global_settings() as outer:
            outer["g_start_time"] = 1.0
            outer["g_stop_time"] = 4.0
            with model.edit_global_settings() as inner:
                inner["g_stop_time"] = 4.0
                inner["g_time_step"] = 0.5

        settings = model.global_settings()
        self.assertEqual(settings["g_start_time"], "1.0")
        self.assertEqual(settings["g_stop_time"], "4.0")
        self.assertEqual(settings["g_time_step"], "0.5")

    def test_global_settings_edit_conflict_does_not_partially_commit(self):
        model = Project.create(self.root, "example").open_model("settings.hxm")
        original_start = model.global_settings()["g_start_time"]
        with self.assertRaises(HrafnixError) as error:
            with model.edit_global_settings() as outer:
                with model.edit_global_settings() as inner:
                    inner["g_stop_time"] = 3.0
                    outer["g_start_time"] = 1.0
                    outer["g_stop_time"] = 4.0

        (diagnostic,) = error.exception.diagnostics
        self.assertEqual(diagnostic.item_path, "global_settings/g_stop_time")
        self.assertIn("g_stop_time", str(error.exception))
        settings = model.global_settings()
        self.assertEqual(settings["g_stop_time"], "3.0")
        self.assertEqual(settings["g_start_time"], original_start)

    def test_global_settings_unit_change_conflicts_with_value_change(self):
        model = Project.create(self.root, "example").open_model("settings.hxm")
        original_step = model.global_settings()["g_time_step"]
        with self.assertRaises(HrafnixError):
            with model.edit_global_settings() as outer:
                outer["g_time_step"] = 0.5
                with model.edit_global_settings() as inner:
                    inner.set_units("g_time_step", "u_time_millisecond")
        settings = model.global_settings()
        self.assertEqual(settings["g_time_step"], original_step)
        self.assertEqual(settings.units("g_time_step"), "u_time_millisecond")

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
