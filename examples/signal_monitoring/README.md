# Signal Monitoring Example

Example project exercising all 3 built-in `signal` monitoring components in `models/monitoring_and_guards.hxm`:

- Steady-state detection: `steady_state_identifier` (rectangular sliding window monitoring an exponential step response)
- Runtime safety guard: `stop_simulation` (threshold monitor configured as an over-temperature trip)
- Signal termination: `sink` (multi-input scalar sink connected to the monitored signals)

## Baseline Tests

`tests/monitoring_and_guards.toml` defines two baseline test cases (`nominal` with `p_settle_tolerance = 0.05` and `tighter_tolerance` overriding `p_settle_tolerance` to `0.01`) against saved `.hxrc` archives under `tests/baselines/monitoring_and_guards/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_monitoring

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_monitoring

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_monitoring --update
```
