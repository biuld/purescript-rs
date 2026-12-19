use super::*;
use crate::{Binder, Binding, Declaration, Module, Type, TypeConstructor, TypeId};
use psrs_hir::{ExternalKind, ExternalSymbol, ModuleId};
use psrs_span::{IntegerLiteral, SourceId, TextRange};

const INT: TypeId = TypeId(0);
const BOOL: TypeId = TypeId(1);
const FUNCTION: TypeId = TypeId(4);

fn expression(kind: ExprKind, ty: TypeId) -> Expr {
    Expr {
        kind,
        ty,
        span: TextRange::new(20, 30).in_source(SourceId(3)),
    }
}

fn integer(text: &str) -> Expr {
    expression(
        ExprKind::SourceInteger(IntegerLiteral::parse(text).unwrap()),
        INT,
    )
}

fn binding(id: u32, value: Expr) -> Binding {
    Binding {
        binder: Binder {
            id: LocalId(id),
            name: format!("value{id}"),
            ty: value.ty,
            span: value.span,
        },
        quantified: Vec::new(),
        span: value.span,
        value,
    }
}

fn module(value: Expr) -> Module {
    Module {
        id: ModuleId(0),
        name: "Main".into(),
        external_types: Vec::new(),
        externals: [
            Intrinsic::IntNeg,
            Intrinsic::IntSub,
            Intrinsic::IntQuot,
            Intrinsic::Undefined,
        ]
        .into_iter()
        .map(|intrinsic| ExternalSymbol {
            symbol: intrinsic.symbol(),
            source_module: None,
            name: intrinsic.descriptor().name.into(),
            kind: ExternalKind::Intrinsic(intrinsic),
            signature: None,
        })
        .collect(),
        types: vec![
            Type::Constructor(TypeConstructor::Int),
            Type::Constructor(TypeConstructor::Boolean),
            Type::Constructor(TypeConstructor::Function),
            Type::Application(TypeId(2), INT),
            Type::Application(TypeId(3), INT),
        ],
        newtype_ids: Vec::new(),
        ordinary_data_ids: Vec::new(),
        opaque_ids: Vec::new(),
        callable_types: Vec::new(),
        constructors: Vec::new(),
        type_names: Vec::new(),
        declarations: vec![Declaration {
            symbol: SymbolId::new(ModuleId(0), 0),
            name: "main".into(),
            name_span: value.span,
            quantified: Vec::new(),
            ty: value.ty,
            span: value.span,
            value,
        }],
        span: TextRange::new(0, 100),
    }
}

#[test]
fn checks_dead_branch_types_before_discarding_its_range_obligation() {
    let mut wrong = integer("2147483648");
    wrong.ty = BOOL;
    let source = module(expression(
        ExprKind::If {
            condition: Box::new(expression(ExprKind::Boolean(true), BOOL)),
            then_branch: Box::new(integer("42")),
            else_branch: Box::new(wrong),
        },
        INT,
    ));
    let errors = elaborate(source, &HashMap::new()).unwrap_err();
    assert!(!errors.is_empty());
    assert!(errors.iter().all(|error| !error.out_of_range));
}

#[test]
fn range_errors_remain_on_the_live_branch_with_the_original_origin() {
    for condition in [true, false] {
        let wide = integer("2147483648");
        let origin = wide.span;
        let source = module(expression(
            ExprKind::If {
                condition: Box::new(expression(ExprKind::Boolean(condition), BOOL)),
                then_branch: Box::new(integer("42")),
                else_branch: Box::new(wide),
            },
            INT,
        ));
        if condition {
            elaborate(source, &HashMap::new()).unwrap();
        } else {
            let errors = elaborate(source, &HashMap::new()).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert!(errors[0].out_of_range);
            assert_eq!(errors[0].span, origin);
        }
    }
}

#[test]
fn local_literal_dependencies_disappear_only_after_the_sign_use_is_discharged() {
    let source = module(expression(
        ExprKind::Let {
            bindings: vec![
                binding(0, integer("2147483648")),
                binding(1, expression(ExprKind::Local(LocalId(0)), INT)),
            ],
            body: Box::new(expression(
                ExprKind::Application(
                    Box::new(expression(
                        ExprKind::Global(Intrinsic::IntNeg.symbol()),
                        FUNCTION,
                    )),
                    Box::new(expression(ExprKind::Local(LocalId(1)), INT)),
                ),
                INT,
            )),
        },
        INT,
    ));
    let normalized = elaborate(source, &HashMap::new()).unwrap();
    let ExprKind::Let { bindings, body } = &normalized.declarations[0].value.kind else {
        panic!("expected let");
    };
    assert!(bindings.is_empty());
    assert_eq!(body.kind, ExprKind::Integer(i32::MIN));
}

#[test]
fn a_runtime_closure_keeps_the_range_obligation_of_a_captured_literal() {
    let source = module(expression(
        ExprKind::Let {
            bindings: vec![binding(0, integer("2147483648"))],
            body: Box::new(expression(
                ExprKind::Lambda {
                    binder: binding(1, integer("0")).binder,
                    body: Box::new(expression(ExprKind::Local(LocalId(0)), INT)),
                },
                FUNCTION,
            )),
        },
        FUNCTION,
    ));
    let errors = elaborate(source, &HashMap::new()).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].out_of_range);
}
