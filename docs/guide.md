# scale-sense guide

## Why the sense stays named

A per-tensor f32 scale can be stored as `S` or as `1/S`. Multiplying by `S` and dividing by `1/S` can recover the same row. The stored number alone does not name which operation the caller meant.

`origin-tile` divides relative values by `global_scale` before quantize when that scale is not 1. That is a divisor. `scale-swizzle` names linear versus blocked layout of the scale bytes. Layout is not sense.

## Caller job

1. Read the stored f32.
2. Name it `Multiplier` or `Divisor`.
3. Call `apply` with the same sense.
4. On `SenseMismatch`, emit no decoded value.

## Receipts

`receipt` stores the f32 bits and the sense. Multiply `4.0` and divide `0.25` emit two receipts. The same bits with two senses also emit two receipts.

## Apply

| Named sense | Claimed sense | Result |
|---|---|---|
| multiplier `4.0` | multiplier | `code * 4.0` |
| divisor `4.0` | divisor | `code / 4.0` |
| divisor `0.25` | multiplier | refusal |

## What this crate does not do

It does not quantize, does not swizzle, does not launch a kernel, and does not emit a rate.
