import shutil
import tempfile
from pathlib import Path

import pytest
from hrafnix import Project

EXAMPLES_ROOT = Path(__file__).resolve().parents[3] / "examples"


def _discover_example_projects() -> list[Path]:
    if not EXAMPLES_ROOT.is_dir():
        return []
    return sorted(
        path
        for path in EXAMPLES_ROOT.iterdir()
        if path.is_dir() and (path / "hrafnix.toml").is_file()
    )


def test_example_projects_are_discovered() -> None:
    assert len(_discover_example_projects()) > 0


@pytest.mark.parametrize(
    "project_dir",
    _discover_example_projects(),
    ids=lambda path: path.name,
)
def test_example_project_baselines(project_dir: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        copy_dir = Path(tmp) / project_dir.name
        shutil.copytree(
            project_dir,
            copy_dir,
            ignore=shutil.ignore_patterns("results"),
        )
        project = Project.open(copy_dir)
        report = project.test()
        assert report.passed, "\n".join(d.message for d in report.diagnostics)
        assert len(report.results) > 0
