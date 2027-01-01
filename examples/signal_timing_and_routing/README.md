# Signal Timing and Routing Example

Example project exercising all 7 built-in `signal` timing and routing components in `models/delays_and_routing.hxm`:

- Delays & sampling: `unit_delay`, `time_delay`, `variable_time_delay`, `sample_and_hold`
- Signal routing: `dual_route`, `triple_route`, `quad_route`

## Baseline Tests

`tests/delays_and_routing.toml` defines two baseline test cases (`nominal` with `p_delay_time = 0.05 s` and `longer_delay` overriding `p_delay_time` to `0.12 s`) against saved `.hxrc` archives under `tests/baselines/delays_and_routing/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_timing_and_routing

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_timing_and_routing

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_timing_and_routing --update
```
