//! Introduction-aware module scope. Producers provide defining origins and
//! source import forms; this relation never reconstructs either from target IDs.
//! It checks namespace shape and consistent targets for a canonical definition.
//! Producers remain responsible for the origin and source-location metadata.

use psrs_hir::{
    DefinitionOrigin, Fixity, FixityNamespace, FixityTarget, ImportKind, Namespace, ResolvedName,
};
use psrs_span::TextRange;
use std::collections::HashMap;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScopedName {
    pub namespace: Namespace,
    pub qualifier: Option<String>,
    pub name: String,
}

impl ScopedName {
    pub fn unqualified(namespace: Namespace, name: impl Into<String>) -> Self {
        Self {
            namespace,
            qualifier: None,
            name: name.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    Implicit,
    Explicit,
    Local,
    Prim,
}

impl From<ImportKind> for Provenance {
    fn from(kind: ImportKind) -> Self {
        match kind {
            ImportKind::Explicit => Self::Explicit,
            ImportKind::Implicit | ImportKind::Hiding => Self::Implicit,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Introduction {
    pub member: ResolvedName,
    /// Operator metadata belongs to the selected alias definition, never to a
    /// second lookup by spelling or target identity. Other namespaces omit it.
    pub fixity: Option<Fixity>,
    pub defined_in: DefinitionOrigin,
    pub introduced_by: String,
    pub provenance: Provenance,
    /// The introducing declaration's span in the current source module, not
    /// the defining declaration's span in a dependency.
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvalidIntroduction {
    InvalidFixityMetadata,
    InconsistentFixity {
        origin: DefinitionOrigin,
    },
    NamespaceMismatch {
        expected: Namespace,
        actual: Namespace,
    },
    InconsistentDefinition {
        origin: DefinitionOrigin,
        existing: ResolvedName,
        incoming: ResolvedName,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selection<'a> {
    Missing,
    Unique(&'a Introduction),
    Shadowing {
        winner: &'a Introduction,
        implicit_span: TextRange,
        /// Retain all introductions for diagnostics, including facade paths
        /// and repeated imports. Renderers need not repeat semantic selection.
        candidates: &'a [Introduction],
    },
    Conflict(&'a [Introduction]),
}

/// A definition retains the same metadata across qualified and unqualified
/// views. This index is owned and validated by the common scope operation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DefinitionKey {
    namespace: Namespace,
    name: String,
    origin: DefinitionOrigin,
}

struct Definition {
    member: ResolvedName,
    fixity: Option<Fixity>,
}

#[derive(Default)]
pub struct Scope {
    members: HashMap<ScopedName, Vec<Introduction>>,
    definitions: HashMap<DefinitionKey, Definition>,
}

impl Scope {
    /// Retains every introduction. Repeated explicit imports participate in
    /// the conflict rule even when they refer to the same declaration.
    /// Invalid input leaves the scope unchanged.
    pub fn introduce(
        &mut self,
        name: ScopedName,
        introduction: Introduction,
    ) -> Result<(), InvalidIntroduction> {
        let actual = introduction.member.namespace();
        if actual != name.namespace {
            return Err(InvalidIntroduction::NamespaceMismatch {
                expected: name.namespace,
                actual,
            });
        }
        let valid_fixity = match (introduction.member, &introduction.fixity) {
            (ResolvedName::ValueOperator(symbol), Some(fixity)) => {
                fixity.namespace == FixityNamespace::Value
                    && fixity.target == FixityTarget::Value(symbol)
                    && fixity.operator == name.name
                    && fixity.defined_in == introduction.defined_in
            }
            (ResolvedName::TypeOperator(reference), Some(fixity)) => {
                fixity.namespace == FixityNamespace::Type
                    && fixity.target == FixityTarget::Type(reference)
                    && fixity.operator == name.name
                    && fixity.defined_in == introduction.defined_in
            }
            (ResolvedName::ValueOperator(_) | ResolvedName::TypeOperator(_), None) => false,
            (_, None) => true,
            (_, Some(_)) => false,
        };
        if !valid_fixity {
            return Err(InvalidIntroduction::InvalidFixityMetadata);
        }
        let definition_key = DefinitionKey {
            namespace: name.namespace,
            name: name.name.clone(),
            origin: introduction.defined_in.clone(),
        };
        if let Some(existing) = self.definitions.get(&definition_key) {
            if existing.member != introduction.member {
                return Err(InvalidIntroduction::InconsistentDefinition {
                    origin: introduction.defined_in,
                    existing: existing.member,
                    incoming: introduction.member,
                });
            }
            if existing.fixity != introduction.fixity {
                return Err(InvalidIntroduction::InconsistentFixity {
                    origin: introduction.defined_in,
                });
            }
        }
        // An invalid insertion must leave both indexes unchanged.
        self.definitions
            .entry(definition_key)
            .or_insert_with(|| Definition {
                member: introduction.member,
                fixity: introduction.fixity.clone(),
            });
        self.members.entry(name).or_default().push(introduction);
        Ok(())
    }

    pub fn select(&self, name: &ScopedName) -> Selection<'_> {
        let Some(candidates) = self.members.get(name) else {
            return Selection::Missing;
        };
        let first = &candidates[0];
        if candidates
            .iter()
            .all(|candidate| candidate.defined_in == first.defined_in)
        {
            return Selection::Unique(first);
        }
        let mut nonimplicit = candidates
            .iter()
            .filter(|candidate| candidate.provenance != Provenance::Implicit);
        match (nonimplicit.next(), nonimplicit.next()) {
            (Some(winner), None) => {
                // Distinct origins with exactly one nonimplicit introduction
                // necessarily include an implicit introduction.
                let implicit_span = candidates
                    .iter()
                    .find(|candidate| candidate.provenance == Provenance::Implicit)
                    .expect("a unique nonimplicit winner has an implicit competitor")
                    .span;
                Selection::Shadowing {
                    winner,
                    implicit_span,
                    candidates,
                }
            }
            _ => Selection::Conflict(candidates),
        }
    }
}
