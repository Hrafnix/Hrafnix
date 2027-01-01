#!/usr/bin/env python3
"""Simulate any Hrafnix model and plot its recorded Zarr signals with matplotlib.

Usage:
    uv run plot-model examples/spring_mass
    uv run plot-model examples/spring_mass/models/spring_mass.hxm --show
    uv run plot-model examples/spring_mass --signals "mass/b/*" --overlay
    uv run plot-model examples/spring_mass --list-signals
"""

from __future__ import annotations

import argparse
import fnmatch
import importlib
import math
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from hrafnix import Project, ResultPortInfo, SimulationResult, open_result

MANIFEST_NAME = "hrafnix.toml"


@dataclass(frozen=True)
class SignalSeries:
    """One recorded time-series variable extracted from a simulation result."""

    label: str
    values: list[float]


def find_project_root(path: Path) -> Path:
    """Locate the enclosing directory containing hrafnix.toml."""
    resolved = path.resolve()
    search_start = resolved if resolved.is_dir() else resolved.parent
    for candidate in (search_start, *search_start.parents):
        if (candidate / MANIFEST_NAME).is_file():
            return candidate
    msg = f"Could not find {MANIFEST_NAME} in or above {resolved}"
    raise SystemExit(msg)


def resolve_target(target: Path, model_arg: str | None) -> tuple[Path, str]:
    """Resolve a project directory or .hxm path into (project_dir, model_filename)."""
    resolved = target.resolve()
    if resolved.is_file():
        if resolved.suffix != ".hxm":
            msg = f"Expected a .hxm model file or project directory, got {resolved}"
            raise SystemExit(msg)
        project_dir = find_project_root(resolved)
        return project_dir, resolved.name

    if not resolved.is_dir():
        msg = f"Target path does not exist: {resolved}"
        raise SystemExit(msg)

    project_dir = find_project_root(resolved)
    project = Project.open(project_dir)
    models = sorted(project.list_model_files())
    if not models:
        msg = f"No .hxm models found in {project_dir}"
        raise SystemExit(msg)

    if model_arg is not None:
        candidate = model_arg if model_arg.endswith(".hxm") else f"{model_arg}.hxm"
        if candidate not in models:
            available = ", ".join(models)
            msg = f"Model '{candidate}' not found in {project_dir}. Available: {available}"
            raise SystemExit(msg)
        return project_dir, candidate

    if len(models) == 1:
        return project_dir, models[0]

    available = ", ".join(models)
    msg = (
        f"Project {project_dir} contains multiple models ({available}). "
        "Pass --model <name> or pass the .hxm file path directly."
    )
    raise SystemExit(msg)


def format_signal_label(port: ResultPortInfo, variable: str) -> str:
    """Format a canonical signal path matching hrafnix test specifications."""
    if port.subport is None:
        return f"{port.component}/{port.port}/{variable}"
    return f"{port.component}/{port.port}[{port.subport}]/{variable}"


def is_default_plotted_port(port: ResultPortInfo) -> bool:
    """Return whether a port should be included by default when --signals is omitted."""
    return port.port_type not in {"input", "input-multi"}


def collect_series(
    result: SimulationResult,
    patterns: list[str] | None,
    *,
    include_constant: bool,
) -> tuple[list[float], list[SignalSeries]]:
    """Extract time grid and matching finite signal series from a SimulationResult."""
    times = result.time()
    if len(times) < 2:
        raise SystemExit("Simulation result has fewer than 2 time samples.")

    ports = result.list_ports()
    all_entries: list[tuple[ResultPortInfo, str, str]] = [
        (port, variable, format_signal_label(port, variable))
        for port in ports
        for variable in port.variables
    ]

    if patterns:
        selected = [
            entry
            for entry in all_entries
            if any(fnmatch.fnmatchcase(entry[2], pat) for pat in patterns)
        ]
        if not selected:
            available = "\n  ".join(label for _, _, label in all_entries)
            msg = f"No signals matched {patterns!r}.\nAvailable signals:\n  {available}"
            raise SystemExit(msg)
    else:
        selected = [entry for entry in all_entries if is_default_plotted_port(entry[0])]
        if not selected:
            selected = all_entries

    series: list[SignalSeries] = []
    for port, variable, label in selected:
        values = result.read_variable(port.component, port.port, variable, port.subport)
        if len(values) != len(times) or not all(map(math.isfinite, values)):
            msg = f"Signal '{label}' contains missing or non-finite samples."
            raise SystemExit(msg)
        series.append(SignalSeries(label=label, values=values))

    if not patterns and not include_constant:
        varying = [item for item in series if min(item.values) != max(item.values)]
        if varying:
            series = varying

    return times, series


def load_pyplot() -> Any:
    """Import matplotlib.pyplot dynamically so type checks pass without matplotlib."""
    try:
        return importlib.import_module("matplotlib.pyplot")
    except ModuleNotFoundError as exc:
        msg = "matplotlib is required for plotting. Run `uv sync` and invoke `uv run plot-model ...`"
        raise SystemExit(msg) from exc


