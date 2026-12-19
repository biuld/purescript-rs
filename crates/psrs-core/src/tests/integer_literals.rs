use super::*;

#[test]
fn every_core_lowering_entry_rejects_pending_source_integers() {
    for source in ["42", "2147483648"] {
        let span = TextRange::new(20, 30).in_source(psrs_span::SourceId(3));
        let value = psrs_thir::Expr {
            kind: psrs_thir::ExprKind::SourceInteger(
                psrs_span::IntegerLiteral::parse(source).unwrap(),
            ),
            ty: psrs_thir::TypeId(0),
            span,
        };
        let module = psrs_thir::Module {
            id: ModuleId(0),
            name: "Main".into(),
            externals: Vec::new(),
            external_types: Vec::new(),
            types: vec![psrs_thir::Type::Constructor(
                psrs_thir::TypeConstructor::Int,
            )],
            newtype_ids: Vec::new(),
            ordinary_data_ids: Vec::new(),
            opaque_ids: Vec::new(),
            callable_types: Vec::new(),
            constructors: Vec::new(),
            type_names: Vec::new(),
            declarations: vec![psrs_thir::Declaration {
                symbol: SymbolId::new(ModuleId(0), 0),
                name: "main".into(),
                name_span: span,
                quantified: Vec::new(),
                ty: value.ty,
                value,
                span,
            }],
            span,
        };
        module.verify().unwrap();
        for lower in [lower_module, lower_module_unverified] {
            let errors = lower(module.clone()).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].span, span);
            assert_eq!(
                errors[0].message,
                "source integer literal reached Core before literal elaboration"
            );
        }
    }
}
