use super::*;
use psrs_hir::ExprKind;

#[test]
fn bootstrap_identifier_backticks_and_remainder_keep_their_own_fixities() {
    let source = "module Main where\nleft x _ = x\ninfixr 9 left as +++\nmain :: Int\nmain = (1 `intAdd` 2 +++ 99) % 7\n";
    let modules = resolve_program_sources(&[("Main.purs", source)]).unwrap();
    let main = modules[0]
        .declarations
        .iter()
        .find(|declaration| declaration.name == "main")
        .unwrap();
    let ExprKind::OperatorChain {
        operands,
        operators,
    } = &main.value.kind
    else {
        panic!("the outer remainder must retain its operator record");
    };
    assert!(
        matches!(operators[0].function.kind, ExprKind::Global(symbol) if symbol == psrs_hir::Intrinsic::IntRem.symbol())
    );
    assert_eq!(operators[0].precedence, 5);
    let ExprKind::OperatorChain { operators, .. } = &operands[0].kind else {
        panic!("the grouped operand must retain the inner operator chain");
    };
    assert!(
        matches!(operators[0].function.kind, ExprKind::Global(symbol) if symbol == psrs_hir::Intrinsic::IntAdd.symbol())
    );
    assert_eq!(operators[0].precedence, 10);
    assert_eq!(operators[1].precedence, 9);
    assert_eq!(operators[1].associativity, psrs_hir::Associativity::Right);
    let Some(output) = run_with_wasmtime(source) else {
        return;
    };
    assert_eq!(output.status.code(), Some(3), "{output:?}");
}
