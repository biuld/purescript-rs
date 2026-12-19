use super::*;

const PROXY: &str = "data Proxy :: forall k. k -> Type\ndata Proxy a = Proxy\n";

#[test]
fn row_multiplicity_retains_all_types_in_thir_and_core() {
    let source = format!(
        "module Main where\n{PROXY}value :: Proxy (x :: Int, y :: String, x :: Boolean)\nvalue = Proxy\nmain = 42\n"
    );
    let typed = typecheck_program_sources(&[("Main.purs", &source)])
        .unwrap()
        .remove(0);
    typed.verify().unwrap();
    let value = typed
        .declarations
        .iter()
        .find(|d| d.name == "value")
        .unwrap();
    let psrs_thir::Type::Application(_, mut row) = typed.types[value.ty.0 as usize] else {
        panic!("Proxy must retain its row argument");
    };
    let mut fields = Vec::new();
    while let psrs_thir::Type::RowExtend { label, ty, tail } = &typed.types[row.0 as usize] {
        fields.push((label.as_str(), &typed.types[ty.0 as usize]));
        row = *tail;
    }
    assert_eq!(
        fields.iter().map(|f| f.0).collect::<Vec<_>>(),
        ["x", "x", "y"]
    );
    assert!(matches!(
        fields[0].1,
        psrs_thir::Type::Constructor(psrs_thir::TypeConstructor::Int)
    ));
    assert!(matches!(
        fields[1].1,
        psrs_thir::Type::Constructor(psrs_thir::TypeConstructor::Boolean)
    ));
    let core = psrs_core::lower_module(typed).unwrap();
    core.verify().unwrap();
    let value = core
        .declarations
        .iter()
        .find(|d| d.name == "value")
        .unwrap();
    let psrs_core::Type::Application(_, row) = core.types[value.ty.0 as usize] else {
        panic!("Core must preserve the nominal row argument");
    };
    let (fields, tail) = core.row_fields(row).unwrap();
    assert!(tail.is_none());
    assert_eq!(
        fields.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(),
        ["x", "x", "y"]
    );
    assert!(matches!(
        core.types[fields[0].1.0 as usize],
        psrs_core::Type::Constructor(psrs_core::TypeConstructor::Int)
    ));
    assert!(matches!(
        core.types[fields[1].1.0 as usize],
        psrs_core::Type::Constructor(psrs_core::TypeConstructor::Boolean)
    ));
}

#[test]
fn row_multiplicity_repeated_pattern_reads_the_same_runtime_field() {
    let source = "module Main where\nimport Unsafe.Coerce (unsafeCoerce)\nreadBoth :: { x :: Int, x :: Int, y :: Boolean } -> Int\nreadBoth { x: first, x: second } = if intEq first second then second else 0\nmain = readBoth (unsafeCoerce { x: 42, y: true })\n";
    let Some(output) = run_with_wasmtime(source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn row_multiplicity_imported_alias_keeps_occurrence_order_at_runtime() {
    let producer = format!(
        "module Producer where\n{PROXY}type Twice = (x :: Int, x :: Boolean)\nremove :: forall r a. Proxy (x :: a | r) -> Proxy r\nremove _ = Proxy\nvalue :: Proxy Twice\nvalue = Proxy\ninspect :: Proxy Boolean -> Int\ninspect _ = 42\n"
    );
    let main = "module Main where\nimport Producer as P\nextract :: forall a r. P.Proxy (x :: a | r) -> P.Proxy a\nextract _ = P.Proxy\nmain = P.inspect (extract (P.remove P.value))\n";
    let Some(output) =
        run_program_with_wasmtime(&[("Producer.purs", &producer), ("Main.purs", main)])
    else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn row_multiplicity_full_record_types_survive_core_lowering() {
    let source =
        "module Main where\nfirst :: { x :: Int, x :: Boolean } -> Int\nfirst r = r.x\nmain = 42\n";
    let typed = typecheck_program_sources(&[("Main.purs", source)])
        .unwrap()
        .remove(0);
    let core = psrs_core::lower_module(typed).unwrap();
    core.verify().unwrap();
    let first = core
        .declarations
        .iter()
        .find(|d| d.name == "first")
        .unwrap();
    let (parameter, _) = psrs_core::arrow_parts(&core.types, first.ty).unwrap();
    let fields = core.record_fields(parameter).unwrap();
    assert_eq!(fields.len(), 2);
    assert_eq!(core.record_field(parameter, "x"), Some(fields[0].1));
    assert_eq!(
        core.record_projection_fields(parameter).unwrap(),
        vec![fields[0].clone()]
    );
}

#[test]
fn row_multiplicity_repeated_refutable_patterns_all_run() {
    let source = r#"module Main where
import Unsafe.Coerce (unsafeCoerce)
choose :: { x :: Boolean, x :: Boolean } -> Int
choose r = case r of
  { x: true, x: false } -> 1
  { x: true, x: true } -> 42
  _ -> 0
main = choose (unsafeCoerce { x: true })
"#;
    let Some(output) = run_with_wasmtime(source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn row_multiplicity_type_changing_update_preserves_source_and_other_fields() {
    let source = r#"module Main where
import Unsafe.Coerce (unsafeCoerce)
original :: { x :: Int, x :: Int, y :: Int }
original = unsafeCoerce { x: 42, y: 7 }
change r = r { x = "ready" }
main = case (change original).x of
  "ready" -> if intEq (change original).y 7 then original.x else 0
  _ -> 0
"#;
    let open = source.replace(
        "change r =",
        "change :: forall r. { x :: Int | r } -> { x :: String | r }\nchange r =",
    );
    let ordinary = source
        .replace("x :: Int, x :: Int", "x :: Int")
        .replace("x :: String, x :: Int", "x :: String");
    for (name, source) in [
        ("closed repeated", source),
        ("open repeated", open.as_str()),
        ("ordinary", ordinary.as_str()),
    ] {
        let Some(output) = run_with_wasmtime(source) else {
            return;
        };
        assert_eq!(output.status.code(), Some(42), "{name}: {output:?}");
    }
}
