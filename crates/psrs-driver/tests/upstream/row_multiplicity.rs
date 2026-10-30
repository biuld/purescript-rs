use super::*;

fn compare(name: &str, source: &str, expected: Option<&str>) {
    let sources = [("Main.purs", source)];
    if purs_available() {
        let native = purs_sources_output(&format!("row-multiplicity-{name}"), &sources);
        assert_eq!(
            native.status.success(),
            expected.is_none(),
            "{name}: {native:?}"
        );
        if let Some(code) = expected {
            assert!(
                purs_error_codes(&native)
                    .iter()
                    .any(|actual| actual == code),
                "{name}: {native:?}"
            );
        }
    }
    let ours = psrs_driver::check_program(&sources);
    match expected {
        None => assert!(ours.is_ok(), "{name}: {:?}", ours.err()),
        Some(code) => {
            let errors = ours.expect_err("native rejection must remain rejected");
            assert!(!errors.is_empty(), "{name}");
            assert!(
                errors
                    .iter()
                    .all(|error| error.diagnostic.code == Some(code)),
                "{name}: {errors:?}"
            );
        }
    }
}

#[test]
fn flat_row() {
    compare(
        "flat-row",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
value :: Proxy (x :: Int, x :: Boolean)
value = Proxy
"#,
        None,
    );
}

#[test]
fn flat_record() {
    compare(
        "flat-record",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
value :: Proxy { x :: Int, x :: Boolean }
value = Proxy
"#,
        None,
    );
}

#[test]
fn constructor_record() {
    compare(
        "constructor-record",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
value :: Proxy (Record (x :: Int, x :: Boolean))
value = Proxy
"#,
        None,
    );
}

#[test]
fn reorder_distinct() {
    compare(
        "reorder-distinct",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
identity :: Proxy (x :: Int, y :: String, x :: Boolean) -> Proxy (y :: String, x :: Int, x :: Boolean)
identity p = p
"#,
        None,
    );
}

