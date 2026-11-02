use super::*;

#[test]
fn qualified_blocks_retain_the_prefix_dot_keyword_and_whole_expression_range() {
    for (prefix, keyword, body) in [("Q", "do", "42"), ("Nested.Q", "ado", "in 42")] {
        let source = format!("module Main where\nmain = {prefix}.{keyword}\n  {body}\n");
        let module = parse(&source).unwrap();
        let value = plain_value(as_value(&module.declarations[0]));
        let ExprKind::Do {
            qualifier: Some(qualifier),
            do_keyword_span,
            result,
            ..
        } = &value.kind
        else {
            panic!("expected qualified sequencing: {value:?}");
        };
        let slice = |span: psrs_span::TextRange| &source[span.start as usize..span.end as usize];
        assert_eq!(qualifier.module.text, prefix);
        assert_eq!(slice(qualifier.module.span), prefix);
        assert_eq!(slice(qualifier.dot_span), ".");
        assert_eq!(slice(*do_keyword_span), keyword);
        assert_eq!(value.span.start, qualifier.module.span.start);
        assert_eq!(result.is_some(), keyword == "ado");
    }
}

#[test]
fn keyword_projections_do_not_start_sequencing_blocks() {
    for receiver in ["record", "Q.record", "Nested.Q.record"] {
        for keyword in ["do", "ado"] {
            let source = format!("module Main where\nmain = {receiver}.{keyword} 42\n");
            let module = parse(&source).unwrap();
            let value = plain_value(as_value(&module.declarations[0]));
            let ExprKind::Application(function, argument) = &value.kind else {
                panic!("expected projection application: {value:?}");
            };
            let ExprKind::FieldAccess {
                expression, field, ..
            } = &function.kind
            else {
                panic!("keyword must remain a field: {function:?}");
            };
            assert!(matches!(&expression.kind, ExprKind::Name(name) if name.text == receiver));
            assert_eq!(field.text, keyword);
            assert!(matches!(&argument.kind, ExprKind::Integer(value) if value == "42"));
        }
    }
}

#[test]
fn a_projected_keyword_continues_the_expression_across_a_dedent() {
    let module = parse("module Main where\nmain = record.\ndo 42\n").unwrap();
    let value = plain_value(as_value(&module.declarations[0]));
    assert!(matches!(&value.kind, ExprKind::Application(function, _)
        if matches!(&function.kind, ExprKind::FieldAccess { field, .. } if field.text == "do")));
}

#[test]
fn a_module_qualified_keyword_cannot_have_a_gap_after_its_dot() {
    for gap in [" ", "\n  "] {
        assert!(parse(&format!("module Main where\nmain = Q.{gap}do 42\n")).is_err());
    }
    let module = parse("module Main where\nmain = Q .do 42\n").unwrap();
    let value = plain_value(as_value(&module.declarations[0]));
    assert!(matches!(&value.kind, ExprKind::Application(function, _)
        if matches!(&function.kind, ExprKind::FieldAccess { field, .. } if field.text == "do")));
}
