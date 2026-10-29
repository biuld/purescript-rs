use super::*;
use crate::scope::Introduction;

impl Resolver {
    fn reexport_selection(
        &mut self,
        cache: &mut HashMap<ScopedName, Option<Introduction>>,
        key: ScopedName,
        span: TextRange,
    ) -> Option<Introduction> {
        if let Some(entry) = cache.get(&key) {
            return entry.clone();
        }
        let selected = self.select_scope(&key, span, ResolveErrorKind::UnknownExport);
        cache.insert(key, selected.clone());
        selected
    }

    pub(super) fn reexport_module(
        &mut self,
        local: &super::super::interface::Interface,
        name: &ast::Name,
        exports: &mut ExportAccumulator,
    ) {
        let imports: Vec<_> = self
            .imports
            .iter()
            .filter(|import| import.alias.as_deref().unwrap_or(&import.module_name) == name.text)
            .cloned()
            .collect();
        if imports.is_empty() {
            self.report(
                ResolveErrorKind::UnknownExport,
                name.text.clone(),
                name.span,
            );
            return;
        }
        let mut cache = HashMap::new();
        let mut constructors = HashSet::new();
        // Native module elaboration adds every type, then type operators, then
        // classes. Cross-category export checks apply at this assembly boundary.
        let mut type_entries: Vec<_> = imports
            .iter()
            .flat_map(|import| import.types.iter().map(move |ty| (import, ty)))
            .collect();
        type_entries.sort_by(|(_, left), (_, right)| {
            let phase = |namespace| match namespace {
                Namespace::Type => 0,
                Namespace::TypeOperator => 1,
                Namespace::Class => 2,
                _ => 3,
            };
            phase(left.namespace)
                .cmp(&phase(right.namespace))
                .then_with(|| left.name.cmp(&right.name))
        });
        for (import, ty) in type_entries {
            let key = reexport_key(import, ty.namespace, &ty.name);
            let Some(entry) = self.reexport_selection(&mut cache, key, name.span) else {
                continue;
            };
            let reference = match entry.member {
                hir::ResolvedName::Type(reference) | hir::ResolvedName::TypeOperator(reference) => {
                    reference
                }
                hir::ResolvedName::Class(id) => TypeReference::Named(id),
                _ => unreachable!("type import keys select type identities"),
            };
            let definition = TypeDefinition {
                reference,
                defined_in: entry.defined_in.clone(),
            };
            if ty.namespace == Namespace::TypeOperator {
                let Some(fixity) = entry.fixity else {
                    self.errors.push(super::super::ResolveError::invalid_hir(
                        name.span,
                        "selected reexport alias has no fixity metadata",
                    ));
                    continue;
                };
                self.add_type_operator(
                    &mut exports.type_operators,
                    &mut exports.type_sources,
                    definition,
                    ty.name.clone(),
                    fixity.target_name,
                    name.span,
                );
                continue;
            }
            let mut selected_constructors = Vec::new();
            if ty.reference == reference && ty.defined_in == entry.defined_in {
                for (member, symbol) in &ty.constructors {
                    let key = reexport_key(import, Namespace::Constructor, member);
                    if let Some(constructor) =
                        self.reexport_selection(&mut cache, key.clone(), name.span)
                        && constructor.member == hir::ResolvedName::Constructor(*symbol)
                        && constructor.defined_in == entry.defined_in
                    {
                        selected_constructors.push(*symbol);
                        constructors.insert((key, *symbol));
                    }
                }
            }
            let opaque = match reference {
                TypeReference::Named(id) => local.opaque.contains(&id) || self.imported_opaque(id),
                TypeReference::Builtin(_) => false,
            };
            self.add_type(
                exports,
                TypeExportRequest {
                    mode: TypeExportMode::ReExport,
                    definition,
                    name: ty.name.clone(),
                    name_span: name.span,
                    is_class: ty.namespace == Namespace::Class,
                    constructors: (!selected_constructors.is_empty())
                        .then_some(selected_constructors),
                    opaque,
                },
            );
        }
        let mut seen = HashSet::new();
        for import in &imports {
            for value in &import.symbols {
                let key = reexport_key(import, value.namespace, &value.external_name);
                if value.namespace == Namespace::Constructor
                    && !constructors.contains(&(key.clone(), value.symbol))
                {
                    continue;
                }
                if !seen.insert(key.clone()) {
                    continue;
                }
                let Some(entry) = self.reexport_selection(&mut cache, key, name.span) else {
                    continue;
                };
                let symbol = match entry.member {
                    hir::ResolvedName::Value(symbol)
                    | hir::ResolvedName::Constructor(symbol)
                    | hir::ResolvedName::ValueOperator(symbol) => symbol,
                    _ => unreachable!("value import keys select value identities"),
                };
                let definition = ValueDefinition {
                    symbol,
                    namespace: value.namespace,
                    defined_in: entry.defined_in,
                };
                if value.namespace == Namespace::ValueOperator {
                    let Some(fixity) = entry.fixity else {
                        self.errors.push(super::super::ResolveError::invalid_hir(
                            name.span,
                            "selected reexport alias has no fixity metadata",
                        ));
                        continue;
                    };
                    self.add_operator(
                        &mut exports.operators,
                        &mut exports.value_sources,
                        definition,
                        value.external_name.clone(),
                        fixity.target_name,
                        name.span,
                    );
                } else {
                    self.add_value(
                        &mut exports.values,
                        &mut exports.value_sources,
                        definition,
                        value.external_name.clone(),
                        name.span,
                    );
                }
            }
        }
    }
}

fn reexport_key(import: &hir::Import, namespace: Namespace, name: &str) -> ScopedName {
    ScopedName {
        namespace,
        qualifier: import.alias.clone(),
        name: name.into(),
    }
}
