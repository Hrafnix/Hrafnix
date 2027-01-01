import asyncio
import copy
import shutil
import tempfile
import unittest
from collections.abc import Coroutine
from pathlib import Path
from typing import Any, TypeVar

from hrafnix import (
    MetricThresholds,
    Project,
    SignalMetrics,
    SignalTestResult,
    SimulatedModelRun,
    SimulateReport,
    TestCaseRunResult,
    TestReport,
    open_result,
)

REPO_ROOT = Path(__file__).resolve().parents[3]
SPRING_MASS_EXAMPLE = REPO_ROOT / "examples" / "spring_mass"
_T = TypeVar("_T")


async def _run_while_ticking(coro: Coroutine[Any, Any, _T]) -> tuple[_T, int]:
    """Run coro and count event-loop ticks observed while it is still in flight."""
    task = asyncio.create_task(coro)
    # Yield once so `task` starts and hits its first suspension point. If `coro`
    # blocked the event loop synchronously, `task.done()` would already be True.
    await asyncio.sleep(0)
    ticks = 0
    while not task.done():
        ticks += 1
        await asyncio.sleep(0)
    return await task, ticks


def _copy_spring_mass_project(target_dir: Path) -> Project:
    """Copy the spring_mass example project into target_dir with a short stop time."""
    project_root = target_dir / "spring_mass"
    shutil.copytree(SPRING_MASS_EXAMPLE, project_root)
    # Remove any copied baselines so update/compare tests start from a clean slate.
    baselines_dir = project_root / "tests" / "baselines"
    if baselines_dir.exists():
        shutil.rmtree(baselines_dir)
    model_path = project_root / "models" / "spring_mass.hxm"
    model_text = model_path.read_text(encoding="utf-8")
    # Shorten simulation horizon from 10 s to 0.05 s for fast unit tests.
    model_text = model_text.replace('"value": "10.0"', '"value": "0.05"', 1)
    model_path.write_text(model_text, encoding="utf-8")
    return Project.open(project_root)


