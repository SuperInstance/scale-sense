# scale-sense

`scale-sense` names whether a per-tensor f32 NVFP4 scale is a multiplier or a divisor, and refuses applying a divisor as a multiplier.

`origin-tile` stores `global_scale` and divides by that scale before quantize. `scale-swizzle` names linear versus blocked layout. Neither names multiply versus divide.

This is an independent crate. The library has no dependencies.

## Install

The library name is `scale_sense`.

```rust
use scale_sense::{name_scale, receipt, ScaleSense};

let multiply = name_scale(4.0, ScaleSense::Multiplier).unwrap();
let divide = name_scale(0.25, ScaleSense::Divisor).unwrap();
assert_ne!(receipt(&multiply), receipt(&divide));
```

## Level 1 — name the sense

A scale is named `Multiplier` or `Divisor` before it is applied.

## Level 2 — two receipts

Named multiply `S` and named divide `1/S` emit two different receipts.

## Level 3 — refuse a mix

A decode that treats a named divisor as a multiplier fails.

## Level 4 — what a successful apply does not prove

A named sense does not prove that a kernel used that sense. `origin-tile` dividing by `global_scale` does not prove a GPU rate.

## For agents

1. Name the sense before applying the scale.
2. Keep multiply `S` and divide `1/S` as two receipts.
3. On `SenseMismatch`, do not apply the scale.
4. Treat `origin-tile` `global_scale` as a divisor.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
