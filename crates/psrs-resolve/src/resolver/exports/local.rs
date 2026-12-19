use super::{ExportAccumulator, TypeExportMode, TypeExportRequest};
use crate::resolver::{interface::Interface, names::Resolver};
use psrs_ast as ast;
use psrs_hir as hir;

impl Resolver {
    pub(super) fn reexport_local(
        &mut self,
        local: &Interface,
        name: &ast::Name,
        exports: &mut ExportAccumulator,
    ) {
        let mut values: Vec<_> = local.values.iter().collect();
        values.sort_by_key(|(name, _)| *name);
        for (member, symbol) in values {
            // Self exports are a left-biased union: earlier explicit/module
            // exports keep their entry. Constructors follow their type filter.
            if exports.value_sources.contains_key(member)
                || local
                    .constructors
                    .values()
                    .flatten()
                    .any(|(constructor, id)| constructor == member && *id == symbol.symbol)
            {
                continue;
            }
            if let Some(fixity) = local.value_fixities.get(member) {
                self.add_operator(
                    &mut exports.operators,
                    &mut exports.value_sources,
                    symbol.clone(),
                    member.clone(),
                    fixity.target_name.clone(),
                    name.span,
                );
            } else {
                self.add_value(
                    &mut exports.values,
                    &mut exports.value_sources,
                    symbol.clone(),
                    member.clone(),
                    name.span,
                );
            }
        }
        let mut types: Vec<_> = local.types.iter().collect();
        types.sort_by(|(left, _), (right, _)| {
            left.name
                .cmp(&right.name)
                .then_with(|| left.namespace.cmp(&right.namespace))
        });
        for (key, reference) in types {
            let member = &key.name;
            let is_class = key.namespace == hir::Namespace::Class;
            if exports.type_operators.iter().any(|op| &op.name == member)
                || exports
                    .types
                    .iter()
                    .any(|ty| &ty.name == member && ty.is_class == is_class)
            {
                continue;
            }
            if let Some(fixity) = local.type_fixities.get(member) {
                self.add_type_operator(
                    &mut exports.type_operators,
                    &mut exports.type_sources,
                    reference.clone(),
                    member.clone(),
                    fixity.target_name.clone(),
                    name.span,
                );
            } else {
                self.add_type(
                    exports,
                    TypeExportRequest {
                        mode: TypeExportMode::SelfUnion,
                        definition: reference.clone(),
                        name: member.clone(),
                        name_span: name.span,
                        is_class,
                        constructors: local.constructors.get(member).map(|members| {
                            members.iter().map(|(_, symbol)| *symbol).collect()
                        }),
                        opaque: matches!(reference.reference, psrs_hir::TypeReference::Named(id) if local.opaque.contains(&id)),
                    },
                );
            }
        }
    }
}
