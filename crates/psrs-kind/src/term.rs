//! Semantic type terms and their sorts, before implicit argument erasure.

use crate::{Kind, KindError, KindState, substitute};
use psrs_span::TextRange;
use std::collections::HashMap;

/// A semantic type and its elaborated or inferred kind. Both components use
/// the same solver namespace. This pair is not a certificate of source checking:
/// the producer owns name resolution, input sorting and lexical scope checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindedType {
    pub ty: Kind,
    pub kind: Kind,
}

/// Per-use arguments retained even when they do not occur in the result kind.
/// The producer must include these ordinary terms in its generalization and
/// level/escape checks; allocating them is not itself generalization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstantiatedKindArguments {
    pub ty: KindedType,
    pub arguments: Vec<KindedType>,
}

/// Keeps the failing equation's origin for the source diagnostic owner.
/// The inner error describes the shared solver failure; a value equation must
/// not be reported as a source kind error merely because the graph is shared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KindedUnificationError {
    /// A supplied semantic term or its context does not satisfy the input contract.
    Input(crate::SemanticKindError),
    Kind(KindError),
    Value(KindError),
    /// A resulting binding violates its recorded kind.
    Binding(crate::SemanticKindError),
}

impl KindState {
    /// Solves supplied kind and term equations atomically, using one graph.
    /// This trusts input sorting and context construction. The underlying
    /// solver enforces registered scopes, but this helper does not certify
    /// input kinds. Use `unify_checked_kinded` for semantic sort validation.
    pub fn unify_kinded(
        &mut self,
        left: &KindedType,
        right: &KindedType,
        span: TextRange,
    ) -> Result<(), KindedUnificationError> {
        let saved = self.clone();
        let result = self
            .unify(left.kind.clone(), right.kind.clone(), span)
            .map_err(KindedUnificationError::Kind)
            .and_then(|()| {
                self.unify(left.ty.clone(), right.ty.clone(), span)
                    .map_err(KindedUnificationError::Value)
            });
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Applies one semantic kind argument. The argument's kind checks its sort;
    /// its value substitutes into the dependent result. Identities must belong
    /// to this solver; imported schemes first use `instantiate_scheme`.
    pub fn apply_kind_argument(
        &mut self,
        function: &KindedType,
        argument: &KindedType,
        span: TextRange,
    ) -> Result<KindedType, KindError> {
        let saved = self.clone();
        let result = (|| {
            let Kind::ForAll {
                variable,
                kind,
                body,
                ..
            } = self.resolve(function.kind.clone())
            else {
                return Err(KindError {
                    code: "InvalidHir",
                    span,
                    message: "semantic kind application requires a quantified function kind",
                });
            };
            self.unify(argument.kind.clone(), *kind, span)?;
            let kind = substitute(&body, &HashMap::from([(variable, argument.ty.clone())]));
            Ok(KindedType {
                ty: Kind::KindApplication(
                    Box::new(function.ty.clone()),
                    Box::new(argument.ty.clone()),
                ),
                kind: self.resolve(kind),
            })
        })();
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Instantiates leading kind quantifiers for an ordinary use that requires
    /// them. A caller checking against a quantified expected kind must choose
    /// directional subsumption instead; this method does not make that choice.
    pub fn instantiate_kind_arguments(
        &mut self,
        mut ty: KindedType,
        span: TextRange,
    ) -> Result<InstantiatedKindArguments, KindError> {
        let saved = self.clone();
        let mut arguments = Vec::new();
        while let Kind::ForAll { kind, .. } = self.resolve(ty.kind.clone()) {
            let argument = KindedType {
                ty: self.fresh_with_kind((*kind).clone()),
                kind: *kind,
            };
            match self.apply_kind_argument(&ty, &argument, span) {
                Ok(applied) => ty = applied,
                Err(error) => {
                    *self = saved;
                    return Err(error);
                }
            }
            arguments.push(argument);
        }
        Ok(InstantiatedKindArguments { ty, arguments })
    }
}
