use super::ResolveErrorKind;
use super::interface::{TypeDefinition, ValueDefinition};
use super::names::Resolver;
use crate::scope::ScopedName;
use psrs_ast as ast;
use psrs_hir::Namespace;
use psrs_hir::{
    self as hir, ExportedInstance, ExportedOperator, ExportedSymbol, ExportedType,
    ExportedTypeOperator, ModuleId, SymbolId, TypeDeclarationKind, TypeId, TypeReference,
};
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

mod accumulate;
mod instance_visibility;
mod local;
mod members;
mod reexport;
mod transitive;
use instance_visibility::instance_is_public;

#[derive(Default)]
struct ExportAccumulator {
    values: Vec<ExportedSymbol>,
    operators: Vec<ExportedOperator>,
    types: Vec<ExportedType>,
    type_operators: Vec<ExportedTypeOperator>,
    value_sources: HashMap<String, ValueDefinition>,
    type_sources: HashMap<ScopedName, TypeDefinition>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeExportMode {
    Explicit,
    SelfUnion,
    ReExport,
}

struct TypeExportRequest {
    mode: TypeExportMode,
    definition: TypeDefinition,
    name: String,
    name_span: TextRange,
    is_class: bool,
    constructors: Option<Vec<SymbolId>>,
    opaque: bool,
}

impl Resolver {
    /// Resolves an explicit export list into values, types, and classes, and
    /// reports the export diagnostics that only need names: an unknown export,
    /// an unknown data constructor, a partial constructor list
    /// (`TransitiveDctorExportError`), exported names that come from more than
    /// one module (`ExportConflict`), and references from an exported
    /// declaration to another declaration that is not exported.
    pub(super) fn build_exports(
        &mut self,
        module_name: &ast::Name,
        module_id: ModuleId,
        local: &super::interface::Interface,
        types: &[hir::TypeDeclaration],
        declarations: &[hir::Declaration],
        instances: &[hir::InstanceDeclaration],
    ) -> Option<hir::ExportList> {
        let items = self.export_items.take()?;
        let own: HashMap<TypeId, &hir::TypeDeclaration> = types
            .iter()
            .map(|declaration| (declaration.id, declaration))
            .collect();
        let mut exports = ExportAccumulator::default();
        // Explicit references filter the local interface before module exports
        // are elaborated, even when they follow a module reference in source.
        let (modules, names): (Vec<_>, Vec<_>) = items
            .items
            .into_iter()
            .partition(|item| matches!(item, ast::ExportRef::Module(_)));
        for item in names.into_iter().chain(modules) {
            match item {
                ast::ExportRef::Value(name) => {
                    if let Some((symbol, _)) = self.lookup_export(local, &name.text) {
                        self.add_value(
                            &mut exports.values,
                            &mut exports.value_sources,
                            symbol,
                            name.text,
                            name.span,
                        );
                    } else {
                        self.report(ResolveErrorKind::UnknownExport, name.text, name.span);
                    }
                }
                ast::ExportRef::Operator(name) => {
                    if let Some((definition, fixity)) = self.lookup_export(local, &name.text) {
                        if let Some(fixity) = fixity {
                            self.add_operator(
                                &mut exports.operators,
                                &mut exports.value_sources,
                                definition,
                                name.text,
                                fixity.target_name,
                                name.span,
                            );
                        } else {
                            self.errors.push(super::ResolveError::invalid_hir(
                                name.span,
                                "exported operator has no fixity metadata",
                            ));
                        }
                    } else {
                        self.report(ResolveErrorKind::UnknownExport, name.text, name.span);
                    }
                }
                ast::ExportRef::Type { name, members } => {
                    match self.lookup_export_type(local, Namespace::Type, &name.text) {
                        Some(definition) => {
                            let declaration_id = match definition.reference {
                                TypeReference::Named(id) => Some(id),
                                TypeReference::Builtin(_) => None,
                            };
                            let declaration = declaration_id.and_then(|id| own.get(&id).copied());
                            if declaration.is_some_and(|declaration| {
                                declaration.kind == TypeDeclarationKind::Class
                            }) {
                                self.report(ResolveErrorKind::UnknownExport, name.text, name.span);
                                continue;
                            }
                            let constructors = self.export_members(declaration, members.as_ref());
                            let opaque = declaration.is_some_and(|declaration| {
                                declaration.kind == TypeDeclarationKind::Foreign
                            }) || declaration_id
                                .is_some_and(|id| self.imported_opaque(id));
                            self.add_type(
                                &mut exports,
                                TypeExportRequest {
                                    mode: TypeExportMode::Explicit,
                                    definition,
                                    name: name.text,
                                    name_span: name.span,
                                    is_class: declaration.is_some_and(|declaration| {
                                        declaration.kind == TypeDeclarationKind::Class
                                    }),
                                    constructors,
                                    opaque,
                                },
                            );
                        }
                        None => self.report(ResolveErrorKind::UnknownExport, name.text, name.span),
                    }
                }
                ast::ExportRef::Class(name) => {
                    if let Some(definition) =
                        self.lookup_export_type(local, Namespace::Class, &name.text)
                    {
                        self.add_type(
                            &mut exports,
                            TypeExportRequest {
                                mode: TypeExportMode::Explicit,
                                definition,
                                name: name.text,
                                name_span: name.span,
                                is_class: true,
                                constructors: None,
                                opaque: false,
                            },
                        );
                    } else {
                        self.report(ResolveErrorKind::UnknownExport, name.text, name.span);
                    }
                }
                ast::ExportRef::TypeOperator(name) => {
                    if let Some(fixity) = local.type_fixities.get(&name.text).cloned() {
                        let hir::FixityTarget::Type(reference) = fixity.target else {
                            unreachable!("local type fixities target types");
                        };
                        self.add_type_operator(
                            &mut exports.type_operators,
                            &mut exports.type_sources,
                            TypeDefinition {
                                reference,
                                defined_in: fixity.defined_in,
                            },
                            name.text,
                            fixity.target_name,
                            name.span,
                        );
                    } else {
                        self.report(ResolveErrorKind::UnknownExport, name.text, name.span);
                    }
                }
                ast::ExportRef::Module(name) => {
                    if name.text == module_name.text {
                        self.reexport_local(local, &name, &mut exports);
                    } else {
                        self.reexport_module(local, &name, &mut exports);
                    }
                }
            }
        }
        self.check_constructor_exports(types, &exports.types);
        self.check_transitive_exports(
            types,
            declarations,
            &exports.types,
            &exports.values,
            &exports.operators,
            &exports.type_operators,
        );
        let exported_type_ids: HashSet<TypeId> = exports
            .types
            .iter()
            .filter_map(|exported| match exported.reference {
                TypeReference::Named(id) => Some(id),
                TypeReference::Builtin(_) => None,
            })
            .collect();
        let exported_instances = instances
            .iter()
            .filter(|instance| instance_is_public(instance, module_id, &exported_type_ids))
            .map(|instance| ExportedInstance {
                symbol: instance.symbol,
                name: instance.name.clone(),
                name_span: instance.name_span,
            })
            .collect();
        Some(hir::ExportList {
            values: exports.values,
            operators: exports.operators,
            types: exports.types,
            type_operators: exports.type_operators,
            instances: exported_instances,
            span: items.span,
        })
    }

