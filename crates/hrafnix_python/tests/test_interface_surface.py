import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    ForegroundDecoration,
    GuiMetadata,
    HrafnixError,
    InterfaceComponent,
    Port,
    Project,
)


class PortAndInterfaceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_port_set_type_updates_and_validates(self):
        # Why: set_type() replaces the role/domain pair in one call and enforces domain rules.

        # Verify valid transitions persist and invalid ones raise without mutating the port.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.add_port(Port("in", "In", "input", domain="signal"))
        port = block.port("in")
        port.set_type("output", "signal")
        block.update_port(port)
        persisted = block.port("in")
        self.assertEqual((persisted.role, persisted.domain), ("output", "signal"))
        with self.assertRaisesRegex(ValueError, "requires a power domain"):
            persisted.set_type("power-q")
        self.assertEqual((persisted.role, persisted.domain), ("output", "signal"))
        with self.assertRaisesRegex(ValueError, "unknown power domain"):
            persisted.set_type("power-q", "signal")
        persisted.set_type("petri-net-c", None)
        self.assertEqual((persisted.role, persisted.domain), ("petri-net-c", None))
        with self.assertRaisesRegex(ValueError, "unknown port role"):
            persisted.set_type("bogus", None)  # type: ignore

    def test_port_domain_lists_cover_signal_roles(self):
        # Why: Editors need the domain list per role to build port pickers.

        # Verify the bidirectional-signal role reports exactly the signal domains.
        self.assertEqual(
            Port.domains("bidirectional-signal"),
            ["signal", "signal_nd", "signal_2d", "signal_3d"],
        )

    def test_port_id_collisions(self):
        # Why: Port identifiers must stay unique within a component.

        # Verify duplicate adds are rejected and renaming a port to its own id is a no-op.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        with self.assertRaises(HrafnixError) as error:
            block.add_port(Port("anchor", "Other", "input", domain="signal"))
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_duplicate_port_id", "error")],
        )
        block.rename_port("anchor", "anchor")
        self.assertEqual([port.id for port in block.ports()], ["anchor"])

    def test_interface_component_validations(self):
        # Why: Interface nodes bind one-per-port and must reference live ports and unique ids.

        # Verify each violation raises its design/file diagnostic without partial state.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        block.add_port(
            Port("other", "Other", "power-q", domain="translational_mechanical")
        )
        block.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        block.add_interface_component(InterfaceComponent("node2", "other", (8, 0)))

        # A second interface node cannot bind the same port.
        with self.assertRaises(HrafnixError) as error:
            block.add_interface_component(
                InterfaceComponent("stray", "anchor", (16, 0))
            )
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_duplicate_interface_component_port", "error")],
        )

        # Renaming onto an existing interface id is rejected.
        with self.assertRaises(HrafnixError) as error:
            block.rename_interface_component("node", "node2")
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_duplicate_component_id", "error")],
        )

        # Binding an interface node to an unknown port is rejected; the binding is unchanged.
        node = block.interface_component("node")
        node.port = "missing"
        with self.assertRaises(HrafnixError) as error:
            block.update_interface_component(node)
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_component_port_not_found", "error")],
        )
        self.assertEqual(block.interface_component("node").port, "anchor")

        # Adding an interface node for an unknown port is rejected.
        with self.assertRaises(HrafnixError) as error:
            block.add_interface_component(
                InterfaceComponent("stray2", "missing", (24, 0))
            )
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_component_port_not_found", "error")],
        )

        # Unknown interface ids raise on lookup and removal.
        with self.assertRaises(HrafnixError) as error:
            block.interface_component("missing")
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_component_interface_component_not_found", "error")],
        )
        with self.assertRaises(HrafnixError) as error:
            block.remove_interface_component("missing")
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_component_interface_component_not_found", "error")],
        )

    def test_removing_bound_port_cascades_bindings_and_wires(self):
        # Why: Removing a port must clean up its interface node and incident wires atomically.

        # Verify the cascade and that the nested instance now reports its unconnected required port.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        block.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        block.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        block.connect(("node", "anchor"), ("mass", "a"))
        block.save()
        removed = block.remove_port("anchor")
        self.assertEqual(removed.id, "anchor")
        self.assertEqual(block.ports(), [])
        self.assertEqual(block.interface_components(), [])
        self.assertEqual(block.connections(), [])
        (diagnostic,) = block.validate()
        self.assertEqual(diagnostic.key, "files_required_ports_unconnected")
        self.assertEqual(diagnostic.object_path, "mass")

    def test_interface_component_rotation_is_quarter_turns_only(self):
        # Why: Interface nodes snap to axis-aligned rotations only.

        # Verify invalid angles raise and quarter turns persist on the node.
        with self.assertRaisesRegex(ValueError, "rotation must be 0, 90, 180, or 270"):
            InterfaceComponent("x", "p", (0, 0), rotation=45)  # type: ignore
        node = InterfaceComponent("y", "p", (0, 0))
        node.rotation = 270
        self.assertEqual(node.rotation, 270)
        with self.assertRaisesRegex(ValueError, "rotation must be 0, 90, 180, or 270"):
            node.rotation = -90  # type: ignore

    def test_geometry_inputs_reject_out_of_range_values(self):
        # Why: GUI dimensions (u16) and port locations (unsigned) must reject out-of-range inputs.

        # Verify OverflowError for oversized widths and negative locations.
        gui = GuiMetadata(10, 10)
        with self.assertRaises(OverflowError):
            gui.width = 70000
        with self.assertRaises(OverflowError):
            Port("p", "P", "input", domain="signal", location=(-1, 0))

    def test_image_fit_values_round_trip(self):
        # Why: Image decorations remember their fit mode for later re-editing.

        # Verify contain and fill fit modes survive an add/fetch cycle.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.add_foreground_decoration(
            ForegroundDecoration.from_image(
                "diagram_contain", (0, 0), (10, 10), "a.png", "contain"
            )
        )
        model.add_foreground_decoration(
            ForegroundDecoration.from_image(
                "diagram_fill", (0, 0), (10, 10), "a.png", "fill"
            )
        )
        self.assertEqual(
            model.foreground_decoration("diagram_contain").image_fit, "contain"
        )
        self.assertEqual(model.foreground_decoration("diagram_fill").image_fit, "fill")

    def test_snapshot_metadata_and_equality(self):
        # Why: Snapshots carry document metadata that editors display and compare.

        # Verify metadata fields, canonical settings, gui state, ports, and value equality.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.name = "Named"
        model.description = "Desc"
        model.author = "Author"
        snapshot = model.snapshot()
        self.assertEqual(snapshot.name, "Named")
        self.assertEqual(snapshot.description, "Desc")
        self.assertEqual(snapshot.author, "Author")
        self.assertEqual(snapshot.minimum_version, "0.1")
        self.assertEqual(snapshot.global_settings()["g_stop_time"], "10.0")
        self.assertEqual(snapshot, model.snapshot())
        model.name = "Other"
        self.assertNotEqual(snapshot, model.snapshot())

        # Component snapshots default their name to the file stem and carry the gui/ports.
        block = project.open_component("b.hxc")
        gui = block.gui_metadata()
        gui.width = 64
        gui.height = 48
        block.update_gui_metadata(gui)
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        block.save()
        component_snapshot = block.snapshot()
        self.assertEqual(component_snapshot.name, "b")
        self.assertEqual(component_snapshot.description, "")
        self.assertEqual(component_snapshot.author, "")
        self.assertEqual(component_snapshot.minimum_version, "0.1")
        self.assertEqual(component_snapshot.gui_metadata().width, 64)
        self.assertEqual(component_snapshot.gui_metadata().height, 48)
        self.assertEqual([port.id for port in component_snapshot.ports()], ["anchor"])

    def test_translation_defaults_and_equality(self):
        # Why: New documents start with an English source language and an empty table.

        # Verify the defaults and that translations compare by content.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        translations = model.translations()
        self.assertEqual(translations.language, "en")
        self.assertEqual(dict(translations.entries), {})
        self.assertEqual(translations, model.translations())
