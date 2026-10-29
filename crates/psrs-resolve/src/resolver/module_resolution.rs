use super::names::Resolver;
use super::*;

pub(crate) fn resolve_ast_module(
    module: ast::Module,
    module_id: ModuleId,
    inputs: ModuleInputs,
) -> super::diagnostics::ModuleResolution {
    if is_prim_module(&module.name.text) {
        return super::diagnostics::ModuleResolution {
            module: None,
            warnings: vec![],
            errors: vec![ResolveError::named(
                ResolveErrorKind::CannotDefinePrimModules,
                module.name.text,
                module.name.span,
            )],
        };
    }

    let mut globals = HashMap::new();
    let mut errors = Vec::new();

    for (index, declaration) in module.declarations.iter().enumerate() {
        let symbol = SymbolId::new(module_id, symbol_index(index));
        if globals
            .insert(declaration.name.text.clone(), symbol)
            .is_some()
        {
            errors.push(ResolveError::named(
                ResolveErrorKind::DuplicateDeclaration,
                declaration.name.text.clone(),
                declaration.name.span,
            ));
        }
    }
    // Foreign values share the ordinary value namespace and may be named by a
    // fixity declaration before their signatures are resolved.
    for (index, foreign) in module.foreign_imports.iter().enumerate() {
        if globals
            .insert(foreign.name.text.clone(), foreign_symbol(module_id, index))
            .is_some()
        {
            errors.push(ResolveError::named(
                ResolveErrorKind::DuplicateDeclaration,
                foreign.name.text.clone(),
                foreign.name.span,
            ));
        }
    }

    let mut type_declarations = module.type_declarations;
    let role_declarations: HashMap<String, ast::RoleDeclaration> = module
        .role_declarations
        .into_iter()
        .map(|declaration| (declaration.name.text.clone(), declaration))
        .collect();
    let (plans, type_names, opaque_types, mut next_symbol) = plan_type_declarations(
        module_id,
        &type_declarations,
        module.declarations.len() as u32,
        &mut globals,
        &mut errors,
    );

    let mut external_globals = HashMap::new();
    for external in &inputs.externals {
        // `coerce`, `unsafeCoerce`, and `undefined` are reached through their
        // virtual module interfaces, not as free names, so their bootstrap
        // spellings stay out of the value namespace.
        if matches!(
            &external.kind,
            ExternalKind::Intrinsic(
                hir::Intrinsic::Coerce | hir::Intrinsic::UnsafeCoerce | hir::Intrinsic::Undefined
            )
        ) {
            continue;
        }
        if external_globals
            .insert(external.name.clone(), external.symbol)
            .is_some()
        {
            errors.push(ResolveError::named(
                ResolveErrorKind::DuplicateExternal,
                external.name.clone(),
                module.span,
            ));
        }
    }

    let mut resolver = Resolver::new(
        globals,
        external_globals,
        type_names,
        inputs.externals,
        inputs.imports,
        inputs.export_items,
        errors,
    );
    resolver.install_local_scope(
        module_id,
        &module.name.text,
        &module.declarations,
        &module.foreign_imports,
        &type_declarations,
        &plans,
    );
    let local_fixities =
        resolver.resolve_fixity_declarations(module_id, &module.name.text, &module.fixities);
    resolver.opaque_types.extend(opaque_types);
    resolver.note_imported_opaque_types();

    // A `foreign import` declares an external value whose type and target binding
    // come from source. Resolve its annotation first so expressions can refer
    // to it by name.
    for (index, foreign) in module.foreign_imports.iter().enumerate() {
        let kind = match &foreign.binding {
            None => ExternalKind::Library {
                module: module.name.text.clone(),
            },
            Some(binding) => {
                let Some((interface, function)) = binding
                    .split_once('#')
                    .filter(|(interface, function)| !interface.is_empty() && !function.is_empty())
                else {
                    resolver.errors.push(ResolveError {
                        kind: ResolveErrorKind::InvalidHir,
                        span: foreign.span,
                        message: format!(
                            "`{binding}` is not a `\"<interface>#<function>\"` WIT binding"
                        ),
                    });
                    continue;
                };
                if interface == "psrs:intrinsic" {
                    let Some(intrinsic) = hir::Intrinsic::from_binding(function) else {
                        resolver.errors.push(ResolveError {
                            kind: ResolveErrorKind::InvalidHir,
                            span: foreign.span,
                            message: format!("unknown primitive binding `{function}`"),
                        });
                        continue;
                    };
                    ExternalKind::Primitive(intrinsic)
                } else if interface.starts_with("psrs:runtime-")
                    || interface == "psrs:record-storage"
                {
                    ExternalKind::Runtime {
                        module: interface.into(),
                        function: function.into(),
                    }
                } else {
                    ExternalKind::Wit {
                        interface: interface.into(),
                        function: function.into(),
                    }
                }
            }
        };
        let Some(signature) = resolver.resolve_type(foreign.annotation.clone()) else {
            continue;
        };
        let symbol = foreign_symbol(module_id, index);
        resolver.add_external(
            foreign.name.text.clone(),
            symbol,
            ExternalSymbol {
                source_module: Some(module_id),
                symbol,
                name: foreign.name.text.clone(),
                kind,
                signature: Some(signature),
            },
            foreign.name.span,
        );
    }

    let declarations: Vec<hir::Declaration> = module
        .declarations
        .into_iter()
        .enumerate()
        .filter_map(|(index, declaration)| {
            let declaration_name = declaration.name.text.clone();
            let declaration_span = declaration.span;
            let errors_before_value = resolver.errors.len();
            let Some(value) = resolver.resolve_expr(declaration.value) else {
                if resolver.errors.len() == errors_before_value {
                    resolver.errors.push(ResolveError::resolution_failure(
                        declaration_span,
                        &format!("value declaration `{declaration_name}`"),
                    ));
                }
                return None;
            };
            let errors_before_signature = resolver.errors.len();
            let signature = match declaration.annotation {
                Some(annotation) => match resolver.resolve_type(annotation) {
                    Some(signature) => Some(signature),
                    None => {
                        if resolver.errors.len() == errors_before_signature {
                            resolver.errors.push(ResolveError::resolution_failure(
                                declaration_span,
                                &format!("type signature for `{declaration_name}`"),
                            ));
                        }
                        return None;
                    }
                },
                None => None,
            };
            Some(Declaration {
                symbol: SymbolId::new(module_id, symbol_index(index)),
                name: declaration.name.text,
                name_span: declaration.name.span,
                value,
                signature,
                span: declaration.span,
            })
        })
        .collect();
    let types: Vec<hir::TypeDeclaration> = type_declarations
        .drain(..)
        .zip(plans)
        .filter_map(|(declaration, plan)| {
            let role = role_declarations.get(&declaration.name().text).cloned();
            let mut declaration = resolver.resolve_type_declaration(plan, declaration, role)?;
            // Bind canonical interface exports to the declaration's ordinary
            // resolved identity. Type checking validates the interface contract.
            declaration.compiler_class = hir::compiler_interface(&module.name.text)
                .filter(|interface| {
                    interface.implementation == hir::InterfaceImplementation::Source
                })
                .and_then(|interface| {
                    interface
                        .classes
                        .iter()
                        .find(|(name, _)| *name == declaration.name)
                        .map(|(_, identity)| *identity)
                });
            Some(declaration)
        })
        .collect();
    let mut instance_names = HashSet::new();
    for instance in &module.instances {
        if instance.name.text.is_empty() {
            continue;
        }
        if !instance_names.insert(instance.name.text.clone()) {
            resolver.errors.push(ResolveError::named(
                ResolveErrorKind::DuplicateInstance,
                instance.name.text.clone(),
                instance.name.span,
            ));
        } else if resolver.globals.contains_key(&instance.name.text) {
            resolver.errors.push(ResolveError::named(
                ResolveErrorKind::RedefinedIdentifier,
                instance.name.text.clone(),
                instance.name.span,
            ));
        }
    }
    let mut reserved_instance_names = instance_names.clone();
    let mut generated_instance_index = 0u32;
    let instances: Vec<hir::InstanceDeclaration> = module
        .instances
        .into_iter()
        .filter_map(|instance| {
            let generated_name = if instance.name.text.is_empty() {
                loop {
                    let candidate = format!("$instance${generated_instance_index}");
                    generated_instance_index += 1;
                    if !resolver.globals.contains_key(&candidate)
                        && reserved_instance_names.insert(candidate.clone())
                    {
                        break candidate;
                    }
                }
            } else {
                instance.name.text.clone()
            };
            instances::resolve_instance(
                &mut resolver,
                module_id,
                instance,
                &mut next_symbol,
                &generated_name,
            )
        })
        .collect();
    let local_interface = super::interface::Interface::local(
        module_id,
        &declarations,
        &resolver.externals,
        &types,
        &local_fixities,
    );
    let exports = resolver.build_exports(
        &module.name,
        module_id,
        &local_interface,
        &types,
        &declarations,
        &instances,
    );

    let warnings = resolver.warnings;
    if resolver.errors.is_empty() {
        let resolved = hir::Module {
            id: module_id,
            name: module.name.text,
            externals: resolver.externals,
            imports: resolver.imports,
            exports,
            declarations,
            types,
            instances,
            fixities: local_fixities,
            span: module.span,
        };
        match resolved.verify() {
            Ok(()) => super::diagnostics::ModuleResolution {
                module: Some(resolved),
                errors: vec![],
                warnings,
            },
            Err(invariant_errors) => super::diagnostics::ModuleResolution {
                module: None,
                warnings,
                errors: invariant_errors
                    .into_iter()
                    .map(|error| ResolveError::invalid_hir(error.span, error.message))
                    .collect(),
            },
        }
    } else {
        super::diagnostics::ModuleResolution {
            module: None,
            errors: resolver.errors,
            warnings,
        }
    }
}

fn is_prim_module(name: &str) -> bool {
    name == "Prim" || name.starts_with("Prim.")
}
