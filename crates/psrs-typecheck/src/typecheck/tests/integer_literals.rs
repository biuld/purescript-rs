use super::*;

fn checker() -> Checker {
    Checker::new(
        &module(Vec::new(), false),
        &HashMap::new(),
        TypecheckContext {
            known_types: &[],
            known_values: &[],
            imported_instances: &[],
            module_names: &HashMap::new(),
            checked_kinds: &CheckedKindEnv::default(),
            checked_values: &HashMap::new(),
            checked_instances: &HashMap::new(),
            checked_definitions: &HashMap::new(),
        },
    )
}

#[test]
fn source_integer_survives_to_verified_thir_before_literal_elaboration() {
    for text in [
        "2147483648",
        "0x80000000",
        "999999999999999999999999999999999999",
    ] {
        let mut checker = checker();
        let mut source = integer(text, 30);
        source.span = source.span.in_source(psrs_span::SourceId(7));
        let inferred = checker.infer_expr(&source).unwrap();
        assert_eq!(inferred.ty, InferType::Constructor(TypeConstructor::Int));
        assert_eq!(inferred.span, source.span);
        let InferredExprKind::Integer(value) = &inferred.kind else {
            panic!("expected an exact source integer");
        };
        assert_eq!(value, &psrs_span::IntegerLiteral::parse(text).unwrap());
        assert!(checker.state.errors.is_empty());

        let finalized = checker
            .finalize_expr(inferred, &mut TypeInterner::default(), &HashSet::new())
            .unwrap();
        assert!(
            matches!(&finalized.kind, thir::ExprKind::SourceInteger(value) if value.to_i32().is_none())
        );
        assert!(checker.state.errors.is_empty());
        // The public producer still cannot publish a nonrepresentable literal.
        let errors = typecheck_module(module(
            vec![declaration(0, "main", 19, source.clone())],
            false,
        ))
        .unwrap_err();
        assert_eq!(errors.len(), 1);
        let error = &errors[0];
        assert_eq!(error.kind, TypeCheckErrorKind::IntegerOutOfRange);
        assert_eq!(error.error_code(), Some("IntOutOfRange"));
        assert_eq!(error.span, source.span);
    }
}

#[test]
fn malformed_integer_hir_does_not_become_a_checked_source_value() {
    for text in ["0x", "--1", "1_000", "not-an-integer"] {
        let mut checker = checker();
        let source = integer(text, 30);
        assert!(checker.infer_expr(&source).is_none());
        assert_eq!(checker.state.errors.len(), 1);
        assert_eq!(checker.state.errors[0].kind, TypeCheckErrorKind::InvalidHir);
        assert_eq!(checker.state.errors[0].span, source.span);
    }
}

#[test]
fn incomplete_dictionary_evidence_is_an_error_before_a_producer_can_be_published() {
    let use_span = TextRange::new(20, 30).in_source(psrs_span::SourceId(7));
    let constraint_span = TextRange::new(60, 70).in_source(psrs_span::SourceId(8));
    for has_constraint in [false, true] {
        let mut checker = checker();
        if has_constraint {
            checker.state.wanted.push(WantedConstraint {
                id: 0,
                class_id: hir::TypeId::new(ModuleId(0), 0),
                arguments: Vec::new(),
                dictionary_type: InferType::RowEmpty,
                span: constraint_span,
                report_span: constraint_span,
                givens: Vec::new(),
                solution: None,
                witness: None,
            });
        }
        let expression = InferredExpr {
            kind: InferredExprKind::Method {
                method: "sub".into(),
                wanted: 0,
            },
            ty: InferType::Constructor(TypeConstructor::Int),
            span: use_span,
        };
        assert!(
            checker
                .finalize_expr(expression, &mut TypeInterner::default(), &HashSet::new())
                .is_none()
        );
        assert_eq!(checker.state.errors.len(), 1);
        assert_eq!(checker.state.errors[0].kind, TypeCheckErrorKind::InvalidHir);
        assert_eq!(
            checker.state.errors[0].span,
            if has_constraint {
                constraint_span
            } else {
                use_span
            }
        );
    }
}

#[test]
fn dictionary_abstraction_validates_all_roots_before_mutating_solver_state() {
    let mut checker = checker();
    let span = TextRange::new(20, 30).in_source(psrs_span::SourceId(7));
    checker.state.wanted.push(WantedConstraint {
        id: 0,
        class_id: hir::TypeId::new(ModuleId(0), 0),
        arguments: Vec::new(),
        dictionary_type: InferType::RowEmpty,
        span,
        report_span: span,
        givens: Vec::new(),
        solution: None,
        witness: None,
    });
    let next_local = checker.state.next_dictionary_local;
    assert!(checker.abstract_dictionaries(&[0, 1], span).is_none());
    assert_eq!(checker.state.next_dictionary_local, next_local);
    assert!(checker.state.wanted[0].solution.is_none());
    assert_eq!(checker.state.errors.len(), 1);
    assert_eq!(checker.state.errors[0].kind, TypeCheckErrorKind::InvalidHir);
    assert_eq!(checker.state.errors[0].span, span);
}
