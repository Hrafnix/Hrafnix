# Hrafnix Review & Code Generation Guidelines

## Validated Simulation Invariants

Keep these upstream guarantees in mind when reviewing or authoring simulation components under `crates/hrafnix_built_in_registry/` and `crates/hrafnix_simulation_types/`:

1. **Component parameters are already validated before construction:**
   - `hrafnix_expression_engine` rejects `NaN` and `±Inf` float results (`finite_float`) and canonicalizes `-0.0` to `0.0`.
   - `BuiltInComponentDefinition` constraints (`NumberConstraint`, `check_constraints`) validate parameter bounds and cross-parameter ordering (e.g., `p_frequency > 0`, `0 <= p_duty_cycle <= 1`, `p_start_time < p_stop_time`, `p_logical_low < p_threshold < p_logical_high`) before `create_component` runs.
   - `extract_number` additionally enforces `ensure_finite` at extraction time.
2. **Simulation timing is validated by `SimulationConfig` before stepping:**
   - `start_time`, `stop_time`, and `time_step` are finite, with `0.0 <= start_time < stop_time`, `time_step > 0.0`, `time_step <= stop_time - start_time`, at least 16 bits of sub-step timestamp precision (`time_step >= 65_536 * ulp(final_time)`), and strictly increasing fixed-step timestamps (`step.mul_add(time_step, start_time)`).
3. **All runtime component outputs are validated finite with `ensure_finite`:**
   - Signal components write scalar outputs via `PortData::set_finite_signal_scalar` (which calls `ensure_finite`), and physical/power components validate computed outputs and state updates via `ensure_finite(&[...])`, rejecting `NaN` and `±Inf` with `simulation_non_finite` before they can propagate downstream.

## Code Review Focus for Numerical Code

- **Do flag** bugs that affect realistic fixed-step engineering simulations: decimal-grid rounding (e.g., `0.1`, `0.03`, `0.01`), division by zero, domain errors (`sqrt`, `log`, `asin`, `acos`), re-`initialize` state leaks, algebraic-loop ordering, buffer allocation OOM, or `NaN` swallowing on dynamic runtime port inputs.
- **Do not flag** adversarial floating-point corner cases that require physically meaningless inputs (such as `1e12` simulation start times with `0.01 s` steps, `±1e308` spans/baselines, `2^53 Hz` frequencies, `1e-18` duty cycles/periods, or `NaN`/`Inf` parameters bypassing the expression engine).
