# Signal Logic Example

Example project exercising all 9 built-in `signal` logic components in `models/combinational_and_sequential_logic.hxm`:

- Sequential elements: `jk_latch`, `counter`, `sr_latch`
- Comparators: `greater_than`, `less_than`
- Combinational gates: `not`, `and`, `or`, `xor`

## Baseline Tests

`tests/combinational_and_sequential_logic.toml` defines two baseline test cases (`nominal` with `p_compare_level = 4.5` and `late_trigger` overriding `p_compare_level` to `8.5`) against saved `.hxrc` archives under `tests/baselines/combinational_and_sequential_logic/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_logic

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_logic

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_logic --update
```
