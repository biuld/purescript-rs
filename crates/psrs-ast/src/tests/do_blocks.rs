use super::*;

fn do_expr(statements: Vec<cst::DoStatement>, start: u32, end: u32) -> cst::Expr {
    cst::Expr {
        kind: CstExprKind::Do {
            qualifier: None,
            do_keyword_span: TextRange::new(start, start + 2),
            layout_start_span: TextRange::empty(start + 2),
            statements,
            layout_end_span: TextRange::empty(end),
            in_keyword_span: None,
            result: None,
        },
        span: TextRange::new(start, end),
    }
}

fn lower_do_blocks(statements: Vec<cst::DoStatement>) -> Result<Expr, Vec<LowerError>> {
    lower_block_value(do_expr(statements, 30, 90))
}

fn lower_block_value(value: cst::Expr) -> Result<Expr, Vec<LowerError>> {
    let declaration = value_declaration(
        "main",
        18,
        Vec::new(),
        TextRange::new(24, 25),
        value,
        90,
        None,
    );
    Ok(lower_module(cst_module(declaration))?
        .declarations
        .remove(0)
        .value)
}

#[test]
fn retains_a_do_bind_with_a_normalized_continuation() {
    let statements = vec![
        cst::DoStatement::Bind {
            pattern: pattern_var("x", 40),
            left_arrow_span: TextRange::new(42, 44),
            value: cst_expr(CstExprKind::Name(name("effect", 45)), 45, 51),
        },
        cst::DoStatement::Discard(cst_expr(CstExprKind::Name(name("rest", 55)), 55, 59)),
    ];
    let value = lower_do_blocks(statements).unwrap();
    let ExprKind::Do {
        operation,
        value: argument,
        continuation,
        qualifier,
        ..
    } = &value.kind
    else {
        panic!("expected an explicit do bind, got {:?}", value.kind);
    };
    assert_eq!(*operation, crate::DoOperation::Bind);
    assert!(qualifier.is_none());
    assert!(matches!(&argument.kind, ExprKind::Name(name) if name.text == "effect"));
    let ExprKind::Lambda { binder, body } = &continuation.kind else {
        panic!("expected a continuation lambda");
    };
    assert_eq!(binder.name, "x");
    assert!(matches!(&body.kind, ExprKind::Name(name) if name.text == "rest"));
    assert_eq!(value.span, TextRange::new(30, 90));
}

#[test]
fn retains_a_do_discard_with_an_unused_continuation_parameter() {
    let statements = vec![
        cst::DoStatement::Discard(cst_expr(CstExprKind::Name(name("effect", 40)), 40, 46)),
        cst::DoStatement::Discard(cst_expr(CstExprKind::Name(name("rest", 48)), 48, 52)),
    ];
    let value = lower_do_blocks(statements).unwrap();
    let ExprKind::Do {
        operation,
        continuation,
        ..
    } = &value.kind
    else {
        panic!("expected an explicit do discard");
    };
    assert_eq!(*operation, crate::DoOperation::Discard);
    let ExprKind::Lambda { binder, .. } = &continuation.kind else {
        panic!("expected a wildcard continuation lambda");
    };
    assert!(binder.name.starts_with("$psrs_do_wildcard_"));
}

#[test]
fn a_final_do_value_keeps_its_result_and_origin_without_pure() {
    let statements = vec![cst::DoStatement::Discard(cst_expr(
        CstExprKind::Name(name("result", 40)),
        40,
        46,
    ))];
    let value = lower_do_blocks(statements).unwrap();
    assert!(matches!(&value.kind, ExprKind::Name(name) if name.text == "result"));
    assert_eq!(value.span, TextRange::new(40, 46));
}

#[test]
fn lowers_a_non_variable_do_binder_through_a_case() {
    let constructor = Pattern {
        kind: PatternKind::Constructor {
            name: name("Unit", 40),
            arguments: Vec::new(),
        },
        span: TextRange::new(40, 44),
    };
    let statements = vec![
        cst::DoStatement::Bind {
            pattern: constructor,
            left_arrow_span: TextRange::new(45, 47),
            value: cst_expr(CstExprKind::Name(name("effect", 48)), 48, 54),
        },
        cst::DoStatement::Discard(cst_expr(CstExprKind::Name(name("rest", 56)), 56, 60)),
    ];
    let value = lower_do_blocks(statements).unwrap();
    let ExprKind::Do { continuation, .. } = &value.kind else {
        panic!("expected a do bind");
    };
    let ExprKind::Lambda { binder, body } = &continuation.kind else {
        panic!("expected a continuation lambda");
    };
    assert!(binder.name.starts_with("$psrs_pattern_"));
    let ExprKind::Case {
        scrutinee,
        branches,
    } = &body.kind
    else {
        panic!("expected a case for the non-variable binder");
    };
    assert!(matches!(&scrutinee.kind, ExprKind::Name(name) if name.text == binder.name));
    assert_eq!(branches.len(), 1);
    assert!(matches!(
        &branches[0].pattern.kind,
        crate::PatternKind::Constructor { name, arguments }
            if name.text == "Unit" && arguments.is_empty()
    ));
}

