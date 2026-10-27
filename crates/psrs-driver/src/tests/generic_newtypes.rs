use super::*;

const POLYKIND_WRAP: &str = r"module Kinds (Wrap(..)) where
import Data.Generic.Rep (class Generic)
newtype Wrap :: forall k. (k -> Type) -> k -> Type
newtype Wrap f a = Wrap (f a)
derive instance genericWrap :: Generic (Wrap f a) _
";

#[test]
fn generic_newtypes_round_trip_polymorphic_records_and_functions() {
    let source = r#"module Main where
import Prelude
import Data.Generic.Rep (class Generic, Constructor(..), Argument(..), from, to)

newtype RecordBox a = RecordBox { value :: a, label :: String }
derive instance genericRecordBox :: Generic (RecordBox a) _

newtype Callback a = Callback (a -> a)
derive instance genericCallback :: Generic (Callback a) _

readBox :: RecordBox Int -> Int
readBox (RecordBox r) = r.value
runCallback :: Callback Int -> Int
runCallback (Callback f) = f 21

main :: Int
main =
  let payload = case from (RecordBox { value: 41, label: "ok" }) of
        Constructor (Argument r) -> r
      rebuilt = to (Constructor (Argument { value: 1, label: "ok" })) :: RecordBox Int
      callback = to (from (Callback (\n -> n + n))) :: Callback Int
  in if payload.label == "ok" && runCallback callback == 42
       then payload.value + readBox rebuilt else 1
"#;
    let Some(output) = run_program_with_prelude_wasmtime(&[("Main.purs", source)]) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn generic_eq_and_ord_newtype_instances_compose_across_modules() {
    let producer = r"module Box (Box(..)) where
import Prelude
import Data.Generic.Rep (class Generic)
newtype Box a = Box a
derive instance genericBox :: Generic (Box a) _
derive instance eqBox :: Eq a => Eq (Box a)
derive instance ordBox :: Ord a => Ord (Box a)
";
    let consumer = r#"module Main where
import Prelude
import Box (Box(..))
import Data.Generic.Rep (Constructor(..), Argument(..), from, to)
unbox :: forall a. Box a -> a
unbox (Box a) = a
main :: Int
main =
  let text = to (from (Box "ok")) :: Box String
      number = to (Constructor (Argument 42)) :: Box Int
  in if unbox text == "ok" && Box 1 < number && number == Box 42
       then unbox number else 1
"#;
    for declaration in ["data", "newtype"] {
        let producer = producer.replace("newtype Box", &format!("{declaration} Box"));
        for reexport in [false, true] {
            let bridge = "module Bridge (module Box) where\nimport Box\n";
            let consumer = if reexport {
                consumer.replace("import Box (Box(..))", "import Bridge (Box(..))")
            } else {
                consumer.to_owned()
            };
            let mut sources = vec![("Box.purs", producer.as_str())];
            if reexport {
                sources.push(("Bridge.purs", bridge));
            }
            sources.push(("Main.purs", consumer.as_str()));
            let Some(output) = run_program_with_prelude_wasmtime(&sources) else {
                return;
            };
            assert_eq!(
                output.status.code(),
                Some(42),
                "{declaration}, reexport {reexport}: {output:?}"
            );
        }
    }
}

#[test]
fn imported_generic_newtype_heads_share_fresh_polykind_scopes() {
    let producer = POLYKIND_WRAP;
    let consumer = r#"module Main where
import Kinds (Wrap(..))
import Type.Proxy (Proxy(..))
import Data.Maybe (Maybe(..))
import Data.Generic.Rep (from, to)
proxy :: Wrap Proxy "ok"
proxy = to (from (Wrap Proxy :: Wrap Proxy "ok"))
ints :: Wrap Maybe Int
ints = to (from (Wrap (Just 42) :: Wrap Maybe Int))
main :: Int
main = case proxy of
  Wrap Proxy -> case ints of
    Wrap (Just n) -> n
    _ -> 1
"#;
    let Some(output) =
        run_program_with_prelude_wasmtime(&[("Kinds.purs", producer), ("Main.purs", consumer)])
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn imported_array_constructor_heads_preserve_checked_core_types() {
    let consumer = r#"module Main where
import Kinds (Wrap(..))
import Type.Proxy (Proxy(..))
import Data.Generic.Rep (from, to)
proxy :: Wrap Proxy "ok"
proxy = to (from (Wrap Proxy :: Wrap Proxy "ok"))
ints :: Wrap Array Int
ints = to (from (Wrap [42] :: Wrap Array Int))
main :: Int
main = case proxy of
  Wrap Proxy -> case ints of
    Wrap xs -> arrayIndex xs 0
"#;
    let (sources, prefix) =
        crate::prelude::prepend(&[("Kinds.purs", POLYKIND_WRAP), ("Main.purs", consumer)]).unwrap();
    let core = crate::program::lower_program_to_core_with_trusted_prefix(&sources, prefix).unwrap();
    core.verify()
        .expect("checked producer heads survive Core linking");
}

#[test]
fn imported_newtype_wildcards_retain_their_checked_underlying_type() {
    let producer = r"module Wrapped (Wrapped(..)) where
import Data.Newtype (class Newtype)
newtype Wrapped a = Wrapped (Array a)
derive instance newtypeWrapped :: Newtype (Wrapped a) _
";
    let consumer = r#"module Main where
import Prelude
import Wrapped (Wrapped(..))
import Data.Newtype (wrap, unwrap)
ints :: Wrapped Int
ints = wrap [42]
texts :: Wrapped String
texts = wrap ["ok"]
main :: Int
main = if arrayIndex (unwrap texts) 0 == "ok"
  then arrayIndex (unwrap ints) 0 else 1
"#;
    let Some(output) =
        run_program_with_prelude_wasmtime(&[("Wrapped.purs", producer), ("Main.purs", consumer)])
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn checked_instance_heads_reject_a_wrong_generic_representation_in_both_pipelines() {
    let sources = [
        (
            "Rep.purs",
            include_str!("../../tests/fixtures/generic-instance-imports/Rep.purs"),
        ),
        (
            "Box.purs",
            include_str!("../../tests/fixtures/generic-instance-imports/Box.purs"),
        ),
        (
            "Reject.purs",
            include_str!("../../tests/fixtures/generic-instance-imports/Reject.purs"),
        ),
    ];
    let strict =
        crate::typecheck_program_sources(&sources).expect_err("wrong representation label");
    let lenient =
        crate::check_program_types_lenient(&sources).expect_err("wrong representation label");
    for errors in [strict, lenient] {
        assert!(
            errors
                .iter()
                .any(|e| e.source == DiagnosticOrigin::Source(2)
                    && e.diagnostic.code == Some("TypesDoNotUnify")),
            "{errors:?}"
        );
    }
}

#[test]
fn imported_instance_context_only_binders_are_fresh_for_each_use() {
    let producer = r#"module Evidence (class Evidence, evidence, class Link, link) where
import Type.Proxy (Proxy(..))
class Link (a :: Type) (b :: Symbol) | a -> b where
  link :: a -> Proxy b
class Evidence a where
  evidence :: a -> Int
instance linkInt :: Link Int "integer" where
  link _ = Proxy
instance linkString :: Link String "text" where
  link _ = Proxy
instance linkedEvidence :: Link a b => Evidence a where
  evidence a = case link a of
    Proxy -> 42
"#;
    let consumer = r#"module Main where
import Prelude
import Evidence (evidence)
main :: Int
main = if evidence 1 == evidence "ok" then 42 else 1
"#;
    let Some(output) =
        run_program_with_prelude_wasmtime(&[("Evidence.purs", producer), ("Main.purs", consumer)])
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}
