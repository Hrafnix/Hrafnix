# Spring-Mass Oscillator Example

End-to-end example demonstrating:
1. Running `hrafnix simulate --model spring_mass.hxm` on a Hrafnix project (`models/spring_mass.hxm`)
2. Opening the exact Zarr v3 store reported by `hrafnix simulate --model spring_mass.hxm --print-result-path` via `Project.open_result()`
3. Plotting the TLM response against the analytical solution $x(t) = 0.1\cos(10t)$ with `matplotlib`
4. Running baseline regression tests with `hrafnix test` (`tests/spring_mass.toml`)

## Usage

```bash
# Run the analytical comparison plot (overlays x(t) = 0.1 * cos(10t))
uv run python examples/spring_mass/run_and_plot.py

# Or plot recorded signals with the workspace helper CLI
uv run plot-model examples/spring_mass --signals "mass/b/position" "mass/b/velocity" "spring/b/force"
```

Pass `--show` to either command to open an interactive window. Both commands run a new simulation and plot the result reported by that run.

The CLI prints the result path on a single line in `--print-result-path` mode, so the project path cannot contain line breaks.

When running `hrafnix simulate` directly, use `--single-file` to produce an `.hxrc` archive. Hrafnix writes to a temporary staging directory under `results/` that does not appear in saved-result listings. If the archive cannot be published, Hrafnix moves the finalized store to a matching `.hxr` directory when possible.

Before starting, Hrafnix checks that the results filesystem supports hard links so it can publish the archive atomically without overwriting an existing file. On volumes without hard-link support, omit `--single-file` to keep the regular `.hxr` output. Ctrl+C (or `SIGTERM` or `SIGHUP` on Unix) cancels with exit code 130 and removes the staging directory without publishing an unfinished archive or removing completed results.

## Baseline Tests

`tests/spring_mass.toml` defines two baseline test cases (`nominal` with the default $k = 100\text{ N/m}$ and `stiff_spring` overriding `p_stiffness` to $400\text{ N/m}$) against saved `.hxrc` archives under `tests/baselines/spring_mass/`.

```bash
# Validate the project, test spec, and baseline archives
cargo run -p hrafnix -- check examples/spring_mass

# Run all baseline test cases
cargo run -p hrafnix -- test examples/spring_mass

# Run a single case
cargo run -p hrafnix -- test examples/spring_mass --case stiff_spring

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/spring_mass --update
```