#[test]
fn reorder_equal() {
    compare(
        "reorder-equal",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
identity :: Proxy (x :: Int, x :: Boolean) -> Proxy (x :: Boolean, x :: Int)
identity p = p
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn drop_occurrence() {
    compare(
        "drop-occurrence",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
identity :: Proxy (x :: Int, x :: Boolean) -> Proxy (x :: Int)
identity p = p
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn bad_second_kind() {
    compare(
        "bad-second-kind",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
value :: Proxy (x :: Int, x :: "bad")
value = Proxy
"#,
        Some("KindsDoNotUnify"),
    );
}

#[test]
fn duplicate_literal() {
    compare(
        "duplicate-literal",
        r#"module Main where
value = { x: 1, x: true }
"#,
        Some("DuplicateLabel"),
    );
}

#[test]
fn duplicate_update() {
    compare(
        "duplicate-update",
        r#"module Main where
value r = r { x = 1, x = true }
"#,
        Some("DuplicateLabel"),
    );
}

#[test]
fn duplicate_pattern() {
    compare(
        "duplicate-pattern",
        r#"module Main where
value { x: a, x: b } = a
"#,
        None,
    );
}

#[test]
fn first_access() {
    compare(
        "first-access",
        r#"module Main where
value :: { x :: Int, x :: Boolean } -> Int
value r = r.x
"#,
        None,
    );
}

#[test]
fn wrong_access() {
    compare(
        "wrong-access",
        r#"module Main where
value :: { x :: Int, x :: Boolean } -> Boolean
value r = r.x
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn nested_flat() {
    compare(
        "nested-flat",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
identity :: Proxy (x :: Int | (x :: Boolean)) -> Proxy (x :: Int, x :: Boolean)
identity p = p
"#,
        None,
    );
}

#[test]
fn symbol_duplicates() {
    compare(
        "symbol-duplicates",
        r#"module Main where
data SProxy :: Row Symbol -> Type
data SProxy r = SProxy
value :: SProxy (x :: "first", x :: "second")
value = SProxy
"#,
        None,
    );
}

#[test]
fn pattern_missing_occurrence() {
    compare(
        "pattern-missing-occurrence",
        r#"module Main where
value { x: first, x: second } = second
main = value { x: 42 }
"#,
        Some("PropertyIsMissing"),
    );
}

#[test]
fn pattern_distinct_occurrence_types() {
    compare(
        "pattern-distinct-occurrence-types",
        r#"module Main where
value :: { x :: Int, x :: Boolean } -> Boolean
value { x: first, x: second } = second
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn pattern_wrong_occurrence_type() {
    compare(
        "pattern-wrong-occurrence-type",
        r#"module Main where
value :: { x :: Int, x :: Boolean } -> Int
value { x: first, x: second } = second
"#,
        None,
    );
}

#[test]
fn coverage_keeps_each_repeated_pattern_occurrence() {
    let source = r#"module Main where
choose :: { x :: Boolean, x :: Boolean } -> Int
choose r = case r of
  { x: true, x: false } -> 1
  { x: true, x: true } -> 42
  _ -> 0
"#;
    if purs_available() {
        let native = purs_sources_output("row-multiplicity-coverage", &[("Main.purs", source)]);
        assert!(native.status.success(), "{native:?}");
        assert!(purs_error_codes(&native).is_empty(), "{native:?}");
    }
    let warnings = psrs_driver::check_program_with_warnings(&[("Main.purs", source)]).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn nub_first() {
    compare(
        "nub-first",
        r#"module Main where
import Prim.Row (class Nub)
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
nub :: forall r n. Nub r n => Proxy r -> Proxy n
nub _ = Proxy
result :: Proxy (x :: Int)
result = nub (Proxy :: Proxy (x :: Int, x :: Boolean))
"#,
        None,
    );
}

#[test]
fn nub_wrong() {
    compare(
        "nub-wrong",
        r#"module Main where
import Prim.Row (class Nub)
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
nub :: forall r n. Nub r n => Proxy r -> Proxy n
nub _ = Proxy
result :: Proxy (x :: Boolean)
result = nub (Proxy :: Proxy (x :: Int, x :: Boolean))
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn list_stable() {
    compare(
        "list-stable",
        r#"module Main where
import Prim.RowList (class RowToList, Cons, Nil)
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
list :: forall r l. RowToList r l => Proxy r -> Proxy l
list _ = Proxy
result :: Proxy (Cons "x" Int (Cons "x" Boolean Nil))
result = list (Proxy :: Proxy (x :: Int, x :: Boolean))
"#,
        None,
    );
}

#[test]
fn union_stable() {
    compare(
        "union-stable",
        r#"module Main where
import Prim.Row (class Union)
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
union :: forall l r u. Union l r u => Proxy l -> Proxy r -> Proxy u
union _ _ = Proxy
result :: Proxy (x :: Int, x :: Boolean, x :: String)
result = union (Proxy :: Proxy (x :: Int, x :: Boolean)) (Proxy :: Proxy (x :: String))
"#,
        None,
    );
}

#[test]
fn open_strip() {
    compare(
        "open-strip",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
remove :: forall r a. Proxy (x :: a | r) -> Proxy r
remove _ = Proxy
strip :: forall r. Proxy (x :: Int, x :: Boolean | r) -> Proxy (x :: Boolean | r)
strip p = remove p
"#,
        None,
    );
}

#[test]
fn rigid_tail() {
    compare(
        "rigid-tail",
        r#"module Main where
data Proxy :: forall k. k -> Type
data Proxy a = Proxy
bad :: forall r. Proxy (x :: Int, x :: Boolean | r) -> Proxy r
bad p = p
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn checked_update_rejects_an_extra_shadowed_occurrence() {
    compare(
        "update-shadow",
        r#"module Main where
change :: { x :: Int, x :: Int, y :: Int } -> { x :: String, x :: Int, y :: Int }
change r = r { x = "ready" }
"#,
        Some("AdditionalProperty"),
    );
}

#[test]
fn checked_update_rejects_a_shadowed_occurrence_at_a_rigid_tail() {
    compare(
        "update-shadow-open",
        r#"module Main where
change :: forall r. { x :: Int, x :: Int | r } -> { x :: String, x :: Int | r }
change r = r { x = "ready" }
"#,
        Some("TypesDoNotUnify"),
    );
}

#[test]
fn an_existing_record_caller_must_supply_every_declared_occurrence() {
    compare(
        "existing-record-caller",
        r#"module Main where
bad :: { x :: Int, x :: Boolean } -> Int
bad record = record.x
main = bad { x: 1 }
"#,
        Some("PropertyIsMissing"),
    );
}
