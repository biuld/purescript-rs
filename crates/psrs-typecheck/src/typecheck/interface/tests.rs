use super::*;

fn checker() -> (Checker, hir::Module) {
    let module = hir::Module {
        id: hir::ModuleId(0),
        name: "Provider".into(),
        externals: Vec::new(),
        imports: Vec::new(),
        exports: None,
        declarations: Vec::new(),
        types: Vec::new(),
        instances: Vec::new(),
        fixities: Vec::new(),
        span: TextRange::new(0, 1),
    };
    let checker = Checker::new(
        &module,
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
    );
    (checker, module)
}

#[test]
fn malformed_imports_report_unbound_variables_and_missing_kinds() {
    let kinds = psrs_kind::KindState::default().close_kinds(&[]);
    for ty in [
        ClosedType::Variable(0),
        ClosedType::ForAll {
            binders: vec![ClosedBinder {
                variable: 0,
                visible: false,
                kind: 7,
            }],
            body: Box::new(ClosedType::Variable(0)),
        },
    ] {
        let (mut checker, module) = checker();
        let signature = CheckedValueSignature {
            source_span: module.span,
            name_span: None,
            scheme: ClosedTypeScheme {
                kinds: kinds.clone(),
                ty,
            },
        };
        assert!(
            checker
                .synthesize_checked_use(SymbolId::new(module.id, 0), &signature, module.span)
                .is_none()
        );
        assert!(
            checker
                .state
                .errors
                .iter()
                .all(|error| error.kind == TypeCheckErrorKind::InvalidHir)
        );
        assert!(!checker.state.errors.is_empty());
    }
}

#[test]
fn a_producer_cannot_freeze_an_unknown_or_a_binder_without_its_kind() {
    for missing_kind in [false, true] {
        let (mut checker, mut module) = checker();
        let ty = checker.fresh();
        let InferType::Variable(id) = ty else {
            unreachable!()
        };
        let symbol = SymbolId::new(module.id, 0);
        let source = hir::Declaration {
            symbol,
            name: "value".into(),
            name_span: module.span,
            span: module.span,
            signature: None,
            value: hir::Expr {
                kind: hir::ExprKind::Integer("0".into()),
                span: module.span,
            },
        };
        module.declarations.push(source);
        let mut scheme = Scheme::monomorphic(ty.clone());
        if missing_kind {
            scheme.variables.push(id);
            checker.state.variable_kinds.remove(&id);
        }
        let declaration = InferredDeclaration {
            symbol,
            name: "value".into(),
            name_span: module.span,
            span: module.span,
            scheme,
            value: InferredExpr {
                kind: InferredExprKind::Integer(0.into()),
                ty,
                span: module.span,
            },
        };
        assert!(
            checker
                .freeze_value_interfaces(&module, &[declaration])
                .is_empty()
        );
        assert!(
            checker
                .state
                .errors
                .iter()
                .any(|error| error.kind == TypeCheckErrorKind::InvalidHir)
        );
    }
}

fn instance_source(module: &hir::Module) -> hir::InstanceDeclaration {
    hir::InstanceDeclaration {
        symbol: SymbolId::new(module.id, 1),
        name: "instance".into(),
        name_span: module.span,
        class_id: hir::TypeId::new(module.id, 0),
        chain_id: 0,
        chain_position: 0,
        context: Vec::new(),
        head: hir::Type {
            kind: hir::TypeKind::Wildcard,
            span: module.span,
        },
        members: Vec::new(),
        derivation: None,
        span: module.span,
    }
}

#[test]
fn imported_wildcards_require_a_checked_producer_head() {
    let (mut checker, module) = checker();
    checker.build_instance_environment(&module, &[instance_source(&module)]);
    assert!(checker.env.instances.is_empty());
    assert!(
        checker
            .state
            .errors
            .iter()
            .any(|e| e.kind == TypeCheckErrorKind::InvalidHir
                && e.message().contains("checked producer interface"))
    );
}

#[test]
fn checked_instance_opening_rejects_wrong_class_arity_and_unbound_variables() {
    let kinds = psrs_kind::KindState::default().close_kinds(&[]);
    let class = hir::TypeId::new(hir::ModuleId(0), 0);
    for ty in [
        ClosedType::Constructor(TypeConstructor::User(class)),
        ClosedType::Application(
            Box::new(ClosedType::Constructor(TypeConstructor::User(class))),
            Box::new(ClosedType::Variable(7)),
        ),
        ClosedType::Application(
            Box::new(ClosedType::Constructor(TypeConstructor::User(
                hir::TypeId::new(hir::ModuleId(0), 2),
            ))),
            Box::new(ClosedType::Constructor(TypeConstructor::Int)),
        ),
    ] {
        let (mut checker, module) = checker();
        let signature = CheckedInstanceSignature {
            source_span: module.span,
            scheme: ClosedTypeScheme {
                kinds: kinds.clone(),
                ty,
            },
        };
        assert!(
            checker
                .open_checked_instance(&signature, class, 1)
                .is_none()
        );
        assert!(!checker.state.errors.is_empty());
        assert!(
            checker
                .state
                .errors
                .iter()
                .all(|e| e.kind == TypeCheckErrorKind::InvalidHir)
        );
    }
}

