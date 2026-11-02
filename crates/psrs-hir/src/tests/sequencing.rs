use super::*;

fn identity(id: u32) -> Expr {
    let span = TextRange::new(10, 20);
    Expr {
        kind: ExprKind::Lambda {
            binder: LocalBinder {
                id: LocalId(id),
                name: format!("value{id}"),
                span,
            },
            body: Box::new(Expr {
                kind: ExprKind::Local(LocalId(id)),
                span,
            }),
        },
        span,
    }
}

fn module(value: ExprKind) -> Module {
    let mut module = module_with_instances(Vec::new());
    module.types.clear();
    module.declarations.push(Declaration {
        symbol: SymbolId::new(module.id, 0),
        name: "main".into(),
        name_span: TextRange::new(0, 4),
        signature: None,
        value: Expr {
            kind: value,
            span: TextRange::new(5, 100),
        },
        span: TextRange::new(0, 100),
    });
    module
}

fn applicative() -> Ado {
    Ado::Map {
        map: identity(0),
        function: identity(1),
        first: identity(2),
        rest: vec![(identity(3), identity(4))],
    }
}

#[test]
fn every_applicative_operation_and_argument_is_scope_checked_with_its_origin() {
    module(ExprKind::Ado(Box::new(applicative())))
        .verify()
        .unwrap();
    for selected in 0..5 {
        let origin = TextRange::new(30, 31).in_source(psrs_span::SourceId(7));
        let mut index = 0;
        let plan = applicative().map(|mut child| {
            if index == selected {
                child.kind = ExprKind::Local(LocalId(99));
                child.span = origin;
            }
            index += 1;
            child
        });
        let errors = module(ExprKind::Ado(Box::new(plan))).verify().unwrap_err();
        assert!(errors.iter().any(
            |error| error.span == origin && error.message == "local reference is not in scope"
        ));
    }
}

#[test]
fn scoped_sequencing_is_valid_hir_but_not_normalized_hir() {
    let forms = [
        ExprKind::Do {
            function: Box::new(identity(0)),
            value: Box::new(identity(1)),
            continuation: Box::new(identity(2)),
        },
        ExprKind::Ado(Box::new(Ado::Pure {
            pure: identity(0),
            value: identity(1),
        })),
        ExprKind::Ado(Box::new(applicative())),
    ];
    for form in forms {
        let module = module(form);
        module.verify().unwrap();
        assert!(
            module
                .verify_normalized()
                .unwrap_err()
                .iter()
                .any(|error| error.message.contains("survived P4 desugaring"))
        );
    }
}
