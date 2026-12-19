use super::*;

fn polymorphic_proxy_binders(checker: &mut Checker) -> (u32, u32, Kind) {
    let proxy = TypeId::new(ModuleId(9), 0);
    checker.env.checked_kinds.kinds.insert(
        proxy,
        psrs_kind::KindScheme {
            variables: vec![77],
            binders: vec![psrs_kind::KindBinder {
                variable: 77,
                kind: psrs_kind::type_kind(),
            }],
            kind: Kind::Function(
                Box::new(Kind::Variable(77)),
                Box::new(psrs_kind::type_kind()),
            ),
        },
    );
    let kind = checker.fresh_kind();
    let InferType::Variable(outer) = checker.fresh() else {
        unreachable!()
    };
    let InferType::Variable(inner) = checker.fresh() else {
        unreachable!()
    };
    checker.record_variable_kind(outer, kind.clone());
    checker.record_variable_kind(inner, kind.clone());
    (outer, inner, kind)
}

fn proxy_at(variable: u32) -> InferType {
    InferType::Application(
        Box::new(InferType::Constructor(TypeConstructor::User(TypeId::new(
            ModuleId(9),
            0,
        )))),
        Box::new(InferType::Variable(variable)),
    )
}

#[test]
fn alpha_freshening_preserves_a_free_kind_from_its_enclosing_context() {
    let mut checker = checker();
    let (_, inner, kind) = polymorphic_proxy_binders(&mut checker);
    let input = InferType::ForAll {
        variables: vec![inner],
        visible: vec![false],
        body: Box::new(proxy_at(inner)),
    };
    let InferType::ForAll { variables, .. } = checker.freshen_foralls(&input) else {
        panic!()
    };
    assert_eq!(checker.recorded_kind(variables[0]), Some(kind));
}

#[test]
fn scheme_instantiation_preserves_kind_sharing_with_structural_foralls() {
    for aliases in [false, true] {
        let mut checker = checker();
        let (outer, inner, kind) = polymorphic_proxy_binders(&mut checker);
        if aliases {
            let alias = checker.fresh_kind();
            checker
                .state
                .kinds
                .unify(alias.clone(), kind.clone(), psrs_span::TextRange::new(0, 1))
                .unwrap();
            checker.record_variable_kind(inner, alias);
        }
        let scheme = super::super::super::Scheme {
            variables: vec![outer],
            visible: vec![false],
            variable_kinds: HashMap::from([(outer, kind.clone())]),
            constraints: vec![],
            ty: super::super::super::arrow(
                proxy_at(outer),
                InferType::ForAll {
                    variables: vec![inner],
                    visible: vec![false],
                    body: Box::new(proxy_at(inner)),
                },
            ),
        };
        let (_, result) = checker.instantiate_use(&scheme);
        let InferType::Application(function, result) = result else {
            panic!()
        };
        let InferType::Application(_, parameter) = *function else {
            panic!()
        };
        let InferType::Application(_, index) = *parameter else {
            panic!()
        };
        let InferType::Variable(fresh_outer) = *index else {
            panic!()
        };
        let InferType::ForAll { variables, .. } = *result else {
            panic!()
        };
        let fresh_kind = checker.recorded_kind(fresh_outer).unwrap();
        assert_ne!(fresh_kind, kind, "the scheme's generalized kind is per use");
        assert_eq!(
            checker.recorded_kind(variables[0]),
            Some(fresh_kind),
            "the structural binder must share this use's kind, not the producer's old cell"
        );
        let span = psrs_span::TextRange::new(4, 18);
        assert!(checker.bind_type_variable(fresh_outer, int(), span));
        let opened = checker.open_type_variables(variables.iter().copied());
        let InferType::Variable(fresh_inner) = opened[&variables[0]] else {
            panic!()
        };
        assert!(!checker.bind_type_variable(
            fresh_inner,
            InferType::TypeLevelString("symbol".into()),
            span
        ));
        assert!(checker.state.errors.iter().any(|error| {
            error.kind.error_code() == Some("KindsDoNotUnify") && error.span == span
        }));
    }
}

#[test]
fn visible_and_invisible_scheme_binders_share_the_same_kind_instantiation() {
    let mut checker = checker();
    let (first, second, kind) = polymorphic_proxy_binders(&mut checker);
    let scheme = super::super::super::Scheme {
        variables: vec![first, second],
        visible: vec![false, true],
        variable_kinds: HashMap::from([(first, kind.clone()), (second, kind.clone())]),
        constraints: vec![],
        ty: super::super::super::arrow(proxy_at(first), proxy_at(second)),
    };
    let (_, result) = checker.instantiate_use(&scheme);
    let InferType::ForAll {
        variables, body, ..
    } = result
    else {
        panic!()
    };
    let InferType::Application(function, _) = *body else {
        panic!()
    };
    let InferType::Application(_, argument) = *function else {
        panic!()
    };
    let InferType::Application(_, first) = *argument else {
        panic!()
    };
    let InferType::Variable(first) = *first else {
        panic!()
    };
    let first_kind = checker.recorded_kind(first).unwrap();
    assert_ne!(first_kind, kind);
    assert_eq!(checker.recorded_kind(variables[0]), Some(first_kind));
}

#[test]
fn constraints_and_body_share_the_kind_map_in_both_scheme_operations() {
    for synthesis in [false, true] {
        let mut checker = checker();
        let (outer, inner, kind) = polymorphic_proxy_binders(&mut checker);
        let span = psrs_span::TextRange::new(4, 18);
        let scheme = super::super::super::Scheme {
            variables: vec![outer],
            visible: vec![false],
            variable_kinds: HashMap::from([(outer, kind.clone())]),
            constraints: vec![super::super::super::ClassConstraint {
                class_id: TypeId::new(ModuleId(9), 1),
                span,
                arguments: vec![InferType::ForAll {
                    variables: vec![inner],
                    visible: vec![false],
                    body: Box::new(proxy_at(inner)),
                }],
            }],
            ty: proxy_at(outer),
        };
        let (constraints, ty) = if synthesis {
            let ty = checker.synthesize_scheme_type(&scheme);
            let InferType::ForAll { body, .. } = ty else {
                panic!()
            };
            let InferType::Constrained { constraints, body } = *body else {
                panic!()
            };
            (constraints, *body)
        } else {
            checker.instantiate_use(&scheme)
        };
        assert_eq!(constraints[0].span, span);
        let InferType::Application(_, outer) = ty else {
            panic!()
        };
        let InferType::Variable(outer) = *outer else {
            panic!()
        };
        let InferType::ForAll { variables, .. } = &constraints[0].arguments[0] else {
            panic!()
        };
        let first = checker.recorded_kind(outer).unwrap();
        assert_ne!(first, kind);
        assert_eq!(checker.recorded_kind(variables[0]), Some(first));
    }
}

#[test]
fn opening_a_structural_quantifier_keeps_its_free_kind_in_context() {
    let mut checker = checker();
    let (_, inner, kind) = polymorphic_proxy_binders(&mut checker);
    let opened = checker.open_type_variables([inner]);
    let InferType::Variable(fresh) = opened[&inner] else {
        panic!()
    };
    assert_eq!(checker.recorded_kind(fresh), Some(kind));
}
