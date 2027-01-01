"""Typed project simulation and baseline test workflow results."""

from __future__ import annotations

from typing import NoReturn, final

from . import _internal, _results
from ._copying import ImmutableCopy
from ._diagnostics import Diagnostic

__all__ = [
    "MetricThresholds",
    "SignalMetrics",
    "SignalTestResult",
    "SimulateReport",
    "SimulatedModelRun",
    "TestCaseRunResult",
    "TestReport",
]


@final
class SimulatedModelRun(ImmutableCopy):
    """Result of a single simulated model file."""

    __slots__ = ("_inner",)
    _inner: _internal.SimulatedModelRun

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError(
            "SimulatedModelRun instances are returned by Project.simulate()"
        )

    @staticmethod
    def _from_native(inner: _internal.SimulatedModelRun) -> SimulatedModelRun:
        run = object.__new__(SimulatedModelRun)
        run._inner = inner
        return run

    @property
    def model_file(self) -> str:
        """Return the simulated model filename under models/."""
        return self._inner.model_file

    @property
    def output_path(self) -> str:
        """Return the filesystem path where the .hxr or .hxrc result was written."""
        return self._inner.output_path

    @property
    def steps_completed(self) -> int:
        """Return the total number of time steps executed."""
        return self._inner.steps_completed

    @property
    def final_time(self) -> float:
        """Return the final simulation time reached in seconds."""
        return self._inner.final_time

    def open_result(self, /) -> _results.SimulationResult:
        """Open the written .hxr folder or .hxrc archive for reading."""
        return _results.open_result(self._inner.output_path)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, SimulatedModelRun):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class SimulateReport(ImmutableCopy):
    """Summary report returned by Project.simulate() and Project.simulate_async()."""

    __slots__ = ("_inner",)
    _inner: _internal.SimulateReport

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("SimulateReport instances are returned by Project.simulate()")

    @staticmethod
    def _from_native(inner: _internal.SimulateReport) -> SimulateReport:
        report = object.__new__(SimulateReport)
        report._inner = inner
        return report

    @property
    def run(self) -> SimulatedModelRun | None:
        """Return the completed model simulation run, or None on failure."""
        inner = self._inner.run
        return SimulatedModelRun._from_native(inner) if inner is not None else None

    @property
    def diagnostics(self) -> list[Diagnostic]:
        """Return diagnostics collected during loading and simulation."""
        return [Diagnostic._from_native(item) for item in self._inner.diagnostics]

    @property
    def succeeded(self) -> bool:
        """Return True when simulation completed with no error diagnostics."""
        return self._inner.succeeded

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, SimulateReport):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class SignalMetrics(ImmutableCopy):
    """Waveform similarity metrics comparing an actual signal against its baseline."""

    __slots__ = ("_inner",)
    _inner: _internal.SignalMetrics

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("SignalMetrics instances are returned by Project.test()")

    @staticmethod
    def _from_native(inner: _internal.SignalMetrics) -> SignalMetrics:
        metrics = object.__new__(SignalMetrics)
        metrics._inner = inner
        return metrics

    @property
    def evs(self) -> float:
        """Return the Explained Variance Score (<= 1.0, 1.0 is ideal)."""
        return self._inner.evs

    @property
    def r2(self) -> float:
        """Return the Coefficient of Determination R^2 (<= 1.0, 1.0 is ideal)."""
        return self._inner.r2

    @property
    def smape(self) -> float:
        """Return the Symmetric Mean Absolute Percentage Error on [0.0, 100.0] (%)."""
        return self._inner.smape

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, SignalMetrics):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class MetricThresholds(ImmutableCopy):
    """Resolved metric thresholds enforced for one signal during baseline testing."""

    __slots__ = ("_inner",)
    _inner: _internal.MetricThresholds

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("MetricThresholds instances are returned by Project.test()")

    @staticmethod
    def _from_native(inner: _internal.MetricThresholds) -> MetricThresholds:
        thresholds = object.__new__(MetricThresholds)
        thresholds._inner = inner
        return thresholds

    @property
    def min_evs(self) -> float | None:
        """Return the minimum allowed Explained Variance Score, if configured."""
        return self._inner.min_evs

    @property
    def min_r2(self) -> float | None:
        """Return the minimum allowed R^2 score, if configured."""
        return self._inner.min_r2

    @property
    def max_smape(self) -> float | None:
        """Return the maximum allowed sMAPE (in percent), if configured."""
        return self._inner.max_smape

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, MetricThresholds):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class SignalTestResult(ImmutableCopy):
    """Baseline comparison result for one recorded signal."""

    __slots__ = ("_inner",)
    _inner: _internal.SignalTestResult

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("SignalTestResult instances are returned by Project.test()")

    @staticmethod
    def _from_native(inner: _internal.SignalTestResult) -> SignalTestResult:
        result = object.__new__(SignalTestResult)
        result._inner = inner
        return result

    @property
    def signal(self) -> str:
        """Return the signal path relative to /components/."""
        return self._inner.signal

    @property
    def metrics(self) -> SignalMetrics:
        """Return the computed waveform similarity metrics."""
        return SignalMetrics._from_native(self._inner.metrics)

    @property
    def thresholds(self) -> MetricThresholds:
        """Return the resolved thresholds enforced for this signal."""
        return MetricThresholds._from_native(self._inner.thresholds)

    @property
    def passed(self) -> bool:
        """Return True when all configured thresholds passed."""
        return self._inner.passed

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, SignalTestResult):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class TestCaseRunResult(ImmutableCopy):
    """Result of running one project test case (or implicit default case)."""

    __test__ = False
    __slots__ = ("_inner",)
    _inner: _internal.TestCaseRunResult

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("TestCaseRunResult instances are returned by Project.test()")

    @staticmethod
    def _from_native(inner: _internal.TestCaseRunResult) -> TestCaseRunResult:
        result = object.__new__(TestCaseRunResult)
        result._inner = inner
        return result

    @property
    def test_file(self) -> str:
        """Return the test filename under tests/."""
        return self._inner.test_file

    @property
    def case_name(self) -> str | None:
        """Return the case name, or None for an implicit single-case test file."""
        return self._inner.case_name

    @property
    def baseline_path(self) -> str:
        """Return the filesystem path to the baseline .hxrc archive."""
        return self._inner.baseline_path

    @property
    def result_path(self) -> str | None:
        """Return the kept simulated result path under results/test/, if retained."""
        return self._inner.result_path

    @property
    def updated(self) -> bool:
        """Return True when update=True wrote or refreshed the baseline archive."""
        return self._inner.updated

    @property
    def passed(self) -> bool:
        """Return True when the test case passed (or baseline update succeeded)."""
        return self._inner.passed

    @property
    def signal_results(self) -> list[SignalTestResult]:
        """Return per-signal comparison results (empty when update=True)."""
        return [
            SignalTestResult._from_native(item) for item in self._inner.signal_results
        ]

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, TestCaseRunResult):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)


@final
class TestReport(ImmutableCopy):
    """Summary report returned by Project.test() and Project.test_async()."""

    __test__ = False
    __slots__ = ("_inner",)
    _inner: _internal.TestReport

    def __init__(self, _private: NoReturn, /) -> None:
        raise TypeError("TestReport instances are returned by Project.test()")

    @staticmethod
    def _from_native(inner: _internal.TestReport) -> TestReport:
        report = object.__new__(TestReport)
        report._inner = inner
        return report

    @property
    def results(self) -> list[TestCaseRunResult]:
        """Return the completed test case results."""
        return [TestCaseRunResult._from_native(item) for item in self._inner.results]

    @property
    def diagnostics(self) -> list[Diagnostic]:
        """Return diagnostics collected during test validation and execution."""
        return [Diagnostic._from_native(item) for item in self._inner.diagnostics]

    @property
    def passed(self) -> bool:
        """Return True when all test cases passed with no error diagnostics."""
        return self._inner.passed

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, TestReport):
            return NotImplemented
        return self._inner == other._inner

    def __repr__(self) -> str:
        return repr(self._inner)