    fn imported_opaque(&self, id: TypeId) -> bool {
        self.imports.iter().any(|import| {
            import
                .types
                .iter()
                .any(|imported| imported.reference == TypeReference::Named(id) && imported.opaque)
        })
    }

    fn lookup_export(
        &self,
        local: &super::interface::Interface,
        name: &str,
    ) -> Option<(ValueDefinition, Option<hir::Fixity>)> {
        if let Some(definition) = local.values.get(name) {
            return Some((definition.clone(), local.value_fixities.get(name).cloned()));
        }
        // The declaration-free Unit facade exposes the raw target primitive.
        if name == "unit"
            && let Some(symbol) = self.external_globals.get(name)
            && let Some(external) = self
                .externals
                .iter()
                .find(|external| external.symbol == *symbol)
            && let hir::ExternalKind::Intrinsic(hir::Intrinsic::Unit) = external.kind
        {
            return Some((
                ValueDefinition {
                    symbol: *symbol,
                    namespace: Namespace::Value,
                    defined_in: hir::DefinitionOrigin::Intrinsic(hir::Intrinsic::Unit),
                },
                None,
            ));
        }
        None
    }

    fn lookup_export_type(
        &self,
        local: &super::interface::Interface,
        namespace: Namespace,
        name: &str,
    ) -> Option<TypeDefinition> {
        let key = ScopedName::unqualified(namespace, name);
        if let Some(definition) = local.types.get(&key) {
            return Some(definition.clone());
        }
        // Unit is an explicit target representation boundary, not an imported
        // source declaration made eligible for arbitrary name reexports.
        if namespace == Namespace::Type && name == "Unit" {
            return Some(TypeDefinition {
                reference: TypeReference::Builtin(hir::BuiltinType::Unit),
                defined_in: hir::DefinitionOrigin::BuiltinType(hir::BuiltinType::Unit),
            });
        }
        None
    }
}
