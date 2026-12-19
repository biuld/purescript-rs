use super::*;

#[path = "../../tests/support/applied_backtick.rs"]
mod cases;

#[test]
fn applied_backtick_accepted_cases_execute_with_native_values() {
    for case in cases::CASES
        .iter()
        .filter(|case| case.expected_error.is_none())
    {
        let Some(output) = run_with_wasmtime(case.source) else {
            return;
        };
        assert_eq!(output.status.code(), Some(42), "{}: {output:?}", case.name);
        eprintln!("executed {}: exit42", case.name);
    }
}

#[test]
fn applied_backtick_imported_function_and_facade_execute() {
    let sources = [
        ("Producer.purs", cases::PRODUCER),
        ("Facade.purs", cases::FACADE),
        ("Main.purs", cases::IMPORTED),
    ];
    let Some(output) = run_program_with_wasmtime(&sources) else {
        return;
    };
    assert_eq!(output.status.code(), Some(42), "{output:?}");
}

#[test]
fn applied_backtick_ast_hir_and_normalization_keep_the_function_and_operands() {
    let source = "module Main where\nf answer left right = answer\nmain = 1 `f 42` 2\n";
    let open = source.find('`').unwrap() as u32;
    let close = source.rfind('`').unwrap() as u32;
    let ast = lower_source_to_ast("Main.purs", source).unwrap();
    let main = ast
        .declarations
        .iter()
        .find(|d| d.name.text == "main")
        .unwrap();
    let psrs_ast::ExprKind::OperatorChain {
        operands,
        operators,
    } = &main.value.kind
    else {
        panic!("AST must retain the source chain");
    };
    assert_eq!(operands.len(), 2);
    let psrs_ast::ValueOperator::Backtick { function, span } = &operators[0] else {
        panic!("AST must retain a backtick function");
    };
    assert_eq!(*span, TextRange::new(open, close + 1));
    assert_eq!(function.span, TextRange::new(open + 1, close));
    assert!(matches!(function.kind, psrs_ast::ExprKind::Application(..)));

    let hir = resolve_program_sources(&[("Main.purs", source)])
        .unwrap()
        .remove(0);
    hir.verify().unwrap();
    let main = hir.declarations.iter().find(|d| d.name == "main").unwrap();
    let psrs_hir::ExprKind::OperatorChain { operators, .. } = &main.value.kind else {
        panic!("P3 must retain the resolved function");
    };
    assert_eq!(operators[0].operator_span, TextRange::new(open, close + 1));
    assert!(matches!(
        operators[0].function.kind,
        psrs_hir::ExprKind::Application(..)
    ));
    let normalized = psrs_desugar::desugar_module(hir).unwrap();
    normalized.verify_normalized().unwrap();
    let main = normalized
        .declarations
        .iter()
        .find(|d| d.name == "main")
        .unwrap();
    let psrs_hir::ExprKind::Application(partial, right) = &main.value.kind else {
        panic!("right operand must be the last argument");
    };
    assert!(matches!(&right.kind, psrs_hir::ExprKind::Integer(text) if text == "2"));
    let psrs_hir::ExprKind::Application(function, left) = &partial.kind else {
        panic!("left operand must be the first argument");
    };
    assert!(matches!(&left.kind, psrs_hir::ExprKind::Integer(text) if text == "1"));
    let psrs_hir::ExprKind::Application(_, argument) = &function.kind else {
        panic!("the function's own application must survive");
    };
    assert!(matches!(&argument.kind, psrs_hir::ExprKind::Integer(text) if text == "42"));
}

#[test]
fn applied_backtick_hir_verifier_checks_the_function_scope() {
    let source = "module Main where\nf a b c = a\nmain = 1 `f 42` 2\n";
    let mut hir = resolve_program_sources(&[("Main.purs", source)])
        .unwrap()
        .remove(0);
    let main = hir
        .declarations
        .iter_mut()
        .find(|d| d.name == "main")
        .unwrap();
    let psrs_hir::ExprKind::OperatorChain { operators, .. } = &mut main.value.kind else {
        panic!("expected a chain");
    };
    operators[0].function.kind = psrs_hir::ExprKind::Local(psrs_hir::LocalId(u32::MAX));
    assert!(
        hir.verify()
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("local"))
    );
}