#[test]
fn lowers_a_do_let_to_a_let_around_the_rest() {
    let binding = value_declaration(
        "y",
        40,
        Vec::new(),
        TextRange::new(42, 43),
        cst_expr(CstExprKind::Integer("1".into()), 44, 45),
        45,
        None,
    );
    let statements = vec![
        cst::DoStatement::Let {
            let_keyword_span: TextRange::new(32, 35),
            declarations: vec![binding],
            layout_start_span: TextRange::empty(36),
            layout_end_span: TextRange::empty(45),
        },
        cst::DoStatement::Discard(cst_expr(CstExprKind::Name(name("rest", 48)), 48, 52)),
    ];
    let value = lower_do_blocks(statements).unwrap();
    let ExprKind::Let { declarations, body } = &value.kind else {
        panic!("expected a let around the rest");
    };
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0].name.text, "y");
    assert!(matches!(&body.kind, ExprKind::Name(name) if name.text == "rest"));
}

#[test]
fn rejects_an_empty_do_block() {
    let error = lower_do_blocks(Vec::new()).unwrap_err();
    assert_eq!(error[0].message, "an empty `do` block is not allowed");
    assert!(error[0].code.is_none());
}

#[test]
fn rejects_a_do_block_ending_in_a_bind() {
    let statements = vec![cst::DoStatement::Bind {
        pattern: pattern_var("x", 40),
        left_arrow_span: TextRange::new(42, 44),
        value: cst_expr(CstExprKind::Name(name("effect", 45)), 45, 51),
    }];
    let error = lower_do_blocks(statements).unwrap_err();
    assert_eq!(error[0].code, Some("InvalidDoBind"));
}

#[test]
fn rejects_a_do_block_ending_in_a_let() {
    let binding = value_declaration(
        "y",
        40,
        Vec::new(),
        TextRange::new(42, 43),
        cst_expr(CstExprKind::Integer("1".into()), 44, 45),
        45,
        None,
    );
    let statements = vec![cst::DoStatement::Let {
        let_keyword_span: TextRange::new(32, 35),
        declarations: vec![binding],
        layout_start_span: TextRange::empty(36),
        layout_end_span: TextRange::empty(45),
    }];
    let error = lower_do_blocks(statements).unwrap_err();
    assert_eq!(error[0].code, Some("InvalidDoLet"));
}

#[test]
fn retains_qualified_applicative_arguments_outside_the_result_abstraction() {
    let mut value = do_expr(
        vec![cst::DoStatement::Bind {
            pattern: pattern_var("x", 40),
            left_arrow_span: TextRange::new(42, 44),
            value: cst_expr(CstExprKind::Name(name("outside", 45)), 45, 52),
        }],
        29,
        90,
    );
    let CstExprKind::Do {
        qualifier,
        do_keyword_span,
        result,
        ..
    } = &mut value.kind
    else {
        unreachable!()
    };
    *qualifier = Some(cst::DoQualifier {
        module: name("Q", 27),
        dot_span: TextRange::new(28, 29),
    });
    *do_keyword_span = TextRange::new(29, 32);
    *result = Some(Box::new(cst_expr(CstExprKind::Name(name("x", 80)), 80, 81)));
    value.span.start = 27;
    let value = lower_block_value(value).unwrap();
    let ExprKind::Ado {
        qualifier,
        keyword_span,
        function,
        arguments,
    } = &value.kind
    else {
        panic!("expected an applicative block: {value:?}");
    };
    assert_eq!(qualifier.as_ref().unwrap().text, "Q");
    assert_eq!(*keyword_span, TextRange::new(29, 32));
    assert_eq!(value.span.start, 27);
    assert_eq!(arguments.len(), 1);
    assert!(matches!(&arguments[0].kind, ExprKind::Name(name) if name.text == "outside"));
    let ExprKind::Lambda { binder, body } = &function.kind else {
        panic!("expected result abstraction")
    };
    assert_eq!(binder.name, "x");
    assert!(matches!(&body.kind, ExprKind::Name(name) if name.text == "x"));
}

#[test]
fn a_do_binding_cannot_capture_the_implicit_sequencing_operation_names() {
    for reserved in ["bind", "discard"] {
        let error = lower_do_blocks(vec![
            cst::DoStatement::Bind {
                pattern: pattern_var(reserved, 40),
                left_arrow_span: TextRange::new(50, 52),
                value: cst_expr(CstExprKind::Integer("1".into()), 53, 54),
            },
            cst::DoStatement::Discard(cst_expr(CstExprKind::Integer("42".into()), 60, 62)),
        ])
        .unwrap_err();
        assert_eq!(error[0].code, Some("CannotUseBindWithDo"));
        assert_eq!(
            error[0].span,
            TextRange::new(40, 40 + reserved.len() as u32)
        );
    }
}
