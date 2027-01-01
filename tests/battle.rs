use scale_sense::{
    apply, name_scale, origin_tile_global_scale_is_divisor, receipt, refuse_divisor_as_multiplier,
    ScaleSense, SenseError,
};

/// First falsifier: named multiply scale `S` and named divide scale `1/S`
/// emit two different receipts.
#[test]
fn multiply_s_and_divide_reciprocal_emit_two_receipts() {
    let s = 4.0f32;
    let multiply = name_scale(s, ScaleSense::Multiplier).unwrap();
    let divide = name_scale(1.0 / s, ScaleSense::Divisor).unwrap();
    let left = receipt(&multiply);
    let right = receipt(&divide);
    assert_ne!(left, right);
    assert_ne!(left.value_bits, right.value_bits);
    assert_ne!(left.sense, right.sense);
}

/// A decode that treats `1/S` as `S` fails.
#[test]
fn decode_that_treats_reciprocal_as_s_fails() {
    let s = 4.0f32;
    let named_divide = name_scale(1.0 / s, ScaleSense::Divisor).unwrap();
    let err = apply(&named_divide, 2.0, ScaleSense::Multiplier).unwrap_err();
    assert_eq!(
        err,
        SenseError::SenseMismatch {
            named: ScaleSense::Divisor,
            claimed: ScaleSense::Multiplier,
        }
    );
    let treated_reciprocal_as_s = 2.0 * (1.0 / s);
    let honest = apply(&named_divide, 2.0, ScaleSense::Divisor).unwrap();
    assert_eq!(honest, 8.0);
    assert_eq!(treated_reciprocal_as_s, 0.5);
    assert_ne!(honest, treated_reciprocal_as_s);
}

#[test]
fn same_numeric_value_with_different_sense_emits_two_receipts() {
    let multiply = name_scale(4.0, ScaleSense::Multiplier).unwrap();
    let divide = name_scale(4.0, ScaleSense::Divisor).unwrap();
    assert_eq!(multiply.value, divide.value);
    assert_ne!(receipt(&multiply), receipt(&divide));
}

#[test]
fn origin_tile_divides_so_global_scale_is_a_divisor() {
    assert_eq!(origin_tile_global_scale_is_divisor(), ScaleSense::Divisor);
    let named = name_scale(2.0, origin_tile_global_scale_is_divisor()).unwrap();
    assert_eq!(apply(&named, 8.0, ScaleSense::Divisor).unwrap(), 4.0);
    assert!(apply(&named, 8.0, ScaleSense::Multiplier).is_err());
}

#[test]
fn multiplier_applied_as_divisor_refuses() {
    let named = name_scale(4.0, ScaleSense::Multiplier).unwrap();
    assert_eq!(
        apply(&named, 2.0, ScaleSense::Divisor),
        Err(SenseError::SenseMismatch {
            named: ScaleSense::Multiplier,
            claimed: ScaleSense::Divisor,
        })
    );
}

#[test]
fn refuse_divisor_as_multiplier_is_ok_for_named_multiplier() {
    let named = name_scale(4.0, ScaleSense::Multiplier).unwrap();
    assert_eq!(refuse_divisor_as_multiplier(&named), Ok(()));
}

#[test]
fn negative_scale_refuses() {
    assert_eq!(
        name_scale(-1.0, ScaleSense::Multiplier),
        Err(SenseError::NonPositive)
    );
}

#[test]
fn infinite_scale_refuses() {
    assert_eq!(
        name_scale(f32::INFINITY, ScaleSense::Divisor),
        Err(SenseError::NonFinite)
    );
}

#[test]
fn receipts_do_not_carry_a_rate_field() {
    let named = name_scale(4.0, ScaleSense::Multiplier).unwrap();
    let text = format!("{:?}", receipt(&named));
    assert!(!text.contains("rate"));
    assert!(!text.contains("tok/s"));
}
