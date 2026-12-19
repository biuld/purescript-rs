use super::*;

fn module(types: Vec<Type>, expression_type: TypeId, declaration_type: TypeId) -> Module {
    let span = TextRange::new(2, 8);
    Module {
        id: ModuleId(0),
        name: "Main".into(),
        type_names: vec![],
        externals: vec![],
        external_types: vec![],
        types,
        newtype_ids: vec![],
        ordinary_data_ids: vec![],
        opaque_ids: vec![],
        callable_types: vec![],
        constructors: vec![],
        declarations: vec![Declaration {
            symbol: SymbolId::new(ModuleId(0), 0),
            name: "bottom".into(),
            name_span: span,
            quantified: vec![],
            ty: declaration_type,
            value: Expr {
                kind: ExprKind::Trap,
                ty: expression_type,
                span,
            },
            span,
        }],
        span,
    }
}

#[test]
fn a_trap_preserves_a_full_record_or_lexical_polymorphic_type() {
    let record = module(
        vec![
            Type::Constructor(TypeConstructor::Int),
            Type::RowEmpty,
            Type::RowExtend {
                label: "method".into(),
                ty: TypeId(0),
                tail: TypeId(1),
            },
            Type::Constructor(TypeConstructor::Record),
            Type::Application(TypeId(3), TypeId(2)),
        ],
        TypeId(4),
        TypeId(4),
    );
    record.verify().unwrap();
    let polymorphic = module(
        vec![
            Type::Variable(TypeVariableId(7)),
            Type::ForAll {
                variables: vec![TypeVariableId(7)],
                body: TypeId(0),
            },
        ],
        TypeId(1),
        TypeId(1),
    );
    polymorphic.verify().unwrap();
}

#[test]
fn a_trap_cannot_hide_an_invalid_type_or_unbound_variable() {
    let bad_id = module(
        vec![Type::Constructor(TypeConstructor::Int)],
        TypeId(9),
        TypeId(0),
    );
    assert!(
        bad_id
            .verify()
            .unwrap_err()
            .iter()
            .any(|error| error.message.contains("outside"))
    );
    let unbound = module(
        vec![Type::Variable(TypeVariableId(7))],
        TypeId(0),
        TypeId(0),
    );
    assert!(
        unbound
            .verify()
            .unwrap_err()
            .iter()
            .any(|error| error.message.contains("scope"))
    );
}

#[test]
fn a_trap_must_agree_with_its_checked_context_type() {
    let wrong_context = module(
        vec![
            Type::Constructor(TypeConstructor::Int),
            Type::Constructor(TypeConstructor::Boolean),
        ],
        TypeId(0),
        TypeId(1),
    );
    assert!(wrong_context.verify().is_err());
}
