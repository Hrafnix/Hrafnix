# Signal Shaping Example

Example project exercising all 8 built-in `signal` shaping components in `models/shaping_and_lookup_tables.hxm`:

- Nonlinear shaping & noise: `additive_noise`, `dead_zone`, `hysteresis`, `rate_limiter`, `saturation`
- Multidimensional interpolation: `lookup_table_1d`, `lookup_table_2d`, `lookup_table_3d`

## Baseline Tests

`tests/shaping_and_lookup_tables.toml` defines two baseline test cases (`nominal` with `p_drive_amplitude = 2.0` and `stronger_drive` overriding `p_drive_amplitude` to `3.5`) against saved `.hxrc` archives under `tests/baselines/shaping_and_lookup_tables/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_shaping

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_shaping

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_shaping --update
```
