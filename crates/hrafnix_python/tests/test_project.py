import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    Component,
    ComponentSnapshot,
    Diagnostic,
    HrafnixError,
    InterfaceComponent,
    Model,
    ModelSnapshot,
    Port,
    Project,
)


class ProjectAndDocumentTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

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
