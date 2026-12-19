use super::*;
use crate::scope::{Introduction, Provenance, ScopedName, Selection};
use psrs_hir::{DefinitionOrigin, Namespace, ResolvedName};

impl Resolver {
    pub(in crate::resolver) fn introduce_scope(&mut self, key: ScopedName, entry: Introduction) {
        let span = entry.span;
        if let Err(error) = self.module_scope.introduce(key, entry) {
            self.errors.push(ResolveError::invalid_hir(
                span,
                &format!("invalid scope introduction: {error:?}"),
            ));
        }
    }

    pub(super) fn install_import_scope(&mut self) {
        for import in self.imports.clone() {
            let qualifier = import
                .alias
                .clone()
                .unwrap_or_else(|| import.module_name.clone());
            for value in &import.symbols {
                let member = match value.namespace {
                    Namespace::Value => ResolvedName::Value(value.symbol),
                    Namespace::Constructor => ResolvedName::Constructor(value.symbol),
                    Namespace::ValueOperator => ResolvedName::ValueOperator(value.symbol),
                    _ => {
                        self.errors.push(ResolveError::invalid_hir(
                            value.span,
                            "invalid imported value namespace",
                        ));
                        continue;
                    }
                };
                let fixity = (value.namespace == Namespace::ValueOperator)
                    .then(|| {
                        import
                            .fixities
                            .iter()
                            .find(|fixity| {
                                fixity.namespace == hir::FixityNamespace::Value
                                    && fixity.operator == value.external_name
                                    && fixity.target == hir::FixityTarget::Value(value.symbol)
                                    && fixity.defined_in == value.defined_in
                            })
                            .cloned()
                    })
                    .flatten();
                let entry = Introduction {
                    member,
                    defined_in: value.defined_in.clone(),
                    introduced_by: import.module_name.clone(),
                    provenance: import.kind.into(),
                    span: import.span,
                    fixity,
                };
                let key = ScopedName {
                    namespace: value.namespace,
                    qualifier: Some(qualifier.clone()),
                    name: value.external_name.clone(),
                };
                self.introduce_scope(key, entry.clone());
                if import.alias.is_none() {
                    self.introduce_scope(
                        ScopedName::unqualified(value.namespace, &value.local_name),
                        entry,
                    );
                }
            }
            for ty in &import.types {
                let member = match (ty.namespace, ty.reference) {
                    (Namespace::Type, reference) => ResolvedName::Type(reference),
                    (Namespace::Class, TypeReference::Named(id)) => ResolvedName::Class(id),
                    (Namespace::TypeOperator, reference) => ResolvedName::TypeOperator(reference),
                    _ => {
                        self.errors.push(ResolveError::invalid_hir(
                            ty.span,
                            "invalid imported type namespace",
                        ));
                        continue;
                    }
                };
                let fixity = (ty.namespace == Namespace::TypeOperator)
                    .then(|| {
                        import
                            .fixities
                            .iter()
                            .find(|fixity| {
                                fixity.namespace == hir::FixityNamespace::Type
                                    && fixity.operator == ty.name
                                    && fixity.target == hir::FixityTarget::Type(ty.reference)
                                    && fixity.defined_in == ty.defined_in
                            })
                            .cloned()
                    })
                    .flatten();
                let entry = Introduction {
                    member,
                    defined_in: ty.defined_in.clone(),
                    introduced_by: import.module_name.clone(),
                    provenance: import.kind.into(),
                    span: import.span,
                    fixity,
                };
                self.introduce_scope(
                    ScopedName {
                        namespace: ty.namespace,
                        qualifier: Some(qualifier.clone()),
                        name: ty.name.clone(),
                    },
                    entry.clone(),
                );
                if import.alias.is_none() {
                    self.introduce_scope(ScopedName::unqualified(ty.namespace, &ty.name), entry);
                }
            }
        }
        let prim = super::super::interface::Interface::primitive_module("Prim")
            .expect("the root primitive interface is registered");
        let unqualified = !self
            .imports
            .iter()
            .any(|import| import.module_name == "Prim");
        let qualified = !self
            .imports
            .iter()
            .any(|import| import.alias.as_deref() == Some("Prim"));
        for (key, definition) in prim.types {
            let member = match (key.namespace, definition.reference) {
                (Namespace::Class, TypeReference::Named(id)) => ResolvedName::Class(id),
                (Namespace::Type, reference) => ResolvedName::Type(reference),
                _ => unreachable!("root primitive interface exposes type and class entries"),
            };
            let entry = Introduction {
                member,
                defined_in: definition.defined_in,
                introduced_by: "Prim".into(),
                provenance: Provenance::Prim,
                span: TextRange::default(),
                fixity: None,
            };
            if unqualified {
                self.introduce_scope(key.clone(), entry.clone());
            }
            if qualified {
                self.introduce_scope(
                    ScopedName {
                        qualifier: Some("Prim".into()),
                        ..key
                    },
                    entry,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::resolver) fn install_local_scope(
        &mut self,
        owner: hir::ModuleId,
        module_name: &str,
        declarations: &[ast::Declaration],
        foreigns: &[ast::ForeignImport],
        types: &[ast::TypeDeclaration],
        plans: &[super::super::PlannedType],
    ) {
        let mut locals = Vec::new();
        for name in declarations
            .iter()
            .map(|declaration| &declaration.name)
            .chain(foreigns.iter().map(|foreign| &foreign.name))
        {
            if let Some(symbol) = self.globals.get(&name.text).copied() {
                locals.push((name, ResolvedName::Value(symbol)));
            } else {
                self.errors.push(ResolveError::invalid_hir(
                    name.span,
                    "local value has no allocated symbol",
                ));
            }
        }
        for (declaration, plan) in types.iter().zip(plans) {
            locals.push((
                declaration.name(),
                if matches!(declaration, ast::TypeDeclaration::Class(_)) {
                    ResolvedName::Class(plan.id)
                } else {
                    ResolvedName::Type(TypeReference::Named(plan.id))
                },
            ));
            for (constructor, symbol) in super::super::type_constructors(declaration)
                .into_iter()
                .zip(&plan.constructors)
            {
                locals.push((&constructor.name, ResolvedName::Constructor(*symbol)));
            }
            for (member, symbol) in super::super::type_members(declaration)
                .iter()
                .zip(&plan.members)
            {
                locals.push((&member.name, ResolvedName::Value(*symbol)));
            }
        }
        for (name, member) in locals {
            self.introduce_scope(
                ScopedName::unqualified(member.namespace(), &name.text),
                Introduction {
                    member,
                    defined_in: DefinitionOrigin::Source(owner),
                    introduced_by: module_name.into(),
                    provenance: Provenance::Local,
                    span: name.span,
                    fixity: None,
                },
            );
        }
    }

    pub(in crate::resolver) fn select_scope(
        &mut self,
        key: &ScopedName,
        span: TextRange,
        missing: ResolveErrorKind,
    ) -> Option<Introduction> {
        let display_name = key
            .qualifier
            .as_ref()
            .map(|qualifier| format!("{qualifier}.{}", key.name))
            .unwrap_or_else(|| key.name.clone());
        match self.module_scope.select(key) {
            Selection::Unique(entry) => Some(entry.clone()),
            Selection::Shadowing {
                winner,
                implicit_span,
                candidates,
            } => {
                self.warnings.push(super::super::ResolveWarning {
                    span: implicit_span,
                    name: key.name.clone(),
                    selected_from: winner.introduced_by.clone(),
                    shadowed_from: candidates
                        .iter()
                        .filter(|entry| entry.provenance == Provenance::Implicit)
                        .map(|entry| entry.introduced_by.clone())
                        .collect(),
                });
                Some(winner.clone())
            }
            Selection::Conflict(_) => {
                self.report(ResolveErrorKind::ScopeConflict, display_name, span);
                None
            }
            Selection::Missing => {
                self.report(missing, display_name, span);
                None
            }
        }
    }
}

/// The unresolved source spelling retains the lexer distinction between proper
/// names, identifiers and symbols. This chooses a query namespace; declaration
/// metadata always comes from the producer's binding, never from its spelling.
pub(in crate::resolver) fn value_scope_key(text: &str) -> ScopedName {
    let (qualifier, member) = split_qualified(text)
        .map(|(q, n)| (Some(q.to_string()), n))
        .unwrap_or((None, text));
    let namespace = if is_uppercase(member) {
        Namespace::Constructor
    } else if member
        .chars()
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
    {
        Namespace::Value
    } else {
        Namespace::ValueOperator
    };
    ScopedName {
        namespace,
        qualifier,
        name: member.into(),
    }
}
