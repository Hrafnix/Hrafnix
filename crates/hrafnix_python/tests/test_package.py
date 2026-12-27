import copy
import tempfile
import unittest
from importlib.resources import files
from pathlib import Path
from typing import Any, get_type_hints

import hrafnix
from hrafnix import (
    Component,
    Constraint,
    Diagnostic,
    GlobalSettings,
    HrafnixError,
    Model,
    ParameterDefinition,
    ParameterValues,
    Port,
    Project,
)


class PackageTests(unittest.TestCase):
    def test_installed_package_includes_typing_files(self):
        # Why: Installed wheels must ship PEP 561 typing metadata so type checkers can resolve the native extension.

        # Verify the package contains both the extension stub and py.typed marker.
        package = files("hrafnix")
        self.assertTrue(package.joinpath("_internal.pyi").is_file())
        self.assertTrue(package.joinpath("py.typed").is_file())

    def test_public_wrapper_annotations_are_available_at_runtime(self):
        # Why: Public wrapper methods should resolve type hints at runtime without broken forward references.

        # Verify key method annotations resolve to the public wrapper classes.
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

        # Verify every public member on every public class has resolvable hints.
        public_classes = [
            obj
            for name in hrafnix.__all__
            if isinstance(obj := getattr(hrafnix, name), type)
        ]
        for cls in public_classes:
            for name, member in vars(cls).items():
                if name.startswith("_"):
                    continue
                target = member.fget if isinstance(member, property) else member
                if isinstance(target, (classmethod, staticmethod)):
                    target = target.__func__
                with self.subTest(cls=cls.__name__, member=name):
                    self.assertTrue(get_type_hints(target))

    def test_error_diagnostics_are_public_wrappers(self):
        # Why: Raised HrafnixError instances should expose public Diagnostic wrappers, not _internal objects.
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(HrafnixError) as error:
                Project.open(Path(directory))
            self.assertTrue(error.exception.diagnostics)
            for diagnostic in error.exception.diagnostics:
                self.assertIsInstance(diagnostic, Diagnostic)

    def test_wrong_wrapper_argument_types_raise_type_error(self):
        # Why: Passing wrong-type arguments should raise TypeError rather than leaking private _inner AttributeErrors.
        bad: Any = "not a wrapper"
        with tempfile.TemporaryDirectory() as directory:
            project = Project.create(Path(directory), "example")
            model = project.open_model("types.hxm")
            mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
            with self.assertRaisesRegex(TypeError, "expected ComponentInstance"):
                model.update_component(bad)
            with self.assertRaisesRegex(TypeError, "expected ParameterValues"):
                mass.parameters = bad
            with self.assertRaisesRegex(TypeError, "expected Constraint"):
                model.update_constraints([bad])
            with self.assertRaisesRegex(TypeError, "expected Constraint"):
                with model.edit_constraints() as constraints:
                    constraints.append(bad)
            with self.assertRaisesRegex(TypeError, "expected ParameterDefinition"):
                ParameterDefinition.table("t", "Table", [bad])

    def test_copying_detaches_values_and_rejects_handles(self):
        # Why: Copies of editable values must not alias the original, and handles have no unambiguous copy.
        with tempfile.TemporaryDirectory() as directory:
            project = Project.create(Path(directory), "example")
            model = project.open_model("copies.hxm")
            model.add_builtin_component(
                "support", "mechanical", "fixed_support", (0, 4)
            )
            model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
            model.connect(("support", "mechanical"), ("mass", "a"))
            instance = model.component("mass")

            def move(value: Any) -> None:
                value.position = (5, 5)

            def set_mass(value: Any) -> None:
                value["p_mass"] = 9.0

            def add_midpoint(value: Any) -> None:
                value.append_midpoint((1, 1))

            def set_stop_time(value: Any) -> None:
                value["g_stop_time"] = 7.0

            def rename(value: Any) -> None:
                value.display_name = "Renamed"

            def reword(value: Any) -> None:
                value.message = "Changed"

            def set_instance_mass(value: Any) -> None:
                value.parameters["p_mass"] = 9.0

            # Verify shallow and deep copies of editable values are equal but independent.
            cases: list[tuple[Any, Any]] = [
                (instance, move),
                (instance, set_instance_mass),
                (instance.parameters, set_mass),
                (model.connections()[0], add_midpoint),
                (model.global_settings(), set_stop_time),
                (Port("p", "P", "power-q", domain="translational_mechanical"), rename),
                (Constraint("true", "Always"), reword),
            ]
            for original, mutate in cases:
                for copier in (copy.copy, copy.deepcopy):
                    with self.subTest(type=type(original).__name__, copier=copier):
                        duplicate = copier(original)
                        self.assertIsNot(duplicate, original)
                        self.assertIs(type(duplicate), type(original))
                        self.assertEqual(duplicate, original)
                        mutate(duplicate)
                        self.assertNotEqual(duplicate, original)

            # Verify empty ParameterValues copy as ParameterValues rather than an empty constraint list.
            empty_component = project.open_component("empty.hxc")
            empty_component.save()
            empty_params = model.add_component(
                "empty", empty_component, (160, 0)
            ).parameters
            self.assertEqual(empty_params.keys(), [])
            for copier in (copy.copy, copy.deepcopy):
                with self.subTest(type="empty ParameterValues", copier=copier):
                    duplicate = copier(empty_params)
                    self.assertIsNot(duplicate, empty_params)
                    self.assertIs(type(duplicate), ParameterValues)
                    self.assertEqual(duplicate, empty_params)
                    self.assertEqual(duplicate.keys(), [])

            # Verify immutable values copy to themselves.
            builtin = project.search_builtin_components("spring")[0]
            for value in (
                model.snapshot(),
                builtin,
                ParameterDefinition.string("s", "S"),
            ):
                for copier in (copy.copy, copy.deepcopy):
                    with self.subTest(type=type(value).__name__, copier=copier):
                        self.assertIs(copier(value), value)

            # Verify shared handles and owner-bound views refuse to copy.
            handles: list[Any] = [project, model, project.open_component("c.hxc")]
            for value in handles:
                for copier in (copy.copy, copy.deepcopy):
                    with self.subTest(type=type(value).__name__, copier=copier):
                        with self.assertRaisesRegex(TypeError, "cannot be copied"):
                            copier(value)


class ReprTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_repr_and_diagnostic_equality(self):
        # Why: Public Python objects should render readable repr strings and support value equality for instances and diagnostics.

        # Verify repr formatting and value equality on Project, Model, and ComponentInstance.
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

        # Verify repr formatting on datastore objects and equality/repr on diagnostics.
        self.assertIn("ParameterValues(", repr(mass.parameters))
        self.assertIn("GlobalSettings(", repr(model.global_settings()))
        model.update_constraints([Constraint("false", "Broken")])
        self.assertEqual(model.validate(), model.validate())
        self.assertIn("Diagnostic(", repr(model.validate()[0]))

    def test_optional_fields_repr_like_python(self):
        # Why: Optional Rust fields should format using Python None/values in repr rather than Rust Option syntax.

        # Verify unset optional domain renders as None and set domain omits Some(...).
        port = Port("a", "A", "petri-net-c")
        self.assertEqual(
            repr(port),
            'Port(id="a", display_name="A", role="petri-net-c", domain=None, '
            "location=(0, 0), required=False)",
        )
        self.assertNotIn("Some(", repr(Port("b", "B", "input", domain="signal")))
