use super::*;

#[test]
fn differential_derived_record_comparisons_against_purs() {
    if !purs_available() {
        eprintln!("skipping: purs is not installed");
        return;
    }
    let eq = r"module Data.Eq where
class Eq a where
  eq :: a -> a -> Boolean
class Eq1 f where
  eq1 :: forall a. Eq a => f a -> f a -> Boolean
";
    let ord = r"module Data.Ord where
import Data.Ordering
class Ord a where
  compare :: a -> a -> Ordering
class Ord1 f where
  compare1 :: forall a. Ord a => f a -> f a -> Ordering
";
    let ordering = "module Data.Ordering where\ndata Ordering = LT | EQ | GT\n";
    let boolean = r"module Data.HeytingAlgebra where
conj :: Boolean -> Boolean -> Boolean
conj x y = if x then y else false
";
    for (name, field, context, accepted) in [
        (
            "nested-closed-record",
            "{ z :: { z :: f a, a :: a }, a :: a, empty :: {} }",
            true,
            true,
        ),
        (
            "explicit-record-constructor",
            "Record (z :: { z :: f a, a :: a }, a :: a, empty :: {})",
            true,
            true,
        ),
        (
            "closed-row-tail-alias",
            "Record (a :: a, empty :: {} | Tail f a)",
            true,
            true,
        ),
        ("empty-record", "{}", false, true),
        (
            "missing-nested-leaf-constraint",
            "{ nested :: { value :: a } }",
            false,
            false,
        ),
        ("unknown-record-tail", "{ value :: a | r }", true, false),
    ] {
        for class in ["Eq", "Ord"] {
            let constraints = if context {
                format!("({class}1 f, {class} a) => ")
            } else {
                String::new()
            };
            let main = format!(
                "module Main where\nimport Data.Eq\nimport Data.Ord\nimport Data.HeytingAlgebra\n\n\
                 type Tail f a = (z :: {{ z :: f a, a :: a }})\n\
                 data Box f r a = Box ({field})\n\
                 derive instance box :: {constraints}{class} (Box f r a)\n"
            );
            let sources = [
                ("Data.Eq.purs", eq),
                ("Data.Ord.purs", ord),
                ("Data.Ordering.purs", ordering),
                ("Data.HeytingAlgebra.purs", boolean),
                ("Main.purs", main.as_str()),
            ];
            let oracle = purs_sources_output(&format!("record-{class}-{name}"), &sources);
            assert_eq!(
                oracle.status.success(),
                accepted,
                "{class} {name}: {} {}",
                String::from_utf8_lossy(&oracle.stdout),
                String::from_utf8_lossy(&oracle.stderr)
            );
            let result = psrs_driver::check_program(&sources);
            assert_eq!(result.is_ok(), accepted, "{class} {name}: {result:?}");
            if !accepted {
                assert!(
                    purs_error_codes(&oracle)
                        .iter()
                        .any(|c| c == "NoInstanceFound")
                );
                assert!(
                    result
                        .unwrap_err()
                        .iter()
                        .any(|e| { e.diagnostic.code == Some("NoInstanceFound") })
                );
            }
        }
    }
}
