"""End-to-end spring-mass TLM simulation and matplotlib plotting example.

Usage:
    uv run --with matplotlib python examples/spring_mass/run_and_plot.py
    uv run --with matplotlib python examples/spring_mass/run_and_plot.py --show
"""

from __future__ import annotations

import argparse
import importlib
import math
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

from hrafnix import Project, SimulationResult

EXAMPLE_DIR = Path(__file__).resolve().parent
REPO_ROOT = EXAMPLE_DIR.parents[1]
MODEL_NAME = "spring_mass"
RESULT_NAME = re.compile(
    rf"{MODEL_NAME}_[0-9]{{8}}T[0-9]{{6}}Z(?:_[0-9]+)?\.hxrc?",
    re.IGNORECASE,
)
PlotData = tuple[list[float], list[float], list[float], list[float]]


def run_simulation(project_dir: Path) -> str:
    """Simulate the example model and return the exact result filename."""
    proc = subprocess.run(
        [
            "cargo",
            "run",
            "--quiet",
            "-p",
            "hrafnix",
            "--",
            "simulate",
            str(project_dir),
            "--model",
            f"{MODEL_NAME}.hxm",
            "--print-result-path",
        ],
        cwd=REPO_ROOT,
        stdout=subprocess.PIPE,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(proc.returncode)
    result_path = Path(proc.stdout.decode("utf-8").removesuffix("\n"))
    if not result_path.is_absolute() or RESULT_NAME.fullmatch(result_path.name) is None:
        raise SystemExit("Simulation did not report a spring-mass result path.")
    return result_path.name


def read_plot_data(result: SimulationResult) -> PlotData:
    """Read the plotted series, rejecting unfinished runs and missing samples."""
    count = result.total_samples
    if count < 2 or result.time_step <= 0:
        raise ValueError("result has no completed timesteps")
    times = result.time()
    # Match the fixed-step engine's tolerance for reaching the stop time.
    tolerance = min(
        abs(result.stop_time) * (100 * sys.float_info.epsilon), result.time_step / 2
    )
    if len(times) != count or result.stop_time - times[-1] > tolerance:
        raise ValueError("time series does not reach the simulation stop time")

    positions = result.read_variable("mass", "b", "position")
    velocities = result.read_variable("mass", "b", "velocity")
    spring_force = result.read_variable("spring", "b", "force")
    data = (times, positions, velocities, spring_force)
    # Missing chunks in a partially written store read back as NaN.
    if any(
        len(series) != count or not all(map(math.isfinite, series)) for series in data
    ):
        raise ValueError(
            "one or more plotted series contain missing or non-finite samples"
        )
    return data


def load_pyplot() -> Any:
    """Import matplotlib.pyplot dynamically so type checks pass without matplotlib."""
    try:
        return importlib.import_module("matplotlib.pyplot")
    except ModuleNotFoundError as exc:
        msg = (
            "matplotlib is required for this example. "
            "Run with: uv run --with matplotlib python examples/spring_mass/run_and_plot.py"
        )
        raise SystemExit(msg) from exc


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Simulate the spring-mass example and plot Zarr results."
    )
    parser.add_argument(
        "--save",
        type=Path,
        default=EXAMPLE_DIR / "spring_mass.png",
        help="Path to save the rendered PNG plot (default: examples/spring_mass/spring_mass.png).",
    )
    parser.add_argument(
        "--show",
        action="store_true",
        help="Display the interactive matplotlib window.",
    )
    args = parser.parse_args()

    project = Project.open(EXAMPLE_DIR)
    result_name = run_simulation(EXAMPLE_DIR)
    try:
        result = project.open_result(result_name)
        data = read_plot_data(result)
    except (OSError, ValueError) as exc:
        raise SystemExit(f"Cannot plot result {result_name}: {exc}") from exc
    times, positions, velocities, spring_force = data

    # Analytical reference: k = 100 N/m, m = 1 kg -> omega = 10 rad/s, x0 = 0.1 m
    omega = 10.0
    x0 = 0.1
    analytical_x = [x0 * math.cos(omega * t) for t in times]

    plt = load_pyplot()
    fig, (ax_pos, ax_vel) = plt.subplots(2, 1, sharex=True, figsize=(10, 6))

    ax_pos.plot(times, positions, label="Hrafnix TLM (mass.b.position)", linewidth=1.5)
    ax_pos.plot(
        times,
        analytical_x,
        "--",
        label="Analytical: 0.1 * cos(10t)",
        linewidth=1.2,
    )
    ax_pos.set_ylabel("Position (m)")
    ax_pos.set_title(f"{result.display_name} ({result_name})")
    ax_pos.legend(loc="upper right")
    ax_pos.grid(True, alpha=0.3)

    ax_vel.plot(times, velocities, label="Velocity (m/s)", linewidth=1.4)
    ax_vel.set_ylabel("Velocity (m/s)")
    ax_vel.set_xlabel("Time (s)")
    ax_vel.grid(True, alpha=0.3)

    ax_force = ax_vel.twinx()
    ax_force.plot(
        times,
        spring_force,
        color="tab:orange",
        alpha=0.65,
        label="Spring force (N)",
        linewidth=1.1,
    )
    ax_force.set_ylabel("Force (N)")

    lines_1, labels_1 = ax_vel.get_legend_handles_labels()
    lines_2, labels_2 = ax_force.get_legend_handles_labels()
    ax_vel.legend(lines_1 + lines_2, labels_1 + labels_2, loc="upper right")

    fig.tight_layout()
    fig.savefig(args.save, dpi=150)
    sys.stdout.write(f"Saved plot to {args.save}\n")

    if args.show:
        plt.show()


if __name__ == "__main__":
    main()
