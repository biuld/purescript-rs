use super::*;

const SOURCE: &str = include_str!("../../tests/fixtures/unreachable_dictionary.purs");

fn trap_body(mut expression: &psrs_thir::Expr) -> (&psrs_thir::Expr, usize) {
    let mut parameters = 0;
    while let psrs_thir::ExprKind::Lambda { body, .. } = &expression.kind {
        parameters += 1;
        expression = body;
    }
    assert!(matches!(expression.kind, psrs_thir::ExprKind::Trap));
    (expression, parameters)
}

#[test]
fn unreachable_instances_preserve_full_polymorphic_dictionary_through_mir() {
    let typed = typecheck_program_sources(&[("Main.purs", SOURCE)])
        .unwrap()
        .remove(0);
    typed.verify().unwrap();
    let instance = typed
        .declarations
        .iter()
        .find(|d| d.name == "neverFoo")
        .unwrap();
    assert!(
        !instance.quantified.is_empty(),
        "the instance head stays polymorphic"
    );
    let symbol = instance.symbol;
    let instance_span = instance.span;
    let (body, parameters) = trap_body(&instance.value);
    assert_eq!(
        parameters, 2,
        "Fail and ordinary context parameters stay aligned"
    );
    assert_eq!(body.span, instance.span);
    let fields = psrs_thir::record_fields(&typed.types, body.ty).unwrap();
    let mut names: Vec<_> = fields.iter().map(|(name, _)| name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["bar", "foo", "poly"]);
    let poly = fields.iter().find(|(name, _)| name == "poly").unwrap().1;
    assert!(matches!(
        typed.types[poly.0 as usize],
        psrs_thir::Type::ForAll { .. }
    ));

    check_unpruned_backend(typed, symbol, parameters, 3, instance_span);
}

fn check_unpruned_backend(
    typed: psrs_thir::Module,
    symbol: psrs_hir::SymbolId,
    parameters: usize,
    fields: usize,
    span: TextRange,
) {
    let mut core = psrs_core::lower_module(typed).unwrap();
    let instance = core
        .declarations
        .iter()
        .find(|d| d.symbol == symbol)
        .unwrap();
    let mut body = &instance.value;
    for _ in 0..parameters {
        let psrs_core::ExprKind::Lambda { body: inner, .. } = &body.kind else {
            panic!("Core must preserve dictionary parameters");
        };
        body = inner;
    }
    assert!(matches!(body.kind, psrs_core::ExprKind::Trap));
    assert_eq!(body.span, span);
    assert_eq!(
        psrs_core::record_row(&core.types, body.ty)
            .and_then(|row| psrs_core::row_fields(&core.types, row))
            .unwrap()
            .0
            .len(),
        fields
    );
    core.entry = Some(
        core.declarations
            .iter()
            .find(|d| d.name == "main")
            .unwrap()
            .symbol,
    );
    core.verify().unwrap();

    // Enter P8 directly so Core dead-code pruning cannot hide the instance.
    let input = psrs_backend::cc::lower_module(core).unwrap();
    assert!(
        input
            .cc
            .functions
            .iter()
            .any(|function| function.symbol == symbol)
    );
    let (mir, mut registry) = psrs_backend::mir::lower_module_with_bindings(
        input.cc.clone(),
        input.externals.clone(),
        psrs_backend::TargetCapabilities::default(),
    )
    .unwrap();
    let function = mir.functions.iter().find(|f| f.symbol == symbol).unwrap();
    assert!(function.blocks.iter().any(|block| matches!(
        block.terminator,
        Some(psrs_backend::mir::Terminator::Trap { span: trap_span }) if trap_span == span
    )));
    // Encode the unoptimized MIR too: the retained dictionary must survive
    // actual target encoding, not merely disappear before an unused main runs.
    let wasm = psrs_backend::wasm::lower_module(&mir, &mut registry).unwrap();
    assert!(
        wasm.functions
            .iter()
            .any(|function| function.symbol == symbol)
    );
    let bytes = psrs_backend::wasm::encode_module(&wasm).unwrap();
    wasmparser::Validator::new_with_features(
        psrs_backend::TargetCapabilities::default().wasm_features(),
    )
    .validate_all(&bytes)
    .unwrap();
    let artifact = psrs_backend::compile_cc(input).unwrap();
    if wasmtime_available().is_some() {
        let output = run_artifact_with_wasmtime(&artifact.wasm);
        assert_eq!(output.status.code(), Some(42), "{output:?}");
    }
}

#[test]
fn imported_unreachable_instances_do_not_trap_a_valid_main() {
    let producer = SOURCE.replace("module Main where", "module Producer where");
    let facade = "module Facade (module P) where\nimport Producer as P\n";
    for dependency in ["Producer", "Facade"] {
        let main =
            format!("module Main where\nimport {dependency} as P\nmain :: Int\nmain = P.main\n");
        let sources = [
            ("Producer.purs", producer.as_str()),
            ("Facade.purs", facade),
            ("Main.purs", main.as_str()),
        ];
        let Some(output) = run_program_with_wasmtime(&sources) else {
            return;
        };
        assert_eq!(output.status.code(), Some(42), "{dependency}: {output:?}");
    }
}

#[test]
fn a_given_fail_delays_the_selected_dictionary_until_the_binding_is_called() {
    let producer = include_str!("../../tests/fixtures/unreachable_dictionary_given.purs");
    let main = "module Main where\nimport Producer as P\nmain = P.main\n";
    let sources = [("Producer.purs", producer), ("Main.purs", main)];
    let Some(output) = run_program_with_wasmtime(&sources) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn an_unreachable_dictionary_keeps_its_unsatisfied_superclass_field() {
    let source = r#"module Main where
import Prim.TypeError
class Super a where
  super :: a -> Int
class Super a <= Foo a where
  foo :: a -> Int
instance neverFoo :: Fail (Text "no Foo") => Foo Int
main :: Int
main = 42
"#;
    let typed = typecheck_program_sources(&[("Main.purs", source)])
        .unwrap()
        .remove(0);
    let instance = typed
        .declarations
        .iter()
        .find(|d| d.name == "neverFoo")
        .unwrap();
    let symbol = instance.symbol;
    let span = instance.span;
    let (body, parameters) = trap_body(&instance.value);
    assert_eq!(parameters, 1);
    let fields = psrs_thir::record_fields(&typed.types, body.ty).unwrap();
    assert_eq!(fields.len(), 2, "the superclass field is not erased");
    assert!(fields.iter().any(|(name, _)| name == "foo"));
    check_unpruned_backend(typed, symbol, parameters, 2, span);
}

#[test]
fn erased_head_variables_survive_a_nonreturning_empty_dictionary() {
    let source = include_str!("../../tests/fixtures/unreachable_dictionary_phantom.purs");
    let typed = typecheck_program_sources(&[("Main.purs", source)])
        .unwrap()
        .remove(0);
    let instance = typed
        .declarations
        .iter()
        .find(|d| d.name == "neverPhantom")
        .unwrap();
    assert!(
        !instance.quantified.is_empty(),
        "the head variable is still bound even without runtime fields"
    );
    let symbol = instance.symbol;
    let span = instance.span;
    let (body, parameters) = trap_body(&instance.value);
    assert_eq!(parameters, 1);
    assert!(
        psrs_thir::record_fields(&typed.types, body.ty)
            .unwrap()
            .is_empty()
    );
    check_unpruned_backend(typed, symbol, parameters, 0, span);
}
