//! Name whether a per-tensor f32 NVFP4 scale is a multiplier or a divisor.
//!
//! `origin-tile` stores `global_scale` and divides by that scale before
//! quantize. `scale-swizzle` names linear versus blocked layout. Neither
//! names multiply versus divide. This crate names the sense and refuses
//! applying a divisor as a multiplier.
//!
//! ```
//! use scale_sense::{name_scale, receipt, ScaleSense};
//!
//! let multiply = name_scale(4.0, ScaleSense::Multiplier).unwrap();
//! let divide = name_scale(0.25, ScaleSense::Divisor).unwrap();
//! assert_ne!(receipt(&multiply), receipt(&divide));
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Whether a named scale multiplies or divides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScaleSense {
    /// Apply the scale by multiplying.
    Multiplier,
    /// Apply the scale by dividing.
    Divisor,
}

impl ScaleSense {
    /// Stable name: `multiplier` or `divisor`.
    pub const fn name(self) -> &'static str {
        match self {
            ScaleSense::Multiplier => "multiplier",
            ScaleSense::Divisor => "divisor",
        }
    }
}

impl fmt::Display for ScaleSense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One named per-tensor f32 scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NamedScale {
    pub value: f32,
    pub sense: ScaleSense,
}

/// Receipt of a named scale. Multiply `S` and divide `1/S` emit two receipts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScaleReceipt {
    pub value_bits: u32,
    pub sense: ScaleSense,
}

/// Why a scale call was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum SenseError {
    NonFinite,
    NonPositive,
    SenseMismatch {
        named: ScaleSense,
        claimed: ScaleSense,
    },
}

impl fmt::Display for SenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SenseError::NonFinite => write!(f, "scale is not finite"),
            SenseError::NonPositive => write!(f, "scale is not positive"),
            SenseError::SenseMismatch { named, claimed } => {
                write!(f, "named {named} scale applied as {claimed}")
            }
        }
    }
}

impl std::error::Error for SenseError {}

/// Name a finite positive scale as a multiplier or a divisor.
pub fn name_scale(value: f32, sense: ScaleSense) -> Result<NamedScale, SenseError> {
    if !value.is_finite() {
        return Err(SenseError::NonFinite);
    }
    if value <= 0.0 {
        return Err(SenseError::NonPositive);
    }
    Ok(NamedScale { value, sense })
}

/// Receipt of a named scale. The bits and the sense both enter the receipt.
pub fn receipt(named: &NamedScale) -> ScaleReceipt {
    ScaleReceipt {
        value_bits: named.value.to_bits(),
        sense: named.sense,
    }
}

/// Apply a named scale. The claimed sense must match the named sense.
///
/// A divisor applied as a multiplier is [`SenseError::SenseMismatch`].
pub fn apply(named: &NamedScale, code: f32, claimed: ScaleSense) -> Result<f32, SenseError> {
    if named.sense != claimed {
        return Err(SenseError::SenseMismatch {
            named: named.sense,
            claimed,
        });
    }
    if !code.is_finite() {
        return Err(SenseError::NonFinite);
    }
    let out = match named.sense {
        ScaleSense::Multiplier => code * named.value,
        ScaleSense::Divisor => code / named.value,
    };
    if !out.is_finite() {
        return Err(SenseError::NonFinite);
    }
    Ok(out)
}

/// Decode that treats a named divisor `1/S` as multiplier `S` refuses.
pub fn refuse_divisor_as_multiplier(named: &NamedScale) -> Result<(), SenseError> {
    if named.sense == ScaleSense::Divisor {
        return Err(SenseError::SenseMismatch {
            named: ScaleSense::Divisor,
            claimed: ScaleSense::Multiplier,
        });
    }
    Ok(())
}

/// `origin-tile` divides by `global_scale` before quantize. That scale is a divisor.
pub fn origin_tile_global_scale_is_divisor() -> ScaleSense {
    ScaleSense::Divisor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiply_s_and_divide_one_over_s_emit_two_receipts() {
        let multiply = name_scale(4.0, ScaleSense::Multiplier).unwrap();
        let divide = name_scale(0.25, ScaleSense::Divisor).unwrap();
        assert_ne!(receipt(&multiply), receipt(&divide));
        assert_eq!(receipt(&multiply).sense, ScaleSense::Multiplier);
        assert_eq!(receipt(&divide).sense, ScaleSense::Divisor);
    }

    #[test]
    fn decode_that_treats_divisor_as_multiplier_fails() {
        let divide = name_scale(0.25, ScaleSense::Divisor).unwrap();
        assert_eq!(
            apply(&divide, 8.0, ScaleSense::Multiplier),
            Err(SenseError::SenseMismatch {
                named: ScaleSense::Divisor,
                claimed: ScaleSense::Multiplier,
            })
        );
        assert_eq!(
            refuse_divisor_as_multiplier(&divide),
            Err(SenseError::SenseMismatch {
                named: ScaleSense::Divisor,
                claimed: ScaleSense::Multiplier,
            })
        );
    }

    #[test]
    fn matching_sense_applies() {
        let multiply = name_scale(4.0, ScaleSense::Multiplier).unwrap();
        let divide = name_scale(4.0, ScaleSense::Divisor).unwrap();
        assert_eq!(apply(&multiply, 2.0, ScaleSense::Multiplier).unwrap(), 8.0);
        assert_eq!(apply(&divide, 8.0, ScaleSense::Divisor).unwrap(), 2.0);
    }

    #[test]
    fn origin_tile_global_scale_is_named_divisor() {
        assert_eq!(
            origin_tile_global_scale_is_divisor(),
            ScaleSense::Divisor
        );
    }

    #[test]
    fn non_positive_or_non_finite_refuses() {
        assert_eq!(
            name_scale(0.0, ScaleSense::Multiplier),
            Err(SenseError::NonPositive)
        );
        assert_eq!(
            name_scale(f32::NAN, ScaleSense::Divisor),
            Err(SenseError::NonFinite)
        );
    }
}
