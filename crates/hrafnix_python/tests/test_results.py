import gzip
import json
import math
import os
import struct
import tempfile
import unittest
import zipfile
from pathlib import Path

from hrafnix import Project, ResultPortInfo, SimulationResult, open_result


def _write_group(directory: Path, attributes: dict[str, object]) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    metadata = {
        "zarr_format": 3,
        "node_type": "group",
        "attributes": attributes,
    }
    (directory / "zarr.json").write_text(json.dumps(metadata), encoding="utf-8")


def _write_f64_array(
    directory: Path, values: list[float], *, gzip_level: int | None = None
) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    count = len(values)
    codecs: list[dict[str, object]] = [
        {"name": "bytes", "configuration": {"endian": "little"}}
    ]
    payload = struct.pack(f"<{count}d", *values)
    if gzip_level is not None:
        codecs.append({"name": "gzip", "configuration": {"level": gzip_level}})
        payload = gzip.compress(payload, compresslevel=gzip_level)
    metadata = {
        "zarr_format": 3,
        "node_type": "array",
        "shape": [count],
        "data_type": "float64",
        "chunk_grid": {
            "name": "regular",
            "configuration": {"chunk_shape": [max(count, 1)]},
        },
        "chunk_key_encoding": {
            "name": "default",
            "configuration": {"separator": "/"},
        },
        "fill_value": 0.0,
        "codecs": codecs,
    }
    (directory / "zarr.json").write_text(json.dumps(metadata), encoding="utf-8")
    chunk_dir = directory / "c"
    chunk_dir.mkdir(parents=True, exist_ok=True)
    (chunk_dir / "0").write_bytes(payload)


def _write_sample_result_store(store_dir: Path) -> None:
    dt = 0.001
    total_samples = 631
    times = [i * dt for i in range(total_samples)]
    positions = [0.1 * math.cos(10.0 * t) for t in times]
    velocities = [-math.sin(10.0 * t) for t in times]
    forces = [-10.0 * x for x in positions]

    _write_group(
        store_dir,
        {
            "display_name": "Spring-mass oscillator",
            "start_time": 0.0,
            "stop_time": 0.63,
            "time_step": dt,
            "total_samples": total_samples,
        },
    )
    _write_f64_array(store_dir / "time", times)
    _write_group(
        store_dir / "snapshot",
        {
            "model_path": "models/spring_mass.hxm",
            "manifest": 'file-version = "1"\n[package]\nname = "spring_mass_py"\n',
            "files": {
                "models/spring_mass.hxm": '{"display-name":"Spring-mass oscillator"}',
            },
        },
    )
    _write_group(store_dir / "components", {})

    _write_group(store_dir / "components" / "mass", {})
    _write_group(
        store_dir / "components" / "mass" / "b",
        {
            "node_id": 0,
            "node_kind": "translational_mechanical",
            "port_type": "power-q",
            "connected": False,
        },
    )
    _write_f64_array(store_dir / "components" / "mass" / "b" / "position", positions)
    _write_f64_array(store_dir / "components" / "mass" / "b" / "velocity", velocities)

    _write_group(store_dir / "components" / "spring", {})
    _write_group(
        store_dir / "components" / "spring" / "a",
        {
            "node_id": 1,
            "node_kind": "translational_mechanical",
            "port_type": "power-c",
            "connected": True,
        },
    )
    _write_f64_array(store_dir / "components" / "spring" / "a" / "force", forces)


def _pack_hxrc(src_dir: Path, dst_zip: Path) -> None:
    with zipfile.ZipFile(dst_zip, "w", compression=zipfile.ZIP_STORED) as archive:
        for file_path in sorted(src_dir.rglob("*")):
            if file_path.is_file():
                rel = file_path.relative_to(src_dir).as_posix()
                archive.write(file_path, arcname=rel)