def render_plot(
    times: list[float],
    series: list[SignalSeries],
    *,
    title: str,
    overlay: bool,
    save_path: Path | None,
    show: bool,
) -> None:
    """Render selected signals to a PNG file and/or an interactive matplotlib window."""
    plt = load_pyplot()

    if overlay or len(series) == 1:
        fig, ax = plt.subplots(figsize=(10, 5))
        for item in series:
            ax.plot(times, item.values, label=item.label, linewidth=1.5)
        ax.set_title(title)
        ax.set_xlabel("Time (s)")
        ax.grid(True, alpha=0.3)
        ax.legend(loc="best", fontsize="small")
    else:
        count = len(series)
        cols = 1 if count <= 4 else (2 if count <= 10 else 3)
        rows = math.ceil(count / cols)
        fig, axes_grid = plt.subplots(
            rows,
            cols,
            sharex=True,
            figsize=(6.0 * cols, 2.4 * rows + 0.8),
            squeeze=False,
        )
        flat_axes = [ax for row in axes_grid for ax in row]
        for ax, item in zip(flat_axes, series, strict=False):
            ax.plot(times, item.values, linewidth=1.4)
            ax.set_title(item.label, fontsize=9)
            ax.grid(True, alpha=0.3)
        for ax in flat_axes[count:]:
            ax.set_visible(False)
        for ax in axes_grid[-1]:
            if ax.get_visible():
                ax.set_xlabel("Time (s)")
        fig.suptitle(title, fontsize=11)

    fig.tight_layout()

    if save_path is not None:
        save_path.parent.mkdir(parents=True, exist_ok=True)
        fig.savefig(save_path, dpi=150)
        sys.stdout.write(f"Saved plot to {save_path}\n")

    if show:
        plt.show()


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Simulate a Hrafnix model and plot its recorded Zarr signals."
    )
    parser.add_argument(
        "target",
        type=Path,
        nargs="?",
        help="Path to a .hxm model file or a Hrafnix project directory.",
    )
    parser.add_argument(
        "--model",
        help="Model filename inside the project (required when target is a project with multiple models).",
    )
    parser.add_argument(
        "--result",
        type=Path,
        help="Open an existing .hxr or .hxrc result directly instead of running a new simulation.",
    )
    parser.add_argument(
        "--signals",
        nargs="+",
        help="Signal path(s) or glob patterns to plot (e.g. 'mass/b/*' '*/output/value').",
    )
    parser.add_argument(
        "--include-constant",
        action="store_true",
        help="Include constant signals when --signals is not specified.",
    )
    parser.add_argument(
        "--list-signals",
        action="store_true",
        help="Print all recorded signal paths and their [min, max] ranges, then exit.",
    )
    parser.add_argument(
        "--overlay",
        action="store_true",
        help="Plot all selected signals on a single shared axes.",
    )
    parser.add_argument(
        "--threads",
        type=int,
        default=0,
        help="Worker threads for simulation (0 = automatic).",
    )
    parser.add_argument(
        "--single-file",
        action="store_true",
        help="Write a single-file .hxrc result archive instead of a .hxr directory.",
    )
    parser.add_argument(
        "--save",
        type=Path,
        help="Output PNG path (default: <model>.png unless --show is passed without --save).",
    )
    parser.add_argument(
        "--show",
        action="store_true",
        help="Display an interactive matplotlib window.",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()

    if args.result is not None:
        result = open_result(args.result)
        model_stem = args.result.stem
        result_label = args.result.name
    else:
        if args.target is None:
            raise SystemExit("Provide a project/model target or pass --result <path>.")
        project_dir, model_name = resolve_target(args.target, args.model)
        project = Project.open(project_dir)
        report = project.simulate(
            model_name, threads=args.threads, single_file=args.single_file
        )
        if not report.succeeded or report.run is None:
            details = "\n".join(diag.message for diag in report.diagnostics)
            raise SystemExit(f"Simulation failed for {model_name}:\n{details}")
        result = report.run.open_result()
        model_stem = Path(model_name).stem
        result_label = Path(report.run.output_path).name
        sys.stdout.write(f"Simulated {model_name} -> {report.run.output_path}\n")

    if args.list_signals:
        times, all_series = collect_series(
            result, patterns=["*"], include_constant=True
        )
        sys.stdout.write(
            f"{result.display_name} ({result_label}): "
            f"{len(times)} samples, {len(all_series)} signals\n"
        )
        for item in all_series:
            lo, hi = min(item.values), max(item.values)
            sys.stdout.write(f"  {item.label}  [{lo:.6g}, {hi:.6g}]\n")
        return

    times, series = collect_series(
        result,
        patterns=args.signals,
        include_constant=args.include_constant,
    )
    save_path = args.save
    if save_path is None and not args.show:
        save_path = Path(f"{model_stem}.png")

    render_plot(
        times,
        series,
        title=f"{result.display_name} ({result_label})",
        overlay=args.overlay,
        save_path=save_path,
        show=args.show,
    )


if __name__ == "__main__":
    main()