#[test]
fn instance_publication_rejects_a_head_variable_without_its_kind() {
    let (mut checker, mut module) = checker();
    let source = instance_source(&module);
    checker.env.checked_kinds.kinds.insert(
        source.class_id,
        psrs_kind::KindScheme::monomorphic(Kind::Function(
            Box::new(Kind::Builtin(hir::BuiltinType::Type)),
            Box::new(Kind::Builtin(hir::BuiltinType::Constraint)),
        )),
    );
    let variable = checker.fresh();
    let InferType::Variable(id) = variable else {
        unreachable!()
    };
    checker.state.variable_kinds.remove(&id);
    checker.env.instances.push(InstanceInfo {
        symbol: source.symbol,
        class_id: source.class_id,
        chain_id: source.chain_id,
        chain_position: source.chain_position,
        head_arguments: vec![InferType::Variable(id)],
        instance_variables: HashMap::new(),
        context: Vec::new(),
        context_parameters: Vec::new(),
    });
    module.instances.push(source);
    assert!(checker.freeze_instance_interfaces(&module).is_empty());
    assert!(
        checker
            .state
            .errors
            .iter()
            .any(|e| e.kind == TypeCheckErrorKind::InvalidHir)
    );
}

fn check_instance_source(text: &str) -> (TypeCheckOutput, Vec<hir::InstanceDeclaration>) {
    let file = psrs_span::SourceFile::new("Main.purs", text);
    let (tokens, errors) = psrs_syntax::lex(file.text());
    assert!(errors.is_empty());
    let layout = psrs_syntax::add_layout(&file, &tokens);
    let cst = psrs_syntax::parse_module(&layout).unwrap();
    let ast = psrs_ast::lower_module(cst).unwrap();
    let module = psrs_resolve::resolve_module_with_externals(
        ast,
        hir::ModuleId(0),
        &psrs_resolve::bootstrap_externals(),
    )
    .unwrap();
    let (kinds, errors) = psrs_kind::check_program(std::slice::from_ref(&module));
    assert!(errors.is_empty(), "{errors:?}");
    let sources = module.instances.clone();
    let output = typecheck_module_with_checked_kinds_and_module_names_and_warnings(
        module,
        &HashMap::new(),
        None,
        false,
        TypecheckContext {
            known_types: &[],
            known_values: &[],
            imported_instances: &[],
            module_names: &HashMap::new(),
            checked_kinds: &kinds,
            checked_values: &HashMap::new(),
            checked_instances: &HashMap::new(),
            checked_definitions: &HashMap::new(),
        },
    )
    .unwrap();
    (output, sources)
}

#[test]
fn an_empty_class_instance_exports_its_checked_parameter_kind() {
    let text = "module Main where\nclass Evidence (a :: Type)\ninstance evidence :: Evidence a\nmain = 0\n";
    let (output, sources) = check_instance_source(text);
    let source = &sources[0];
    let signature = &output.instances[&source.symbol];
    let (mut consumer, _) = checker();
    let (arguments, _) = consumer
        .open_checked_instance(signature, source.class_id, 1)
        .unwrap();
    let kind = consumer.kind_of_type(&arguments[0], source.span).unwrap();
    assert_eq!(
        consumer.state.kinds.resolve(kind),
        Kind::Builtin(hir::BuiltinType::Type)
    );
}

#[test]
fn checked_instance_context_binders_keep_identity_kind_and_fresh_scopes() {
    let text = "module Main where\nclass Link (a :: Type) (b :: Symbol) | a -> b\nclass Evidence (a :: Type)\ninstance witness :: Link a b => Evidence a\nmain = 0\n";
    let (output, sources) = check_instance_source(text);
    let source = &sources[0];
    let signature = &output.instances[&source.symbol];
    let (mut consumer, _) = checker();
    let mut previous = None;
    for _ in 0..2 {
        let (head, context) = consumer
            .open_checked_instance(signature, source.class_id, 1)
            .unwrap();
        let InferType::Variable(a) = head[0] else {
            panic!("head binder")
        };
        let InferType::Variable(context_a) = context[0].arguments[0] else {
            panic!("context binder")
        };
        let InferType::Variable(b) = context[0].arguments[1] else {
            panic!("context-only binder")
        };
        assert_eq!(a, context_a);
        assert_ne!(a, b);
        if let Some(previous) = previous {
            assert_ne!(a, previous);
        }
        previous = Some(a);
        let kind = consumer
            .kind_of_type(&context[0].arguments[1], source.span)
            .unwrap();
        assert_eq!(
            consumer.state.kinds.resolve(kind),
            Kind::Builtin(hir::BuiltinType::Symbol)
        );
    }
}
