use super::*;

#[test]
fn backtick_syntax_retains_both_delimiters_and_the_applied_expression() {
    let source = "module Main where\nmain = 1 `f 42` 2\n";
    let module = parse(source).unwrap();
    let ExprKind::Backtick {
        left,
        open_backtick_span,
        function,
        close_backtick_span,
        right,
    } = &plain_value(as_value(&module.declarations[0])).kind
    else {
        panic!("expected concrete backtick syntax");
    };
    let open = source.find('`').unwrap() as u32;
    let close = source.rfind('`').unwrap() as u32;
    assert_eq!(
        *open_backtick_span,
        psrs_span::TextRange::new(open, open + 1)
    );
    assert_eq!(
        *close_backtick_span,
        psrs_span::TextRange::new(close, close + 1)
    );
    assert_eq!(function.span, psrs_span::TextRange::new(open + 1, close));
    assert!(matches!(function.kind, ExprKind::Application(..)));
    assert!(matches!(&left.kind, ExprKind::Integer(value) if value == "1"));
    assert!(matches!(&right.kind, ExprKind::Integer(value) if value == "2"));
}
