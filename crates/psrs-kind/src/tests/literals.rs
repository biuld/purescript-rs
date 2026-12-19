use super::check;
use crate::{Kind, KindScope, KindState, denote_kind};
use psrs_hir::{BuiltinType, Type, TypeKind, TypeParameter};
use psrs_span::{SourceId, TextRange};

#[test]
fn kind_applications_distinguish_literal_indices() {
    for (sort, same, different) in [("Symbol", "\"foo\"", "\"bar\""), ("Int", "1", "2")] {
        let source = |argument: &str| {
            format!(
                "module Test where\ndata K (s :: {sort}) = K\n\
                 data P (a :: K {same}) = P\n\
                 value :: forall (a :: K {argument}). P a\nvalue = P\n"
            )
        };
        let valid = check(&source(same));
        assert!(valid.is_empty(), "{valid:?}");
        let invalid = check(&source(different));
        assert!(
            invalid.iter().any(|error| error.code == "KindsDoNotUnify"),
            "{invalid:?}"
        );
    }
}

#[test]
fn integer_kind_values_are_mathematical_and_do_not_narrow_to_runtime_int() {
    let mut state = KindState::default();
    let mut scope = KindScope::new(&mut state);
    let mut value = |text: &str| {
        denote_kind(
            &Type {
                kind: TypeKind::Integer(text.into()),
                span: TextRange::new(10, 20),
            },
            &mut scope,
            &crate::CheckedKindEnv::default(),
        )
        .unwrap()
    };
    assert_eq!(value("1"), value("0x1"));
    assert_eq!(value("-0"), value("0"));
    assert_ne!(value("2147483648"), value("2147483649"));
    assert_ne!(value("1"), Kind::Builtin(BuiltinType::Int));
}

#[test]
fn invalid_kind_literals_return_their_original_diagnostic_range() {
    let span = TextRange::new(10, 20).in_source(SourceId(7));
    let mut state = KindState::default();
    let mut scope = KindScope::new(&mut state);
    let error = denote_kind(
        &Type {
            kind: TypeKind::Integer("invalid".into()),
            span,
        },
        &mut scope,
        &crate::CheckedKindEnv::default(),
    )
    .unwrap_err();
    assert_eq!(error.span, span);
    assert_eq!(error.code, "InvalidHir");
}

#[test]
fn failed_quantified_denotation_restores_the_enclosing_name_scope() {
    let span = TextRange::new(10, 20).in_source(SourceId(7));
    let mut state = KindState::default();
    let mut scope = KindScope::new(&mut state);
    scope.bind("k".into(), Kind::Builtin(BuiltinType::Symbol));
    let saved = scope.bindings().clone();
    let expression = Type {
        kind: TypeKind::Forall {
            variables: vec![TypeParameter {
                name: "k".into(),
                name_span: span,
                kind: None,
                visible: false,
            }],
            body: Box::new(Type {
                kind: TypeKind::OperatorChain {
                    operands: Vec::new(),
                    operators: Vec::new(),
                },
                span,
            }),
        },
        span,
    };
    let error =
        denote_kind(&expression, &mut scope, &crate::CheckedKindEnv::default()).unwrap_err();
    assert_eq!(error.code, "UnloweredTypeOperator");
    assert_eq!(error.span, span);
    assert_eq!(scope.bindings(), &saved);
}
