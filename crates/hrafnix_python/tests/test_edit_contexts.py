import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    BackgroundDecoration,
    Constraint,
    ForegroundDecoration,
    HrafnixError,
    InterfaceComponent,
    Port,
    Project,
    Translations,
)


class EditContextTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_edit_context_managers_submit_on_clean_exit(self):
        # Why: Edit context managers should commit changes on normal exit and discard them when an exception is raised.

        # Set up a connected model with two builtin components.
        project = Project.create(self.root, "example")
        model = project.open_model("ctx.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 4))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))

        # Verify component parameter edits commit on clean exit and roll back on error.
        with model.edit_component("mass") as mass:
            mass.parameters["p_mass"] = 2.5
        self.assertEqual(model.component("mass").parameters["p_mass"], "2.5")

        with self.assertRaises(RuntimeError):
            with model.edit_component("mass") as mass:
                mass.parameters["p_mass"] = 9.0
                raise RuntimeError("abort")
        self.assertEqual(model.component("mass").parameters["p_mass"], "2.5")

        # Update a global setting and confirm the edit committed.
        with model.edit_global_settings() as settings:
            settings["g_stop_time"] = 3.0
        self.assertEqual(model.global_settings()["g_stop_time"], "3.0")

        # Confirm midpoint reads are immutable, explicit appends commit, and endpoint order matters.
        with model.edit_connection(("support", "mechanical"), ("mass", "a")) as wire:
            self.assertIsInstance(wire.midpoints, tuple)
            wire.append_midpoint((40, 4))
        self.assertEqual(model.connections()[0].midpoints, ((40, 4),))
        self.assertEqual(
            model.connection(("support", "mechanical"), ("mass", "a")).midpoints,
            ((40, 4),),
        )
        with self.assertRaises(HrafnixError):
            with model.edit_connection(("mass", "a"), ("support", "mechanical")):
                pass

        # Append a constraint through the editable list.
        with model.edit_constraints() as constraints:
            constraints.append(Constraint("true", "Always"))
        self.assertEqual(len(model.constraints()), 1)

        # Verify component port and GUI metadata edit contexts commit cleanly.
        block = project.open_component("block.hxc")
        block.add_port(
            Port("anchor", "Anchor", "power-q", domain="translational_mechanical")
        )
        with block.edit_port("anchor") as port:
            port.display_name = "Mount"
        self.assertEqual(block.port("anchor").display_name, "Mount")
        with block.edit_gui_metadata() as gui:
            gui.width = 64
        self.assertEqual(block.gui_metadata().width, 64)

    def test_component_instance_edits_merge_placement_and_parameter_changes(self):
        # Why: Overlapping component edits should merge disjoint field/parameter changes and reject conflicting edits atomically.
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                # Merge disjoint position and parameter edits across nested contexts.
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

                # Reject conflicting edits to the same parameter without applying outer position changes.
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
        # Why: Stale connection edits must not overwrite a wire retargeted or removed by an inner edit.
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                # Set up three components and connect support to spring.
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

                # Reject an outer midpoint edit after an inner edit retargets the wire.
                with self.assertRaises(HrafnixError):
                    with doc.edit_connection(source, old) as outer:
                        outer.midpoints = [(40, 4)]
                        with doc.edit_connection(source, old) as inner:
                            inner.destination = new
                            inner.midpoints = [(60, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (new, ((60, 4),)))

                # Allow an unmodified outer edit context to exit cleanly after disconnect.
                with doc.edit_connection(source, new):
                    doc.disconnect(source, new)
                self.assertEqual(doc.connections(), [])

    def test_connection_edits_accept_identical_overlapping_reconnection(self):
        # Why: Overlapping reconnections should succeed only when both edits agree on destination and midpoints.
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                # Set up three components and an initial connection.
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

                # Accept identical destination and midpoint edits from nested contexts.
                with doc.edit_connection(source, old) as outer:
                    outer.destination = new
                    outer.midpoints = [(60, 4)]
                    with doc.edit_connection(source, old) as inner:
                        inner.destination = new
                        inner.midpoints = [(60, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (new, ((60, 4),)))

                # Reject overlapping reconnections with differing midpoints, keeping the inner edit.
                with self.assertRaises(HrafnixError):
                    with doc.edit_connection(source, new) as outer:
                        outer.destination = old
                        outer.midpoints = [(40, 4)]
                        with doc.edit_connection(source, new) as inner:
                            inner.destination = old
                            inner.midpoints = [(20, 4)]
                (wire,) = doc.connections()
                self.assertEqual((wire.destination, wire.midpoints), (old, ((20, 4),)))

    def test_document_collection_edits_use_their_safe_merge_granularity(self):
        # Why: Constraint list edits conflict as a whole list, whereas translation edits merge per entry.
        project = Project.create(self.root, "example")
        for doc in (project.open_model("edit.hxm"), project.open_component("edit.hxc")):
            with self.subTest(document=type(doc).__name__):
                # Verify conflicting nested constraint edits raise and preserve the inner edit.
                doc.update_constraints([Constraint("true", "Baseline")])
                with self.assertRaises(HrafnixError):
                    with doc.edit_constraints() as outer:
                        outer[0].message = "Outer"
                        with doc.edit_constraints() as inner:
                            inner[0].message = "Inner"
                self.assertEqual(doc.constraints()[0].message, "Inner")

                # Verify disjoint nested translation entry edits merge cleanly.
                with doc.edit_translations() as outer:
                    outer.set_entry("Hello", "de", "Hallo")
                    with doc.edit_translations() as inner:
                        inner.set_entry("Bye", "de", "Tschüss")
                self.assertEqual(
                    doc.translations().entries,
                    {"Hello": {"de": "Hallo"}, "Bye": {"de": "Tschüss"}},
                )

                # Reject mutation of a nested snapshot and commit an explicit removal and replacement.
                with doc.edit_translations() as translations:
                    with self.assertRaises(TypeError):
                        translations.entries["Hello"]["de"] = "Ignored"  # type: ignore
                    self.assertEqual(
                        Translations("en", translations.entries).entries,
                        translations.entries,
                    )
                    self.assertTrue(translations.remove_entry("Bye", "de"))
                    empty_source = Translations("en", {"Empty": {}})
                    self.assertFalse(empty_source.remove_entry("Empty", "de"))
                    self.assertEqual(empty_source.entries, {"Empty": {}})
                    translations.entries = {
                        **translations.entries,
                        "New": {"de": "Neu"},
                    }
                self.assertEqual(
                    doc.translations().entries,
                    {"Hello": {"de": "Hallo"}, "New": {"de": "Neu"}},
                )

    def test_component_presentation_edits_preserve_independent_changes(self):
        # Why: Independent field edits on GUI metadata, ports, interface nodes, and decorations should merge without loss.

        # Merge disjoint width and height edits on GUI metadata.
        doc = Project.create(self.root, "example").open_component("edit.hxc")
        with doc.edit_gui_metadata() as outer:
            outer.width = 64
            with doc.edit_gui_metadata() as inner:
                inner.height = 48
        self.assertEqual(
            (doc.gui_metadata().width, doc.gui_metadata().height), (64, 48)
        )

        # Merge disjoint display_name and location edits on a port.
        for id in ("anchor", "other"):
            doc.add_port(Port(id, id, "power-q", domain="translational_mechanical"))
        with doc.edit_port("anchor") as outer:
            outer.display_name = "Anchor"
            with doc.edit_port("anchor") as inner:
                inner.location = (8, 4)
        self.assertEqual(
            (doc.port("anchor").display_name, doc.port("anchor").location),
            ("Anchor", (8, 4)),
        )

        # Merge position and port rebinding edits on an interface component.
        doc.add_interface_component(InterfaceComponent("node", "anchor", (0, 0)))
        doc.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        doc.connect(("node", "anchor"), ("mass", "a"))
        with doc.edit_interface_component("node") as outer:
            outer.position = (0, 8)
            with doc.edit_interface_component("node") as inner:
                inner.port = "other"
        self.assertEqual(doc.interface_component("node").position, (0, 8))
        self.assertEqual(doc.connections()[0].source, ("node", "other"))

        # Merge position and dimensions edits on foreground and background decorations.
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
        # Why: Overlapping global settings edits should merge disjoint keys and identical edits without clobbering inner changes.

        # Verify an unmodified outer context preserves an inner edit.
        model = Project.create(self.root, "example").open_model("settings.hxm")
        with model.edit_global_settings():
            with model.edit_global_settings() as inner:
                inner["g_stop_time"] = 3.0
        self.assertEqual(model.global_settings()["g_stop_time"], "3.0")

        # Verify disjoint key edits and identical overlapping edits merge cleanly.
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
        # Why: A conflicting global settings edit must fail atomically so non-conflicting outer changes are not partially committed.

        # Trigger a conflict on g_stop_time while also modifying g_start_time in the outer edit.
        model = Project.create(self.root, "example").open_model("settings.hxm")
        original_start = model.global_settings()["g_start_time"]
        with self.assertRaises(HrafnixError) as error:
            with model.edit_global_settings() as outer:
                with model.edit_global_settings() as inner:
                    inner["g_stop_time"] = 3.0
                    outer["g_start_time"] = 1.0
                    outer["g_stop_time"] = 4.0

        # Confirm the diagnostic points to g_stop_time and g_start_time remained unchanged.
        (diagnostic,) = error.exception.diagnostics
        self.assertEqual(diagnostic.item_path, "global_settings/g_stop_time")
        self.assertIn("g_stop_time", str(error.exception))
        settings = model.global_settings()
        self.assertEqual(settings["g_stop_time"], "3.0")
        self.assertEqual(settings["g_start_time"], original_start)

    def test_global_settings_unit_change_conflicts_with_value_change(self):
        # Why: Changing a setting's value concurrently with its units must conflict because the value depends on the unit scale.

        # Edit value in outer context and units in inner context for the same key.
        model = Project.create(self.root, "example").open_model("settings.hxm")
        original_step = model.global_settings()["g_time_step"]
        with self.assertRaises(HrafnixError):
            with model.edit_global_settings() as outer:
                outer["g_time_step"] = 0.5
                with model.edit_global_settings() as inner:
                    inner.set_units("g_time_step", "u_time_millisecond")

        # Verify the inner unit change won and the outer value change was rejected.
        settings = model.global_settings()
        self.assertEqual(settings["g_time_step"], original_step)
        self.assertEqual(settings.units("g_time_step"), "u_time_millisecond")