class ProjectWorkflowTests(unittest.TestCase):
    def test_simulate_sync_writes_hxr_and_hxrc_and_reports_errors(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project = _copy_spring_mass_project(Path(tmp))

            report = project.simulate("spring_mass.hxm")
            self.assertIsInstance(report, SimulateReport)
            self.assertTrue(report.succeeded)
            self.assertEqual(report.diagnostics, [])
            run = report.run
            self.assertIsNotNone(run)
            assert run is not None
            self.assertIsInstance(run, SimulatedModelRun)
            self.assertEqual(run.model_file, "spring_mass.hxm")
            self.assertTrue(run.output_path.endswith(".hxr"))
            self.assertGreater(run.steps_completed, 0)
            self.assertAlmostEqual(run.final_time, 0.05, places=6)

            result = run.open_result()
            self.assertGreater(result.total_samples, 1)
            self.assertEqual(copy.copy(run), run)
            self.assertEqual(copy.deepcopy(report), report)
            self.assertIn(
                "SimulateReport(succeeded=True, run=SimulatedModelRun(", repr(report)
            )
            self.assertNotIn("Some(", repr(report))
            self.assertNotIn("PySimulatedModelRun", repr(report))
            self.assertIn("SimulatedModelRun", repr(run))

            archive_report = project.simulate(
                "spring_mass.hxm", single_file=True, threads=1
            )
            self.assertTrue(archive_report.succeeded)
            archive_run = archive_report.run
            self.assertIsNotNone(archive_run)
            assert archive_run is not None
            self.assertTrue(archive_run.output_path.endswith(".hxrc"))
            archive_result = archive_run.open_result()
            self.assertEqual(archive_result.total_samples, result.total_samples)

            Path(archive_run.output_path).unlink()
            with self.assertRaises(OSError):
                archive_run.open_result()

            missing_report = project.simulate("does_not_exist.hxm")
            self.assertFalse(missing_report.succeeded)
            self.assertIsNone(missing_report.run)
            self.assertGreater(len(missing_report.diagnostics), 0)

    def test_simulate_async_runs_concurrently_without_blocking_loop(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project = _copy_spring_mass_project(Path(tmp))

            async def _both() -> list[SimulateReport]:
                r1, r2 = await asyncio.gather(
                    project.simulate_async("spring_mass.hxm", threads=1),
                    project.simulate_async(
                        "spring_mass.hxm", threads=1, single_file=True
                    ),
                )
                return [r1, r2]

            reports, ticks = asyncio.run(_run_while_ticking(_both()))
            self.assertGreater(ticks, 0)
            for report in reports:
                self.assertTrue(report.succeeded, msg=repr(report.diagnostics))
                self.assertIsNotNone(report.run)
                assert report.run is not None
                self.assertGreater(report.run.steps_completed, 0)

    def test_test_sync_update_pass_filter_and_regression_detection(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project = _copy_spring_mass_project(Path(tmp))

            # 0. Comparing before baselines exist fails with diagnostics.
            missing_baselines = project.test(threads=1)
            self.assertFalse(missing_baselines.passed)
            self.assertGreater(len(missing_baselines.diagnostics), 0)

            # 1. Generate baselines with update=True.
            updated = project.test(update=True, threads=1)
            self.assertIsInstance(updated, TestReport)
            self.assertTrue(updated.passed)
            self.assertEqual(updated.diagnostics, [])
            self.assertEqual(len(updated.results), 2)
            for case in updated.results:
                self.assertIsInstance(case, TestCaseRunResult)
                self.assertTrue(case.updated)
                self.assertTrue(case.passed)
                self.assertTrue(Path(case.baseline_path).is_file())
                self.assertEqual(case.signal_results, [])

            # 2. Compare against generated baselines with keep_results=True and case filter.
            compared = project.test(
                test="spring_mass.toml",
                case="nominal",
                threads=1,
                keep_results=True,
            )
            self.assertTrue(compared.passed)
            self.assertEqual(compared.diagnostics, [])
            self.assertEqual(len(compared.results), 1)
            case_res = compared.results[0]
            self.assertEqual(case_res.test_file, "spring_mass.toml")
            self.assertEqual(case_res.case_name, "nominal")
            self.assertFalse(case_res.updated)
            self.assertTrue(case_res.passed)
            self.assertIsNotNone(case_res.result_path)
            assert case_res.result_path is not None
            kept_result = open_result(case_res.result_path)
            self.assertGreater(kept_result.total_samples, 1)
            self.assertGreater(len(case_res.signal_results), 0)

            # Default keep_results=False cleans up passing results.
            cleaned = project.test(
                test="spring_mass.toml",
                case="nominal",
                threads=1,
            )
            self.assertTrue(cleaned.passed)
            self.assertEqual(len(cleaned.results), 1)
            self.assertIsNone(cleaned.results[0].result_path)

            # Unknown test file and unknown case report errors.
            unknown_test = project.test(test="missing.toml", threads=1)
            self.assertFalse(unknown_test.passed)
            self.assertGreater(len(unknown_test.diagnostics), 0)

            unknown_case = project.test(
                test="spring_mass.toml", case="does_not_exist", threads=1
            )
            self.assertFalse(unknown_case.passed)
            self.assertGreater(len(unknown_case.diagnostics), 0)

            sig = case_res.signal_results[0]
            self.assertIsInstance(sig, SignalTestResult)
            self.assertIsInstance(sig.metrics, SignalMetrics)
            self.assertIsInstance(sig.thresholds, MetricThresholds)
            self.assertTrue(sig.passed)
            self.assertAlmostEqual(sig.metrics.r2, 1.0, places=9)
            self.assertAlmostEqual(sig.metrics.evs, 1.0, places=9)
            self.assertAlmostEqual(sig.metrics.smape, 0.0, places=9)
            self.assertEqual(copy.copy(sig), sig)
            self.assertEqual(copy.copy(sig.metrics), sig.metrics)
            self.assertEqual(copy.copy(sig.thresholds), sig.thresholds)
            self.assertEqual(copy.deepcopy(compared), compared)
            self.assertIn("TestReport(passed=True,", repr(compared))
            self.assertIn(
                'TestCaseRunResult(test_file="spring_mass.toml", case_name="nominal", passed=True, updated=False)',
                repr(case_res),
            )
            self.assertIn("SignalTestResult(", repr(sig))
            self.assertIn("metrics=SignalMetrics(", repr(sig))
            self.assertNotIn("PySignalMetrics", repr(sig))
            self.assertIn("SignalMetrics", repr(sig.metrics))
            self.assertIn("MetricThresholds", repr(sig.thresholds))
            self.assertNotIn("Some(", repr(sig.thresholds))

            # 3. Perturb stiffness in the stiff_spring test case to trigger a regression failure.
            test_path = Path(project.working_directory) / "tests" / "spring_mass.toml"
            text = test_path.read_text(encoding="utf-8")
            test_path.write_text(
                text.replace("value = 400.0", "value = 900.0", 1),
                encoding="utf-8",
            )
            regressed = project.test(
                test="spring_mass.toml", case="stiff_spring", threads=1
            )
            self.assertFalse(regressed.passed)
            self.assertEqual(len(regressed.results), 1)
            self.assertFalse(regressed.results[0].passed)
            self.assertIsNotNone(regressed.results[0].result_path)
            assert regressed.results[0].result_path is not None
            self.assertGreater(
                open_result(regressed.results[0].result_path).total_samples, 1
            )
            self.assertGreater(len(regressed.diagnostics), 0)

    def test_test_sync_empty_project_without_tests_dir(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project = Project.create(Path(tmp) / "empty_proj", "empty_proj")
            project.save()
            report = project.test(threads=1)
            self.assertTrue(report.passed)
            self.assertEqual(report.results, [])
            self.assertEqual(report.diagnostics, [])

    def test_test_async_update_and_compare(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            project = _copy_spring_mass_project(Path(tmp))

            async def _run() -> tuple[TestReport, int, TestReport, int]:
                updated, update_ticks = await _run_while_ticking(
                    project.test_async(update=True, threads=1)
                )
                compared, compare_ticks = await _run_while_ticking(
                    project.test_async(test="spring_mass.toml", threads=1)
                )
                return updated, update_ticks, compared, compare_ticks

            updated, update_ticks, compared, compare_ticks = asyncio.run(_run())
            self.assertGreater(update_ticks, 0)
            self.assertGreater(compare_ticks, 0)
            self.assertTrue(updated.passed)
            self.assertEqual(len(updated.results), 2)
            self.assertTrue(compared.passed)
            self.assertEqual(len(compared.results), 2)
            self.assertTrue(all(r.passed for r in compared.results))

    def test_workflow_types_reject_direct_construction(self) -> None:
        for cls in (
            MetricThresholds,
            SignalMetrics,
            SignalTestResult,
            SimulateReport,
            SimulatedModelRun,
            TestCaseRunResult,
            TestReport,
        ):
            with self.subTest(cls=cls.__name__):
                constructor: Any = cls
                with self.assertRaises(TypeError):
                    constructor()
