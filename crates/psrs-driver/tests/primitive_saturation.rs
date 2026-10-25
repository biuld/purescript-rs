//! Saturated primitive elaboration preserves operand order and shared storage.
mod control_support;
use control_support::execute;

#[test]
fn saturated_foreign_calls_evaluate_operands_once_in_source_order() {
    execute(
        "primitive-saturated-order",
        r#"module Main where
foreign import "psrs:intrinsic#arrayWrite" write :: forall a. Array a -> Int -> a -> Array a
foreign import "psrs:intrinsic#intAdd" add :: Int -> Int -> Int
mark state digit result =
  let changed = write state 0 (intAdd (intMul (arrayIndex state 0) 10) digit)
  in if intEq (arrayIndex changed 0) 0 then 0 else result
main =
  let state = [0]
      result = add (mark state 1 19) (mark state 2 23)
  in if intEq (arrayIndex state 0) 12 then result else 1
"#,
        42,
    );
}

#[test]
fn saturated_foreign_call_keeps_trapping_operands() {
    execute(
        "primitive-saturated-trap",
        r#"module Main where
foreign import "psrs:intrinsic#intMul" multiply :: Int -> Int -> Int
main = multiply 0 (arrayIndex ([] :: Array Int) 0)
"#,
        134,
    );
}
