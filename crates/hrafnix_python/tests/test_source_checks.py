import tempfile
import unittest
from pathlib import Path

from hrafnix import HrafnixError, Port, Project


class SourceCheckTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def _project_with_placed_component(self, name):
        project = Project.create(self.root / name, name)
        project.save()
        sub = project.open_component("sub.hxc")
        sub.add_port(Port("output", "Out", "output", domain="signal"))
        sub.save()
        model = project.open_model("m.hxm")
        model.add_component("block", sub, (0, 0))
        model.save()
        return project, sub, model

    def test_stale_source_detected_and_refresh_syncs(self):
        # Why: A placed instance whose definition file changed underneath must be reported, not silently kept.

        # Verify the stale diagnostic names the instance and file, and refresh_component() resynchronizes the interface.
        _project, sub, model = self._project_with_placed_component("stale")
        sub.add_port(Port("extra", "Extra", "input", domain="signal"))
        sub.save()
        with self.assertRaises(HrafnixError) as error:
            model.check_component_sources()
        (diagnostic,) = error.exception.diagnostics
        self.assertEqual(diagnostic.key, "design_instance_source_stale")
        self.assertEqual(diagnostic.level, "error")
        self.assertEqual(diagnostic.object_path, "block")
        self.assertIn("sub.hxc", diagnostic.message)
        self.assertEqual(model.refresh_component("block"), [])
        self.assertEqual(model.component("block").port_ids, ["output", "extra"])
        model.check_component_sources()

    def test_missing_source_file_detected(self):
        # Why: Deleting a definition file under a placed instance must surface as an I/O diagnostic.

        # Verify the diagnostic names the instance and the missing file.
        project, _sub, model = self._project_with_placed_component("missing")
        Path(project.components_dir, "sub.hxc").unlink()
        with self.assertRaises(HrafnixError) as error:
            model.check_component_sources()
        (diagnostic,) = error.exception.diagnostics
        self.assertEqual(diagnostic.key, "files_io_not_found")
        self.assertEqual(diagnostic.level, "error")
        self.assertEqual(diagnostic.object_path, "block")
        self.assertIn("sub.hxc", diagnostic.message)

    def test_corrupt_source_file_detected(self):
        # Why: A definition file that is no longer valid JSON must be reported with a syntax diagnostic.

        # Verify the diagnostic names the instance whose source cannot be parsed.
        project, _sub, model = self._project_with_placed_component("corrupt")
        Path(project.components_dir, "sub.hxc").write_text("not json", encoding="utf-8")
        with self.assertRaises(HrafnixError) as error:
            model.check_component_sources()
        (diagnostic,) = error.exception.diagnostics
        self.assertEqual(diagnostic.key, "files_json_syntax")
        self.assertEqual(diagnostic.level, "error")
        self.assertEqual(diagnostic.object_path, "block")

    def test_refresh_removes_wires_to_deleted_ports(self):
        # Why: When a definition drops a port, refresh must detach referencing wires instead of leaving them dangling.

        # Verify refresh returns the removed wires and the model no longer references the port.
        project = Project.create(self.root / "refresh", "refresh")
        project.save()
        source = project.open_component("source.hxc")
        source.add_port(Port("output", "Out", "output", domain="signal"))
        source.save()
        sink = project.open_component("sink.hxc")
        sink.add_port(Port("in", "In", "input", domain="signal"))
        sink.save()
        model = project.open_model("m.hxm")
        model.add_component("src", source, (0, 0))
        model.add_component("snk", sink, (80, 0))
        model.connect(("src", "output"), ("snk", "in"))
        model.save()
        source.remove_port("output")
        source.save()
        removed = model.refresh_component("src")
        self.assertEqual(
            [(wire.source, wire.destination) for wire in removed],
            [(("src", "output"), ("snk", "in"))],
        )
        self.assertEqual(model.connections(), [])
        self.assertEqual(model.component("src").port_ids, [])
