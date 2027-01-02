# Signal Filters and Control Example

Example project exercising all 9 built-in `signal` filter and control components in `models/filters_and_controllers.hxm`:

- Low-pass and high-pass filters: `lp1_filter`, `lp2_filter`, `hp1_filter`, `hp2_filter`
- Transfer functions & integration: `first_order_transfer_function`, `second_order_transfer_function`, `integrator`
- Feedback controllers: `pid`, `pi_lead`

## Baseline Tests

`tests/filters_and_controllers.toml` defines two baseline test cases (`nominal` with `p_cutoff_omega = 30.0 rad/s` and `higher_cutoff` overriding `p_cutoff_omega` to `60.0 rad/s`) against saved `.hxrc` archives under `tests/baselines/filters_and_controllers/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_filters_and_control

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_filters_and_control

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_filters_and_control --update
```
