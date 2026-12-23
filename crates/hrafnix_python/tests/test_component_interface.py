import json
import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    GuiMetadata,
    InterfaceComponent,
    Port,
    Project,
)


class ComponentInterfaceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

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

    def test_port_domains_are_discoverable(self):
        self.assertIn("signal", Port.domains("input"))
        self.assertIn("translational_mechanical", Port.domains("power"))
        self.assertEqual(Port.domains("petri-net"), [])
        with self.assertRaises(ValueError):
            Port.domains("bogus")  # ty: ignore[invalid-argument-type]
