use super::*;

pub(super) fn build_import(
    module_index: usize,
    import: &ast::Import,
    target: ModuleId,
    interface: Option<&Interface>,
    errors: &mut Vec<ProgramError>,
) -> hir::Import {
    let mut symbols = Vec::new();
    let mut types = Vec::new();
    if let Some(interface) = interface {
        match &import.list {
            None => {
                for (name, symbol) in &interface.values {
                    symbols.push(imported(symbol, name, name, import.span));
                }
                for (key, reference) in &interface.types {
                    types.push(whole_type(reference, key, import.span, interface));
                }
            }
            Some(list) if list.hiding => {
                let (hidden_values, hidden_types) =
                    hidden_members(module_index, &list.items, interface, errors);
                for (name, symbol) in &interface.values {
                    if !hidden_values.contains(name) {
                        symbols.push(imported(symbol, name, name, import.span));
                    }
                }
                for (key, reference) in &interface.types {
                    if !hidden_types.contains(key) {
                        types.push(whole_type(reference, key, import.span, interface));
                    }
                }
            }
            Some(list) => {
                for item in &list.items {
                    match item {
                        ast::ImportRef::Value(name) | ast::ImportRef::Operator(name) => {
                            match interface.values.get(&name.text) {
                                Some(symbol) => symbols
                                    .push(imported(symbol, &name.text, &name.text, name.span)),
                                None => unknown_import(module_index, name, errors),
                            }
                        }
                        ast::ImportRef::Type { name, members } => {
                            let key = ScopedName::unqualified(Namespace::Type, name.text.clone());
                            let Some(reference) = interface.types.get(&key) else {
                                unknown_import(module_index, name, errors);
                                continue;
                            };
                            let mut ty = imported_type(reference, &key, name.span, interface);
                            if let Some(members) = members {
                                ty.constructors = select_constructors(
                                    module_index,
                                    name,
                                    members,
                                    interface,
                                    errors,
                                );
                                for (member, _) in &ty.constructors {
                                    if let Some(definition) = interface.values.get(member) {
                                        symbols
                                            .push(imported(definition, member, member, name.span));
                                    } else {
                                        errors.push(ProgramError {
                                            module: module_index,
                                            error: ResolveError::invalid_hir(name.span,
                                                "an exposed constructor is missing its value binding"),
                                        });
                                    }
                                }
                            }
                            types.push(ty);
                        }
                        ast::ImportRef::Class(name) | ast::ImportRef::TypeOperator(name) => {
                            let namespace = if matches!(item, ast::ImportRef::Class(_)) {
                                Namespace::Class
                            } else {
                                Namespace::TypeOperator
                            };
                            let key = ScopedName::unqualified(namespace, name.text.clone());
                            match interface.types.get(&key) {
                                Some(reference) => {
                                    types.push(imported_type(reference, &key, name.span, interface))
                                }
                                None => unknown_import(module_index, name, errors),
                            }
                        }
                        ast::ImportRef::Module(name) => errors.push(ProgramError {
                            module: module_index,
                            error: ResolveError::invalid_hir(
                                name.span,
                                "a module reference is not an import member",
                            ),
                        }),
                    }
                }
            }
        }
    }
    let value_names: HashSet<_> = symbols
        .iter()
        .map(|symbol| symbol.local_name.as_str())
        .collect();
    let type_operators: HashSet<_> = types
        .iter()
        .filter(|ty| ty.namespace == Namespace::TypeOperator)
        .map(|ty| ty.name.as_str())
        .collect();
    let fixities = interface
        .into_iter()
        .flat_map(|interface| {
            interface
                .value_fixities
                .iter()
                .filter(|(name, _)| value_names.contains(name.as_str()))
                .chain(
                    interface
                        .type_fixities
                        .iter()
                        .filter(|(name, _)| type_operators.contains(name.as_str())),
                )
                .map(|(_, fixity)| fixity.clone())
        })
        .collect();
    hir::Import {
        module: target,
        module_name: import.module.text.clone(),
        alias: import.alias.as_ref().map(|alias| alias.text.clone()),
        kind: match &import.list {
            None => hir::ImportKind::Implicit,
            Some(list) if list.hiding => hir::ImportKind::Hiding,
            Some(_) => hir::ImportKind::Explicit,
        },
        symbols,
        types,
        fixities,
        span: import.span,
    }
}

fn whole_type(
    definition: &super::super::interface::TypeDefinition,
    key: &ScopedName,
    span: TextRange,
    interface: &Interface,
) -> ImportedType {
    let mut ty = imported_type(definition, key, span, interface);
    if key.namespace == Namespace::Type
        && let Some(constructors) = interface.constructors.get(&key.name)
    {
        ty.constructors = constructors.clone();
    }
    ty
}

fn select_constructors(
    module: usize,
    name: &ast::Name,
    members: &ast::TypeMembers,
    interface: &Interface,
    errors: &mut Vec<ProgramError>,
) -> Vec<(String, SymbolId)> {
    let available = interface
        .constructors
        .get(&name.text)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    if members.all {
        return available.to_vec();
    }
    let mut selected = Vec::new();
    for member in &members.names {
        match available.iter().find(|(name, _)| name == &member.text) {
            Some(constructor) => selected.push(constructor.clone()),
            None => errors.push(ProgramError {
                module,
                error: ResolveError::named(
                    ResolveErrorKind::UnknownImportDataConstructor,
                    member.text.clone(),
                    member.span,
                ),
            }),
        }
    }
    selected
}

fn hidden_members(
    module: usize,
    items: &[ast::ImportRef],
    interface: &Interface,
    errors: &mut Vec<ProgramError>,
) -> (HashSet<String>, HashSet<ScopedName>) {
    let mut values = HashSet::new();
    let mut types = HashSet::new();
    for item in items {
        let name = item.name();
        match item {
            ast::ImportRef::Value(_) | ast::ImportRef::Operator(_) => {
                if !interface.values.contains_key(&name.text) {
                    unknown_import(module, name, errors);
                }
                values.insert(name.text.clone());
            }
            ast::ImportRef::Type { members, .. } => {
                let key = ScopedName::unqualified(Namespace::Type, name.text.clone());
                if !interface.types.contains_key(&key) {
                    unknown_import(module, name, errors);
                    continue;
                }
                let available = interface
                    .constructors
                    .get(&name.text)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let selected = members
                    .as_ref()
                    .map(|members| select_constructors(module, name, members, interface, errors))
                    .unwrap_or_default();
                // Native import elaboration hides a type only for a complete
                // exposed constructor selection; a bare or partial list can
                // leave a constructed type visible. Keep source order intact.
                if members.as_ref().is_some_and(|members| members.all) || selected == available {
                    types.insert(key);
                    values.extend(available.iter().map(|(name, _)| name.clone()));
                }
            }
            ast::ImportRef::Class(_) | ast::ImportRef::TypeOperator(_) => {
                let namespace = if matches!(item, ast::ImportRef::Class(_)) {
                    Namespace::Class
                } else {
                    Namespace::TypeOperator
                };
                let key = ScopedName::unqualified(namespace, name.text.clone());
                if !interface.types.contains_key(&key) {
                    unknown_import(module, name, errors);
                }
                types.insert(key);
            }
            ast::ImportRef::Module(_) => errors.push(ProgramError {
                module,
                error: ResolveError::invalid_hir(
                    name.span,
                    "a module reference is not a hiding member",
                ),
            }),
        }
    }
    (values, types)
}
