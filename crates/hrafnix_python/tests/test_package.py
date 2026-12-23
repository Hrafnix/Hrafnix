import tempfile
import unittest
from importlib.resources import files
from pathlib import Path
from typing import get_type_hints

from hrafnix import (
    Component,
    Constraint,
    Diagnostic,
    GlobalSettings,
    Model,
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

        # Verify every public member on Project, Model, and Component has resolvable hints.
        for cls in (Project, Model, Component):
            for name, member in vars(cls).items():
                if name.startswith("_"):
                    continue
                target = member.fget if isinstance(member, property) else member
                if isinstance(target, (classmethod, staticmethod)):
                    target = target.__func__
                with self.subTest(cls=cls.__name__, member=name):
                    self.assertTrue(get_type_hints(target))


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
        port = Port("a", "A", "petri-net")
        self.assertEqual(
            repr(port),
            'Port(id="a", display_name="A", role="petri-net", domain=None, '
            "location=(0, 0), required=False)",
        )
        self.assertNotIn("Some(", repr(Port("b", "B", "input", domain="signal")))
