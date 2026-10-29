use super::*;

impl Resolver {
    pub(super) fn add_operator(
        &mut self,
        operators: &mut Vec<ExportedOperator>,
        sources: &mut HashMap<String, ValueDefinition>,
        definition: ValueDefinition,
        name: String,
        target_name: String,
        span: TextRange,
    ) {
        match sources.get(&name) {
            Some(existing) if *existing != definition => {
                self.report(ResolveErrorKind::ExportConflict, name, span);
            }
            Some(_) => {}
            None => {
                sources.insert(name.clone(), definition.clone());
                operators.push(ExportedOperator {
                    symbol: definition.symbol,
                    defined_in: definition.defined_in,
                    name,
                    target_name,
                    span,
                });
            }
        }
    }

    pub(super) fn add_type_operator(
        &mut self,
        operators: &mut Vec<ExportedTypeOperator>,
        sources: &mut HashMap<ScopedName, TypeDefinition>,
        definition: TypeDefinition,
        name: String,
        target_name: String,
        span: TextRange,
    ) {
        match sources.get(&ScopedName::unqualified(
            Namespace::TypeOperator,
            name.clone(),
        )) {
            Some(existing) if *existing != definition => {
                self.report(ResolveErrorKind::ExportConflict, name, span);
            }
            Some(_) => {}
            None => {
                sources.insert(
                    ScopedName::unqualified(Namespace::TypeOperator, name.clone()),
                    definition.clone(),
                );
                operators.push(ExportedTypeOperator {
                    reference: definition.reference,
                    defined_in: definition.defined_in,
                    name,
                    target_name,
                    span,
                });
            }
        }
    }

    pub(super) fn add_value(
        &mut self,
        values: &mut Vec<ExportedSymbol>,
        sources: &mut HashMap<String, ValueDefinition>,
        definition: ValueDefinition,
        name: String,
        span: TextRange,
    ) {
        match sources.get(&name) {
            Some(existing) if *existing != definition => {
                self.report(ResolveErrorKind::ExportConflict, name, span);
            }
            Some(_) => {}
            None => {
                sources.insert(name.clone(), definition.clone());
                values.push(ExportedSymbol {
                    symbol: definition.symbol,
                    namespace: definition.namespace,
                    defined_in: definition.defined_in,
                    name,
                    span,
                });
            }
        }
    }

    pub(super) fn add_type(&mut self, exports: &mut ExportAccumulator, request: TypeExportRequest) {
        // Re-exporting a type after a same-spelling class conflicts in the
        // native export assembly relation. Class insertion has no inverse
        // check; self unions bypass it. Keep this distinct from namespace lookup.
        if request.mode == TypeExportMode::ReExport
            && !request.is_class
            && exports
                .type_sources
                .contains_key(&ScopedName::unqualified(Namespace::Class, &request.name))
        {
            self.report(
                ResolveErrorKind::ExportConflict,
                request.name,
                request.name_span,
            );
            return;
        }
        let key = ScopedName::unqualified(
            if request.is_class {
                Namespace::Class
            } else {
                Namespace::Type
            },
            request.name.clone(),
        );
        match exports.type_sources.get(&key) {
            Some(existing) if *existing != request.definition => {
                self.report(
                    ResolveErrorKind::ExportConflict,
                    request.name,
                    request.name_span,
                );
            }
            Some(_) => {
                if let Some(constructors) = request.constructors
                    && let Some(existing) = exports
                        .types
                        .iter_mut()
                        .find(|ty| ty.name == request.name && ty.is_class == request.is_class)
                {
                    let exported = existing.constructors.get_or_insert_with(Vec::new);
                    for constructor in constructors {
                        if !exported.contains(&constructor) {
                            exported.push(constructor);
                        }
                    }
                }
            }
            None => {
                exports.type_sources.insert(key, request.definition.clone());
                exports.types.push(ExportedType {
                    reference: request.definition.reference,
                    defined_in: request.definition.defined_in,
                    name: request.name,
                    name_span: request.name_span,
                    constructors: request.constructors,
                    is_class: request.is_class,
                    opaque: request.opaque,
                });
            }
        }
    }
}
