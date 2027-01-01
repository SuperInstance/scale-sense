# scale-sense agent contract

## Call

- `name_scale(value, sense) -> Result<NamedScale, SenseError>`
- `receipt(named) -> ScaleReceipt`
- `apply(named, code, claimed) -> Result<f32, SenseError>`
- `refuse_divisor_as_multiplier(named) -> Result<(), SenseError>`
- `origin_tile_global_scale_is_divisor() -> ScaleSense`
- `ScaleSense::Multiplier` and `ScaleSense::Divisor`

## Success

`Ok(NamedScale)` means the value was finite and positive and the sense was named.

`receipt` of multiply `S` and divide `1/S` are two different receipts.

`apply` succeeds only when the claimed sense matches the named sense.

## Failure

| Error | Meaning |
|---|---|
| `SenseError::NonFinite` | the scale or code was NaN or infinite |
| `SenseError::NonPositive` | the scale was zero or negative |
| `SenseError::SenseMismatch` | a divisor was applied as a multiplier, or the reverse |

On any error, emit no decoded value.

## Invariants

- Sense is named before apply.
- Multiply `S` and divide `1/S` stay two receipts.
- `origin-tile` `global_scale` is a divisor.
- This crate does not quantize and does not emit a rate.

## Out of scope

Quantize, swizzle, GPU kernels, NVFP4 GEMM, MXFP4, layout names, and rate claims.

## Does not prove

A named multiplier does not prove that a kernel multiplied.

A named divisor does not prove that a kernel divided.

`origin-tile` dividing by `global_scale` does not prove an exclusive NVFP4 window.

A successful apply does not prove a rate.
