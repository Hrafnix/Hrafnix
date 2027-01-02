# Signal Math Example

Example project exercising all 29 built-in `signal` math components across two time-varying models:

1. `models/arithmetic_and_bounds.hxm`: covers `sum`, `gain`, `add`, `subtract`, `multiply`, `divide`, `square`, `square_root`, `power`, `absolute_value`, `sign`, `floor`, `ceil`, `round`, `min`, and `max` driven by a ramp and constant sources.
2. `models/trigonometric_and_exponential.hxm`: covers `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `exp`, `log`, and `log10` driven by a bounded sine/cosine sweep.

## Baseline Tests

- `tests/arithmetic_and_bounds.toml`: `nominal` (`p_scale = 0.25`) and `faster_ramp` (`p_scale = 0.5`).
- `tests/trigonometric_and_exponential.toml`: `nominal` (`p_amplitude = 0.75`) and `smaller_amplitude` (`p_amplitude = 0.4`).

```bash
# Validate the project, models, test specs, and baseline archives
cargo run -p hrafnix -- check examples/signal_math

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_math

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_math --update
```
