use super::*;
use psrs_core::{ExternalType, Type, TypeConstructor, TypeId};
use psrs_hir::{ExternalSymbol, Intrinsic, ModuleId, SymbolId};
use psrs_span::TextRange;

fn fixture(types: &[TypeId]) -> Module {
    let span = TextRange::new(0, 1);
    let externals = types
        .iter()
        .enumerate()
        .map(|(index, _)| ExternalSymbol {
            source_module: None,
            symbol: SymbolId::new(ModuleId::INTRINSICS, 200 + index as u32),
            name: format!("convert{index}"),
            kind: ExternalKind::Primitive(Intrinsic::IntToNumber),
            signature: None,
        })
        .collect::<Vec<_>>();
    let external_types = externals
        .iter()
        .zip(types)
        .map(|(external, ty)| ExternalType {
            symbol: external.symbol,
            source_module: ModuleId(7),
            ty: *ty,
        })
        .collect();
    Module {
        id: ModuleId(7),
        name: "Bindings".into(),
        externals,
        external_types,
        types: vec![
            Type::Constructor(TypeConstructor::Int),
            Type::Constructor(TypeConstructor::Number),
            Type::Constructor(TypeConstructor::Function),
            Type::Application(TypeId(2), TypeId(0)),
            Type::Application(TypeId(3), TypeId(1)),
            Type::Application(TypeId(3), TypeId(0)),
        ],
        newtype_ids: Vec::new(),
        ordinary_data_ids: Vec::new(),
        opaque_ids: Vec::new(),
        callable_types: Vec::new(),
        sources: Default::default(),
        constructors: Vec::new(),
        declarations: Vec::new(),
        type_names: Vec::new(),
        entry: None,
        span,
    }
}

#[test]
fn primitive_linking_does_not_publish_an_earlier_binding_when_a_later_one_fails() {
    let mut module = fixture(&[TypeId(4), TypeId(5)]);
    let before = module.clone();
    let errors = lower(&mut module, None).expect_err("second source signature is wrong");
    assert_eq!(module, before);
    assert!(errors.iter().all(|error| error.module == Some(ModuleId(7))));
}

#[test]
fn primitive_linking_rejects_cyclic_checked_input_before_traversing_arrows() {
    let mut module = fixture(&[TypeId(4)]);
    module.types[4] = Type::Application(TypeId(3), TypeId(4));
    let before = module.clone();
    let errors = lower(&mut module, None).expect_err("cyclic source scheme is invalid IR");
    assert_eq!(module, before);
    assert!(
        errors
            .iter()
            .any(|error| error.kind == crate::BackendErrorKind::InvalidCompilerIr)
    );
}

#[test]
fn primitive_linking_transfers_checked_identity_to_a_verified_function() {
    let mut module = fixture(&[TypeId(4)]);
    let symbol = module.externals[0].symbol;
    lower(&mut module, None).unwrap();
    assert!(module.externals.is_empty());
    assert!(module.external_types.is_empty());
    assert_eq!(module.declarations[0].symbol, symbol);
    assert_eq!(module.declarations[0].ty, TypeId(4));
    module.verify().unwrap();
}

#[test]
fn primitive_linking_keeps_saturated_nested_calls_free_of_wrapper_closures() {
    use psrs_core::{Declaration, Expr, ExprKind};
    let mut module = fixture(&[TypeId(4)]);
    let span = module.span;
    let expr = |kind, ty| Expr { kind, ty, span };
    let binary_type = TypeId(module.types.len() as u32);
    module.types.push(Type::Application(TypeId(3), TypeId(5)));
    let add = SymbolId::new(ModuleId::INTRINSICS, 201);
    module.externals.push(ExternalSymbol {
        source_module: None,
        symbol: add,
        name: "add".into(),
        kind: ExternalKind::Primitive(Intrinsic::IntAdd),
        signature: None,
    });
    module.external_types.push(ExternalType {
        symbol: add,
        source_module: module.id,
        ty: binary_type,
    });
    let sum = expr(
        ExprKind::Application(
            Box::new(expr(
                ExprKind::Application(
                    Box::new(expr(ExprKind::Global(add), binary_type)),
                    Box::new(expr(ExprKind::Integer(40), TypeId(0))),
                ),
                TypeId(5),
            )),
            Box::new(expr(ExprKind::Integer(2), TypeId(0))),
        ),
        TypeId(0),
    );
    module.declarations.push(Declaration {
        symbol: SymbolId::new(module.id, 0),
        name: "main".into(),
        name_span: span,
        quantified: Vec::new(),
        ty: TypeId(1),
        value: expr(
            ExprKind::Application(
                Box::new(expr(
                    ExprKind::Global(module.externals[0].symbol),
                    TypeId(4),
                )),
                Box::new(sum),
            ),
            TypeId(1),
        ),
        span,
    });
    lower(&mut module, None).unwrap();
    let ExprKind::IntrinsicCall {
        intrinsic,
        arguments,
    } = &module.declarations[0].value.kind
    else {
        panic!("saturated conversion must not allocate a wrapper closure");
    };
    assert_eq!(*intrinsic, Intrinsic::IntToNumber);
    assert!(matches!(
        &arguments[0].kind,
        ExprKind::IntrinsicCall { intrinsic: Intrinsic::IntAdd, arguments }
        if matches!(arguments.as_slice(), [Expr { kind: ExprKind::Integer(40), .. }, Expr { kind: ExprKind::Integer(2), .. }])
    ));
    // The bare callable declaration still supports first-class use.
    assert!(matches!(
        module.declarations[1].value.kind,
        ExprKind::Lambda { .. }
    ));
    module.verify().unwrap();
}
