//! Source bindings keep a type's identity separate from its kind.

use super::*;
use crate::KindedType;

pub(super) type TypeScope = HashMap<String, KindedType>;

impl Checker<'_> {
    pub(super) fn source_binding(&mut self, kind: Kind, rigid: bool) -> KindedType {
        let ty = self.state.fresh_with_kind(kind.clone());
        if rigid && let Kind::Variable(id) = ty {
            self.state.make_rigid(id);
        }
        KindedType { ty, kind }
    }

    pub(super) fn denote_in_source_scope(&mut self, ty: &hir::Type, scope: &TypeScope) -> Kind {
        let mut values = scope
            .iter()
            .map(|(name, binding)| (name.clone(), binding.ty.clone()))
            .collect();
        self.denote(ty, &mut values)
    }

    pub(super) fn source_variable_kind(&mut self, name: &str, scope: &mut TypeScope) -> Kind {
        if let Some(binding) = scope.get(name) {
            return binding.kind.clone();
        }
        // Free instance variables are inferred. Undefined variables in closed
        // source types have already been rejected by reference checking.
        let kind = self.fresh();
        let binding = self.source_binding(kind.clone(), false);
        scope.insert(name.to_owned(), binding);
        kind
    }
}
