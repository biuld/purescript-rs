use super::*;

const EQ: &str = r#"module Data.Eq where
class Eq a where
  eq :: a -> a -> Boolean
class Eq1 f where
  eq1 :: forall a. Eq a => f a -> f a -> Boolean
instance eqInt :: Eq Int where
  eq x y = intEq x y
"#;
const ORDERING: &str = "module Data.Ordering where\ndata Ordering = LT | EQ | GT\n";
const ORD: &str = r#"module Data.Ord where
import Data.Ordering
class Ord a where
  compare :: a -> a -> Ordering
class Ord1 f where
  compare1 :: forall a. Ord a => f a -> f a -> Ordering
instance ordInt :: Ord Int where
  compare x y = if intEq x y then EQ else if intLt x y then LT else GT
"#;
#[test]
fn eq_and_ord_expand_applied_variable_aliases_and_use_higher_kinded_dictionaries() {
    let main = r#"module Main where
import Data.Eq
import Data.Ord
import Data.Ordering

data Maybe a = Nothing | Just a
derive instance eqMaybe :: Eq a => Eq (Maybe a)
derive instance eq1Maybe :: Eq1 Maybe
derive instance ordMaybe :: Ord a => Ord (Maybe a)
derive instance ord1Maybe :: Ord1 Maybe

type Applied f a = f a
data Box f a = Box (Applied f a)
derive instance eqBox :: (Eq1 f, Eq a) => Eq (Box f a)
derive instance ordBox :: (Ord1 f, Ord a) => Ord (Box f a)

main :: Int
main = if eq (Box (Just 4)) (Box (Just 4)) then
  if eq (Box (Just 4)) (Box (Just 5)) then 1 else
    case compare (Box (Just 4)) (Box (Just 5)) of
      LT -> 42
      _ -> 2
  else 3
"#;
    run_comparison(main);
}

fn run_comparison(main: &str) {
    let sources = [
        ("Data.Eq.purs", EQ),
        ("Data.Ordering.purs", ORDERING),
        ("Data.Ord.purs", ORD),
        ("Main.purs", main),
    ];
    crate::check_program(&sources).expect("derived comparisons should type check");
    let Some(output) = run_program_with_wasmtime(&sources) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn eq_and_ord_descend_nested_record_aliases_and_order_labels() {
    let main = r"module Main where
import Data.Eq
import Data.Ord
import Data.Ordering

data Maybe a = Nothing | Just a
derive instance eqMaybe :: Eq a => Eq (Maybe a)
derive instance eq1Maybe :: Eq1 Maybe
derive instance ordMaybe :: Ord a => Ord (Maybe a)
derive instance ord1Maybe :: Ord1 Maybe

type Applied f a = f a
type Payload f a = { z :: Applied f a, a :: Int }
data Box f a = Box { z :: Payload f a, a :: Int, empty :: {} }
derive instance eqBox :: (Eq1 f, Eq a) => Eq (Box f a)
derive instance ordBox :: (Ord1 f, Ord a) => Ord (Box f a)
data Empty = Empty {}
derive instance eqEmpty :: Eq Empty
derive instance ordEmpty :: Ord Empty

make key inner value = Box { z: { z: Just value, a: inner }, a: key, empty: {} }
isLT result = case result of
  LT -> true
  _ -> false
isEQ result = case result of
  EQ -> true
  _ -> false

main :: Int
main = if eq (Empty {}) (Empty {}) then
  if isEQ (compare (Empty {}) (Empty {})) then
    if eq (make 0 0 4) (make 0 0 4) then
      if eq (make 0 0 4) (make 0 0 5) then 1 else
        if isLT (compare (make 0 9 8) (make 1 0 0)) then
          if isLT (compare (make 0 0 99) (make 0 1 0)) then
            if isLT (compare (make 0 0 4) (make 0 0 5)) then 42 else 2
          else 3
        else 4
    else 5
  else 6
else 7
";
    for declaration in ["data", "newtype"] {
        for representation in [
            "{ z :: Payload f a, a :: Int, empty :: {} }",
            "Record (z :: Payload f a, a :: Int, empty :: {})",
            "Record (OuterRow f a)",
            "Record (a :: Int, empty :: {} | TailRow f a)",
            "(Record (OuterRow f a) :: Type)",
        ] {
            let main = main.replace(
                "data Box f a = Box { z :: Payload f a, a :: Int, empty :: {} }",
                &format!("type OuterRow f a = (z :: Payload f a, a :: Int, empty :: {{}})\ntype TailRow f a = (z :: Payload f a)\n{declaration} Box f a = Box ({representation})"),
            );
            run_comparison(&main);
            let (producer, consumer) = main.split_once("isLT result").unwrap();
            let producer = producer.replace("module Main where", "module Boxes (Maybe(..), Box(..), Empty(..), Applied, Payload, OuterRow, TailRow, make) where");
            let consumer = format!(
                "module Main where\nimport Boxes\nimport Data.Eq\nimport Data.Ord\nimport Data.Ordering\nisLT result{consumer}"
            );
            let sources = [
                ("Data.Eq.purs", EQ),
                ("Data.Ordering.purs", ORDERING),
                ("Data.Ord.purs", ORD),
                ("Boxes.purs", producer.as_str()),
                ("Main.purs", consumer.as_str()),
            ];
            let Some(output) = run_program_with_wasmtime(&sources) else {
                return;
            };
            assert_eq!(
                output.status.code(),
                Some(42),
                "{representation}: {output:?}"
            );
            if representation.starts_with('{') {
                let aliases = format!(
                    "module RecordAliases where\n{}\n",
                    producer
                        .lines()
                        .filter(|line| line.starts_with("type "))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                let producer = producer
                    .lines()
                    .filter(|line| !line.starts_with("type "))
                    .collect::<Vec<_>>()
                    .join("\n")
                    .replace(
                        "Applied, Payload, OuterRow, TailRow,",
                        "module RecordAliases,",
                    )
                    .replace("import Data.Eq", "import RecordAliases\nimport Data.Eq");
                let sources = [
                    ("Data.Eq.purs", EQ),
                    ("Data.Ordering.purs", ORDERING),
                    ("Data.Ord.purs", ORD),
                    ("RecordAliases.purs", aliases.as_str()),
                    ("Boxes.purs", producer.as_str()),
                    ("Main.purs", consumer.as_str()),
                ];
                let Some(output) = run_program_with_wasmtime(&sources) else {
                    return;
                };
                assert_eq!(output.status.code(), Some(42), "imported alias: {output:?}");
            }
        }
    }
}

#[test]
fn record_comparisons_retain_open_tails_and_missing_leaf_obligations() {
    for class in ["Eq", "Ord"] {
        for (field, context) in [
            ("{ value :: a | r }", format!("{class} a")),
            ("{ nested :: { value :: a } }", String::new()),
        ] {
            let context = if context.is_empty() {
                context
            } else {
                format!("{context} => ")
            };
            let source = format!(
                "module Main where\nimport Data.Eq\nimport Data.Ord\ndata Box r a = Box ({field})\nderive instance box :: {context}{class} (Box r a)\n"
            );
            let errors = crate::check_program(&[
                ("Data.Eq.purs", EQ),
                ("Data.Ordering.purs", ORDERING),
                ("Data.Ord.purs", ORD),
                ("Main.purs", &source),
            ])
            .expect_err("unavailable field comparison must be rejected");
            assert!(
                errors
                    .iter()
                    .any(|e| e.diagnostic.code == Some("NoInstanceFound")),
                "{errors:?}"
            );
        }
    }
}
