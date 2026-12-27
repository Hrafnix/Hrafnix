import tempfile
import unittest
from pathlib import Path

from hrafnix import (
    Constraint,
    ForegroundDecoration,
    HrafnixError,
    ParameterDefinition,
    Port,
    Project,
)


class ValidationFailureTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_structure_mode_requires_required_port_connections(self):
        # Why: "structure" mode exists to catch unsatisfied required ports that drafts may save without.

        # Verify save mode passes while structure/full/default report the unconnected required port.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        self.assertEqual(model.validate("save"), [])
        for mode in ("structure", "full"):
            with self.subTest(mode=mode):
                (diagnostic,) = model.validate(mode)
                self.assertEqual(diagnostic.key, "files_required_ports_unconnected")
                self.assertEqual(diagnostic.level, "error")
                self.assertEqual(diagnostic.object_path, "mass")
        (diagnostic,) = model.validate()
        self.assertEqual(diagnostic.key, "files_required_ports_unconnected")

        # Connecting the required port clears the diagnostic.
        model.add_builtin_component("support", "mechanical", "force_source", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))
        self.assertEqual(model.validate("structure"), [])

    def test_component_structure_flags_internal_unconnected_ports(self):
        # Why: Required-port checks also apply to instances nested inside a component definition.

        # Verify the component reports the nested instance while save mode still passes.
        project = Project.create(self.root, "example")
        block = project.open_component("block.hxc")
        block.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        (diagnostic,) = block.validate("structure")
        self.assertEqual(diagnostic.key, "files_required_ports_unconnected")
        self.assertEqual(diagnostic.object_path, "mass")
        self.assertEqual(block.validate("save"), [])

    def test_self_connection_rejected_at_save(self):
        # Why: A wire whose endpoints are the same port is meaningless and save() must refuse it.

        # Verify connect() accepts the wire but save-scope validation and save() reject it.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        model.connect(("mass", "a"), ("mass", "a"))
        (diagnostic,) = model.validate("save")
        self.assertEqual(diagnostic.key, "files_connection_self")
        with self.assertRaises(HrafnixError) as error:
            model.save()
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_connection_self", "error")],
        )

    def test_connection_between_distinct_ports_of_one_component_is_valid(self):
        # Why: Only a wire whose endpoints are the exact same port counts as a self-connection.

        # Verify two distinct ports of one component pass save-scope validation.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("gain", "signal", "gain", (0, 0))
        model.connect(("gain", "output"), ("gain", "input"))
        self.assertEqual(model.validate("save"), [])

    def test_duplicate_connection_rejected_at_connect(self):
        # Why: Reconnecting identical endpoints is rejected eagerly instead of poisoning save().

        # Verify the second connect() raises with the duplicate-connection diagnostic.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("support", "mechanical"), ("mass", "a"))
        with self.assertRaises(HrafnixError) as error:
            model.connect(("support", "mechanical"), ("mass", "a"))
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_connection_duplicate", "error")],
        )

    def test_unknown_port_connection_rejected_at_connect(self):
        # Why: Endpoints must reference ports that exist on the placed instances.

        # Verify connecting to an unknown port raises immediately.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_builtin_component("support", "mechanical", "fixed_support", (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        with self.assertRaises(HrafnixError) as error:
            model.connect(("support", "mechanical"), ("mass", "nope"))
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_connection_unknown_port", "error")],
        )

    def test_incompatible_connection_rejected_at_save(self):
        # Why: Port type compatibility is a save-scope rule; connect() accepts the wire eagerly.

        # Verify save-scope validation reports the incompatible types and save() refuses to write.
        project = Project.create(self.root, "example")
        signal = project.open_component("signal.hxc")
        signal.add_port(Port("in", "In", "input", domain="signal"))
        signal.save()
        model = project.open_model("example.hxm")
        model.add_component("signal", signal, (0, 0))
        model.add_builtin_component("mass", "mechanical", "mass", (80, 0))
        model.connect(("mass", "a"), ("signal", "in"))
        (diagnostic,) = model.validate("save")
        self.assertEqual(diagnostic.key, "files_connection_incompatible_ports")
        self.assertIn("incompatible types", diagnostic.message)
        with self.assertRaises(HrafnixError) as error:
            model.save()
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_connection_incompatible_ports", "error")],
        )

    def test_overlapping_decorations_rejected_at_save(self):
        # Why: Foreground decorations may not overlap on the canvas; save() enforces this.

        # Verify the overlap diagnostic appears in save mode, save() refuses, and removing one clears it.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.add_foreground_decoration(
            ForegroundDecoration.from_text("first", (0, 0), (100, 100), "First", 12)
        )
        model.add_foreground_decoration(
            ForegroundDecoration.from_text("second", (50, 50), (100, 100), "Second", 12)
        )
        (diagnostic,) = model.validate("save")
        self.assertEqual(diagnostic.key, "files_canvas_overlap")
        with self.assertRaises(HrafnixError) as error:
            model.save()
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_canvas_overlap", "error")],
        )
        model.remove_foreground_decoration("second")
        self.assertEqual(model.validate("save"), [])

    def test_undersized_component_rejected_at_save(self):
        # Why: Component canvases below 10x10 cannot host their interface and must not be saved.

        # Verify the dimension diagnostic appears in save mode and save() refuses; 10x10 passes.
        project = Project.create(self.root, "example")
        block = project.open_component("block.hxc")
        gui = block.gui_metadata()
        gui.width = 9
        gui.height = 9
        block.update_gui_metadata(gui)
        (diagnostic,) = block.validate("save")
        self.assertEqual(diagnostic.key, "files_component_dimensions_too_small")
        with self.assertRaises(HrafnixError) as error:
            block.save()
        self.assertEqual(
            [(d.key, d.level) for d in error.exception.diagnostics],
            [("files_component_dimensions_too_small", "error")],
        )
        gui.width = 10
        gui.height = 10
        block.update_gui_metadata(gui)
        self.assertEqual(block.validate("save"), [])

    def test_invalid_choice_reported_in_expression_mode(self):
        # Why: Choice membership is evaluated during expression validation, not by save-scope rules.

        # Verify an out-of-list value is stored verbatim and only expression mode flags it.
        project = Project.create(self.root, "example")
        project.save()
        block = project.open_component("block.hxc")
        block.update_parameter_definitions(
            [
                ParameterDefinition.choice(
                    "p_mode", "Mode", [("fast", "Fast"), ("slow", "Slow")], "fast"
                )
            ]
        )
        block.save()
        model = project.open_model("example.hxm")
        instance = model.add_component("block", block, (0, 0))
        instance.parameters["p_mode"] = "bogus"
        model.update_component(instance)
        self.assertEqual(model.component("block").parameters["p_mode"], "bogus")
        self.assertEqual(
            model.component("block").parameters.choices("p_mode"), ["fast", "slow"]
        )
        (diagnostic,) = model.validate("expression")
        self.assertEqual(diagnostic.key, "expression_engine_evaluation_invalid_choice")
        self.assertEqual(diagnostic.item_path, "p_mode")
        self.assertEqual(model.validate("save"), [])
        self.assertEqual(model.validate("structure"), [])

    def test_invalid_expression_value_reported_in_expression_mode(self):
        # Why: Parameter expressions are stored verbatim and only fail when expression validation evaluates them.

        # Verify the expression diagnostic pinpoints the parameter while structure mode ignores it.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        mass = model.add_builtin_component("mass", "mechanical", "mass", (0, 0))
        mass.parameters["p_mass"] = "abc"
        model.update_component(mass)
        self.assertEqual(model.component("mass").parameters["p_mass"], "abc")
        (diagnostic,) = model.validate("expression")
        self.assertEqual(
            diagnostic.key, "expression_engine_evaluation_variable_not_found"
        )
        self.assertEqual(diagnostic.item_path, "p_mass")
        structure_keys = [d.key for d in model.validate("structure")]
        self.assertNotIn(
            "expression_engine_evaluation_variable_not_found", structure_keys
        )

    def test_constraint_failure_diagnostic_metadata(self):
        # Why: Constraint diagnostics carry the structured fields editors need to highlight the rule.

        # Verify category, item path, extra detail, and occurrence count are populated.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.update_constraints([Constraint("false", "Must hold.")])
        (diagnostic,) = model.validate()
        self.assertEqual(
            diagnostic.key, "expression_engine_evaluation_constraint_failed"
        )
        self.assertEqual(diagnostic.level, "error")
        self.assertEqual(diagnostic.category, "Constraint")
        self.assertEqual(diagnostic.item_path, "constraints/0")
        self.assertEqual(diagnostic.extra_detail, "false")
        self.assertEqual(diagnostic.occurrence_count, 1)
        self.assertIn("Must hold.", diagnostic.message)

    def test_duplicate_constraints_report_per_index(self):
        # Why: Identical failing constraints are distinct document entries with distinct item paths.

        # Verify each constraint yields its own diagnostic instead of one merged occurrence.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.update_constraints(
            [Constraint("false", "Same"), Constraint("false", "Same")]
        )
        diagnostics = model.validate()
        self.assertEqual(
            [(d.key, d.item_path, d.occurrence_count) for d in diagnostics],
            [
                ("expression_engine_evaluation_constraint_failed", "constraints/0", 1),
                ("expression_engine_evaluation_constraint_failed", "constraints/1", 1),
            ],
        )

    def test_malformed_constraint_reported_in_expression_mode(self):
        # Why: A constraint that does not parse is an expression-scope error; structure and save still pass.

        # Verify the parser diagnostic names the constraint index and category.
        project = Project.create(self.root, "example")
        model = project.open_model("example.hxm")
        model.update_constraints([Constraint("false +", "Bad")])
        (diagnostic,) = model.validate("expression")
        self.assertEqual(diagnostic.key, "expression_engine_parser_expected_expression")
        self.assertEqual(diagnostic.item_path, "constraints/0")
        self.assertEqual(diagnostic.category, "Constraint")
        self.assertEqual(model.validate("structure"), [])
        self.assertEqual(model.validate("save"), [])