class ProjectResultsTests(unittest.TestCase):
    def test_empty_project_lists_no_results_and_rejects_traversal(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            project = Project.create(root, "results_empty")
            project.save()

            self.assertEqual(Path(project.results_dir), root / "results")
            self.assertEqual(project.list_result_files(), [])

            with self.assertRaises(FileNotFoundError):
                project.open_result("missing.hxr")

            for bad_name in ("../escape.hxr", "nested/run.hxr", "..", ".", "run.txt"):
                with self.assertRaises(ValueError):
                    project.open_result(bad_name)

    def test_project_results_ignores_batch_test_and_root_entries(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            project = Project.create(root, "results_layout")
            project.save()

            results_root = Path(project.results_dir)
            sim_path = results_root / "simulation" / "spring_mass_20261230T120000Z.hxr"
            stray_path = results_root / "stray_20261230T120000Z.hxr"
            batch_run = results_root / "batch" / "sweep_20261230T120000Z"
            batch_nominal = batch_run / "nominal.hxr"
            batch_stiff_hxrc = batch_run / "stiff.hxrc"
            test_stiff = results_root / "test" / "suite_20261230T120000Z" / "stiff.hxr"

            _write_sample_result_store(sim_path)
            _write_sample_result_store(stray_path)
            _write_sample_result_store(batch_nominal)
            _pack_hxrc(batch_nominal, batch_stiff_hxrc)
            _write_sample_result_store(test_stiff)

            self.assertEqual(project.list_result_files(), [sim_path.name])
            with self.assertRaises(FileNotFoundError):
                project.open_result(stray_path.name)

            for case_path in (batch_nominal, batch_stiff_hxrc, test_stiff):
                case_result = open_result(case_path)
                self.assertEqual(case_result.display_name, "Spring-mass oscillator")
                self.assertEqual(case_result.total_samples, 631)

    def test_reads_zarr_results_from_project_and_hxrc(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            project = Project.create(root, "spring_mass_py")
            project.save()

            results_dir = Path(project.results_dir) / "simulation"
            results_dir.mkdir(parents=True, exist_ok=True)

            hxr_path = results_dir / "spring_mass_2026-12-29_12-00-00.hxr"
            _write_sample_result_store(hxr_path)

            files = project.list_result_files()
            self.assertEqual(files, [hxr_path.name])

            result = project.open_result(files[0])
            self.assertIsInstance(result, SimulationResult)
            self.assertEqual(result.display_name, "Spring-mass oscillator")
            self.assertAlmostEqual(result.start_time, 0.0)
            self.assertAlmostEqual(result.stop_time, 0.63)
            self.assertAlmostEqual(result.time_step, 0.001)
            self.assertEqual(result.total_samples, 631)

            self.assertEqual(result.snapshot_model_path, "models/spring_mass.hxm")
            self.assertIsNotNone(result.snapshot_manifest)
            assert result.snapshot_manifest is not None
            self.assertIn("spring_mass_py", result.snapshot_manifest)
            snapshot_files = result.snapshot_files()
            self.assertIn("models/spring_mass.hxm", snapshot_files)
            self.assertIn(
                "Spring-mass oscillator", snapshot_files["models/spring_mass.hxm"]
            )

            times_head = result.time(0, 5)
            self.assertEqual(len(times_head), 5)
            self.assertAlmostEqual(times_head[0], 0.0)
            self.assertAlmostEqual(times_head[4], 0.004)

            ports = result.list_ports()
            self.assertTrue(all(isinstance(p, ResultPortInfo) for p in ports))
            port_keys = {(p.component, p.port, p.subport) for p in ports}
            self.assertEqual(port_keys, {("mass", "b", None), ("spring", "a", None)})

            mass_b_info = next(
                p for p in ports if p.component == "mass" and p.port == "b"
            )
            self.assertEqual(mass_b_info.node_kind, "translational_mechanical")
            self.assertEqual(mass_b_info.port_type, "power-q")
            self.assertFalse(mass_b_info.connected)
            self.assertEqual(mass_b_info.variables, ["position", "velocity"])

            positions = result.read_variable("mass", "b", "position", start=0, stop=631)
            self.assertEqual(len(positions), 631)
            self.assertAlmostEqual(positions[0], 0.1, places=6)
            self.assertAlmostEqual(
                positions[314], 0.1 * math.cos(10.0 * 0.314), places=6
            )

            port_data = result.read_port("mass", "b", start=0, stop=10)
            self.assertIn("position", port_data)
            self.assertIn("velocity", port_data)
            self.assertEqual(len(port_data["position"]), 10)

            with self.assertRaises(ValueError):
                result.time(10, 5)

            # Standalone open_result works outside a Project on both .hxr and .hxrc
            standalone_dir = open_result(Path(result.path))
            self.assertEqual(standalone_dir.display_name, "Spring-mass oscillator")
            self.assertEqual(len(standalone_dir.time(0, 3)), 3)

            hxrc_path = results_dir / "spring_mass_2026-12-29_12-00-01.hxrc"
            _pack_hxrc(hxr_path, hxrc_path)

            all_files = project.list_result_files()
            zip_files = [name for name in all_files if name.endswith(".hxrc")]
            self.assertEqual(zip_files, [hxrc_path.name])

            zip_result = open_result(hxrc_path)
            self.assertEqual(zip_result.display_name, "Spring-mass oscillator")
            self.assertEqual(zip_result.total_samples, 631)
            zip_ports = {
                (p.component, p.port, p.subport) for p in zip_result.list_ports()
            }
            self.assertIn(("mass", "b", None), zip_ports)
            zip_positions = zip_result.read_variable(
                "mass", "b", "position", start=0, stop=5
            )
            self.assertEqual(len(zip_positions), 5)
            self.assertAlmostEqual(zip_positions[0], 0.1, places=6)

    def test_reads_gzip_multiport_nested_and_handles_slice_and_path_errors(
        self,
    ) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            store_dir = Path(tmp) / "nested.hxr"
            times = [0.0, 0.1, 0.2, 0.3]
            _write_group(
                store_dir,
                {
                    "display_name": "Nested Multiport",
                    "start_time": 0.0,
                    "stop_time": 0.3,
                    "time_step": 0.1,
                    "total_samples": len(times),
                },
            )
            _write_f64_array(store_dir / "time", times, gzip_level=5)
            _write_group(store_dir / "components", {})
            _write_group(store_dir / "components" / "sub", {})
            _write_group(store_dir / "components" / "sub" / "gain", {})
            _write_group(store_dir / "components" / "sub" / "gain" / "out", {})

            for idx, scale in ((0, 1.0), (1, 2.5)):
                sub_dir = store_dir / "components" / "sub" / "gain" / "out" / str(idx)
                _write_group(
                    sub_dir,
                    {
                        "node_id": idx,
                        "node_kind": "signal",
                        "port_type": "output",
                        "connected": True,
                    },
                )
                _write_f64_array(
                    sub_dir / "value", [t * scale for t in times], gzip_level=5
                )

            result = open_result(store_dir)
            ports = result.list_ports()
            self.assertEqual(
                {(p.component, p.port, p.subport) for p in ports},
                {("sub/gain", "out", 0), ("sub/gain", "out", 1)},
            )

            sub1 = result.read_variable("sub/gain", "out", "value", subport=1)
            self.assertEqual(len(sub1), 4)
            self.assertAlmostEqual(sub1[2], 0.5, places=6)

            port_data = result.read_port("sub/gain", "out", subport=0, start=1, stop=3)
            self.assertEqual(list(port_data.keys()), ["value"])
            self.assertEqual(len(port_data["value"]), 2)
            self.assertAlmostEqual(port_data["value"][1], 0.2, places=6)

            # Empty slice returns empty list
            self.assertEqual(result.time(2, 2), [])
            self.assertEqual(
                result.read_variable(
                    "sub/gain", "out", "value", subport=0, start=2, stop=2
                ),
                [],
            )

            # Out-of-bounds stop raises ValueError
            with self.assertRaises(ValueError):
                result.time(0, 5)

            # Missing component/port/variable raises FileNotFoundError
            with self.assertRaises(FileNotFoundError):
                result.read_variable("missing", "out", "value")
            with self.assertRaises(FileNotFoundError):
                result.read_variable("sub/gain", "out", "missing_var", subport=0)
            with self.assertRaises(FileNotFoundError):
                result.read_port("sub/gain", "missing_port")

            # Invalid path segments raise ValueError
            for bad in ("../time", "", ".", ".."):
                with self.assertRaises(ValueError):
                    result.read_variable(bad, "out", "value")
                with self.assertRaises(ValueError):
                    result.read_variable("sub/gain", bad, "value")
                with self.assertRaises(ValueError):
                    result.read_variable("sub/gain", "out", bad, subport=0)

    def test_open_result_resolves_relative_paths_to_absolute(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            other = root / "other"
            other.mkdir()
            store_dir = root / "rel.hxr"
            _write_group(
                store_dir,
                {
                    "display_name": "Relative Result",
                    "start_time": 0.0,
                    "stop_time": 0.1,
                    "time_step": 0.1,
                    "total_samples": 2,
                },
            )
            _write_f64_array(store_dir / "time", [0.0, 0.1])
            _write_group(store_dir / "components", {})

            zip_file = root / "rel.hxrc"
            with zipfile.ZipFile(zip_file, "w", compression=zipfile.ZIP_STORED) as zf:
                for path in sorted(store_dir.rglob("*")):
                    if path.is_file():
                        zf.write(path, path.relative_to(store_dir).as_posix())

            original_cwd = Path.cwd()
            try:
                os.chdir(root)
                dir_result = open_result("rel.hxr")
                zip_result = open_result("rel.hxrc")
                self.assertTrue(Path(dir_result.path).is_absolute())
                self.assertTrue(Path(zip_result.path).is_absolute())

                os.chdir(other)
                reopened_dir = open_result(dir_result.path)
                reopened_zip = open_result(zip_result.path)
                self.assertEqual(reopened_dir.display_name, "Relative Result")
                self.assertEqual(reopened_zip.display_name, "Relative Result")
            finally:
                os.chdir(original_cwd)

    def test_list_ports_handles_deeply_nested_keys_and_reserved_names(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            store_dir = root / "reserved.hxr"
            _write_group(
                store_dir,
                {
                    "display_name": "Reserved Names",
                    "start_time": 0.0,
                    "stop_time": 0.1,
                    "time_step": 0.1,
                    "total_samples": 2,
                },
            )
            _write_f64_array(store_dir / "time", [0.0, 0.1])
            _write_group(store_dir / "components", {})
            _write_group(store_dir / "components" / "_con", {})
            _write_group(
                store_dir / "components" / "_con" / "_aux",
                {
                    "node_id": 0,
                    "node_kind": "signal",
                    "port_type": "output",
                    "connected": False,
                },
            )
            _write_f64_array(
                store_dir / "components" / "_con" / "_aux" / "value", [1.0, 2.0]
            )

            zip_file = root / "deep_and_reserved.hxrc"
            with zipfile.ZipFile(zip_file, "w", compression=zipfile.ZIP_STORED) as zf:
                for path in sorted(store_dir.rglob("*")):
                    if path.is_file():
                        zf.write(path, path.relative_to(store_dir).as_posix())
                # Add a 5,000-segment nested entry under components/ to ensure iterative walking.
                deep_key = "components/" + "/".join(["d"] * 5000) + "/leaf"
                zf.writestr(deep_key, b"")

            result = open_result(zip_file)
            ports = result.list_ports()
            self.assertEqual(len(ports), 1)
            self.assertEqual(ports[0].component, "con")
            self.assertEqual(ports[0].port, "aux")
            self.assertEqual(result.read_variable("con", "aux", "value"), [1.0, 2.0])
            self.assertEqual(result.read_port("con", "aux"), {"value": [1.0, 2.0]})

            # Malformed port group or array metadata surfaces its underlying error instead of FileNotFoundError.
            bad_port_dir = store_dir / "components" / "_con" / "broken"
            bad_port_dir.mkdir(parents=True, exist_ok=True)
            (bad_port_dir / "zarr.json").write_text("{not-json", encoding="utf-8")
            bad_var_dir = store_dir / "components" / "_con" / "_aux" / "corrupt"
            bad_var_dir.mkdir(parents=True, exist_ok=True)
            (bad_var_dir / "zarr.json").write_text("{not-json", encoding="utf-8")
            dir_result = open_result(store_dir)
            with self.assertRaises(OSError) as ctx:
                dir_result.read_port("con", "broken")
            self.assertNotIsInstance(ctx.exception, FileNotFoundError)
            with self.assertRaises(OSError) as var_ctx:
                dir_result.read_variable("con", "aux", "corrupt")
            self.assertNotIsInstance(var_ctx.exception, FileNotFoundError)
