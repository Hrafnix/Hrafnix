# Signal Sources Example

Example project exercising all 13 built-in `signal` source components in `models/waveform_sources.hxm`:

- Clocks & constants: `constant`, `time`, `timestep` (combined via `sum`)
- Step & ramp profiles: `step`, `soft_step`, `step_exponential_delay`, `ramp`, `staircase`
- Pulse & periodic waveforms: `pulse`, `pulse_wave`, `square_wave`, `sine_wave`
- Stochastic source: `noise_generator` (deterministic Box-Muller Gaussian)

## Baseline Tests

`tests/waveform_sources.toml` defines two baseline test cases (`nominal` with `p_amplitude = 2.0` and `scaled_amplitude` overriding `p_amplitude` to `4.0`) against saved `.hxrc` archives under `tests/baselines/waveform_sources/`.

```bash
# Validate the project, model, test spec, and baseline archives
cargo run -p hrafnix -- check examples/signal_sources

# Run all baseline test cases
cargo run -p hrafnix -- test examples/signal_sources

# Regenerate baseline archives after an intentional model change
cargo run -p hrafnix -- test examples/signal_sources --update
```
