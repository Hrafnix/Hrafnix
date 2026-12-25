import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    Constraint,
    HrafnixError,
    InterfaceComponent,
    ParameterDefinition,
    Port,
    Project,
)


class InstanceLifecycleTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_model_fork_isolates_edits(self):
        # Why: fork() powers "save a copy and diverge"; the original must never see fork edits.

        # Verify components, parameters, connections, midpoints, and the name stay isolated,
        # and the fork's save_as writes an independent branch file.
        project = Project.create(self.root, "example")
        project.save()
        model = project.open_model("m.hxm")
        model.name = "Original"
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        mass = model.component("mass")
        mass.parameters["p_mass"] = "4.0"
        model.update_component(mass)
        wire = model.connect(("support", "mechanical"), ("mass", "a"))
        wire.append_midpoint((40, 4))
        model.update_connection(wire)
        model.save()
        bytes_before = Path(model.file_path).read_bytes()
        forked = model.fork()
        self.assertEqual(forked.file_name, "m.hxm")
        self.assertFalse(forked.is_in_memory)
        forked.rename_component("mass", "body")
        body = forked.component("body")
        body.parameters["p_mass"] = "9.0"
        forked.update_component(body)
        forked.disconnect(("support", "mechanical"), ("body", "a"))
        forked.name = "Forked"
        forked.save_as("branch.hxm")
        self.assertEqual([c.id for c in model.components()], ["support", "mass"])
        self.assertEqual(model.component("mass").parameters["p_mass"], "4.0")
        self.assertEqual(
            [(w.source, w.destination, w.midpoints) for w in model.connections()],
            [(("support", "mechanical"), ("mass", "a"), ((40, 4),))],
        )
        self.assertEqual(model.name, "Original")
        self.assertEqual(Path(model.file_path).read_bytes(), bytes_before)
        branch = Project.open(self.root).open_model("branch.hxm")
        self.assertEqual(branch.name, "Forked")
        self.assertEqual(sorted(c.id for c in branch.components()), ["body", "support"])
        self.assertEqual(sorted(project.list_model_files()), ["branch.hxm", "m.hxm"])

    def test_component_fork_isolates_edits(self):
        # Why: Component forks let editors branch a definition without touching the saved file.

        # Verify interface nodes, nested instances, and parameter definitions are isolated.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("b.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power", domain="translational_mechanical")
        )
        block.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        block.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        block.connect(("node", "anchor"), ("mass", "a"))
        block.save()
        forked = block.fork()
        self.assertEqual(forked.file_name, "b.hxc")
        forked.remove_interface_component("node")
        forked.rename_component("mass", "body")
        forked.update_parameter_definitions(
            [ParameterDefinition.number("p_extra", "Extra")]
        )
        self.assertEqual([i.id for i in block.interface_components()], ["node"])
        self.assertEqual([c.id for c in block.components()], ["mass"])
        self.assertEqual(block.parameter_definitions(), [])
        self.assertEqual([i.id for i in forked.interface_components()], [])
        self.assertEqual([c.id for c in forked.components()], ["body"])
        self.assertEqual([d.key for d in forked.parameter_definitions()], ["p_extra"])

    def test_copy_to_project_preserves_contents(self):
        # Why: copy_to_project() migrates a model into another project as a fresh draft.

        # Verify instances, parameter values, connection midpoints, and constraints survive.
        project = Project.create(self.root, "example")
        project.save()
        model = project.open_model("m.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        mass = model.component("mass")
        mass.parameters["p_mass"] = "4.0"
        model.update_component(mass)
        wire = model.connect(("support", "mechanical"), ("mass", "a"))
        wire.append_midpoint((40, 4))
        model.update_connection(wire)
        model.update_constraints([Constraint("true", "Always")])
        model.save()
        target = Project.create(self.root / "target", "target")
        target.save()
        copied = model.copy_to_project(target, "copy.hxm")
        copied.save()
        reopened = Project.open(self.root / "target").open_model("copy.hxm")
        self.assertEqual(
            sorted(c.id for c in reopened.components()), ["mass", "support"]
        )
        self.assertEqual(reopened.component("mass").parameters["p_mass"], "4.0")
        self.assertEqual(
            [(w.source, w.destination, w.midpoints) for w in reopened.connections()],
            [(("support", "mechanical"), ("mass", "a"), ((40, 4),))],
        )
        self.assertEqual(reopened.constraints(), [Constraint("true", "Always")])
        self.assertEqual(reopened.validate(), [])

    def test_removed_instance_rejects_stale_updates(self):
        # Why: Handles to removed instances must not silently resurrect them.

        # Verify updating a stale handle raises the not-found diagnostic.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        model.remove_component("mass")
        model.save()
        with self.assertRaises(HrafnixError) as error:
            model.update_component(mass)
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_model_component_not_found", "error")],
        )

    def test_missing_instance_lookups_and_edit_contexts(self):
        # Why: Lookups and edit contexts for unknown ids must fail loudly before any mutation.

        # Verify model and component documents raise their respective not-found diagnostics.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        model.save()
        with self.assertRaises(HrafnixError) as error:
            model.component("missing")
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_model_component_not_found", "error")],
        )
        entered = False
        with self.assertRaises(HrafnixError) as error:
            with model.edit_component("missing"):
                entered = True
        self.assertFalse(entered)
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_model_component_not_found", "error")],
        )
        block = project.open_component("b.hxc")
        reached = False
        with self.assertRaises(HrafnixError) as error:
            with block.edit_component("missing"):
                reached = True
        self.assertFalse(reached)
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("design_component_instance_not_found", "error")],
        )

        # Renaming hides the old id and exposes the new one.
        model.rename_component("mass", "renamed")
        with self.assertRaises(HrafnixError):
            model.component("mass")
        self.assertEqual(model.component("renamed").id, "renamed")

    def test_rename_and_placement_collisions_keep_the_model_clean(self):
        # Why: Failed renames and duplicate placements must leave the saved document clean.

        # Verify duplicate ids raise while the model stays clean, and same-id renames are no-ops.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        model.add_builtin_component("support", "mechanical", "fixed_support", (80, 0))
        model.save()
        self.assertFalse(model.is_dirty)
        model.rename_component("mass", "mass")
        self.assertFalse(model.is_dirty)
        with self.assertRaises(HrafnixError) as error:
            model.rename_component("mass", "support")
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_duplicate_component_id", "error")],
        )
        self.assertFalse(model.is_dirty)
        with self.assertRaises(HrafnixError) as error:
            model.add_builtin_component("mass", "mechanical", "mass", (160, 0))
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_duplicate_component_id", "error")],
        )
        self.assertFalse(model.is_dirty)

    def test_connection_source_retarget(self):
        # Why: Wires can be re-anchored to a different source endpoint.

        # Verify the source setter plus update_connection moves the whole endpoint.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("support2", "mechanical", "fixed_support", (0, 80))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))
        wire = model.connection(("support", "mechanical"), ("mass", "a"))
        wire.source = ("support2", "mechanical")
        model.update_connection(wire)
        self.assertEqual(
            [(w.source, w.destination) for w in model.connections()],
            [(("support2", "mechanical"), ("mass", "a"))],
        )

    def test_midpoint_normalization_and_append(self):
        # Why: Midpoint lists drop consecutive duplicates on assignment but keep non-consecutive repeats when appended.

        # Verify both behaviors through the connection edit path.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        wire = model.connect(("support", "mechanical"), ("mass", "a"))
        wire.midpoints = [(10, 10), (10, 10), (20, 20), (20, 20)]
        model.update_connection(wire)
        wire = model.connection(("support", "mechanical"), ("mass", "a"))
        self.assertEqual(wire.midpoints, ((10, 10), (20, 20)))
        wire.append_midpoint((10, 10))
        model.update_connection(wire)
        wire = model.connection(("support", "mechanical"), ("mass", "a"))
        self.assertEqual(wire.midpoints, ((10, 10), (20, 20), (10, 10)))

    def test_builtin_discovery_metadata(self):
        # Why: Editors show palette metadata before placing a component.

        # Verify the built-in info carries category, display name, description, ports, and parameters.
        project = Project.create(self.root, "example")
        (info,) = [
            entry
            for entry in project.list_builtin_components()
            if entry.plugin == "mechanical" and entry.component_key == "mass"
        ]
        self.assertEqual(info.version, 1)
        self.assertEqual(info.category, "inertia")
        self.assertEqual(info.display_name, "Mass")
        self.assertTrue(info.description)
        self.assertEqual(info.port_ids, ["a", "b"])
        self.assertEqual(
            info.parameter_keys,
            ["p_mass", "p_initial_position", "p_initial_velocity"],
        )

    def test_builtin_listing_is_sorted_and_plugin_filtered(self):
        # Why: Built-in listings must be deterministically sorted and handle unknown plugin filters cleanly.

        # Verify the full listing is sorted by (plugin, component, version) and unknown plugins yield nothing.
        project = Project.create(self.root, "example")
        entries = project.list_builtin_components()
        keys = [(e.plugin, e.component_key, e.version) for e in entries]
        self.assertEqual(keys, sorted(keys))
        self.assertEqual(project.list_builtin_components(plugin="no_such_plugin"), [])

    def test_explicit_builtin_version_placement(self):
        # Why: Callers can pin a specific built-in version instead of the latest.

        # Verify the placed instance reports the requested version.
        project = Project.create(self.root, "example")
        model = project.open_model("m.hxm")
        instance = model.add_builtin_component(
            "mass", "mechanical", "mass", (0, 0), version=1
        )
        self.assertEqual(instance.version, 1)
