use psrs_hir::{self as hir, TypeId, TypeKind};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Synonym {
    pub(super) parameters: Vec<String>,
    body: Option<hir::Type>,
    cyclic: bool,
}

pub(crate) type SynonymMap = HashMap<TypeId, Synonym>;

pub(super) fn collect(modules: &[hir::Module]) -> SynonymMap {
    let mut definitions: SynonymMap = modules
        .iter()
        .flat_map(|module| &module.types)
        .filter(|declaration| declaration.kind == hir::TypeDeclarationKind::TypeSynonym)
        .map(|declaration| {
            (
                declaration.id,
                Synonym {
                    parameters: declaration
                        .parameters
                        .iter()
                        .map(|parameter| parameter.name.clone())
                        .collect(),
                    body: declaration.body.clone(),
                    cyclic: false,
                },
            )
        })
        .collect();
    let edges = definitions
        .iter()
        .filter_map(|(&id, item)| {
            let body = item.body.as_ref()?;
            let mut references = Vec::new();
            crate::kind::collect_type_ids(body, &mut references);
            Some((
                id,
                references.into_iter().map(|id| (id, body.span)).collect(),
            ))
        })
        .collect();
    for (id, _) in crate::kind::detect_cycle(definitions.keys().copied(), &edges) {
        if let Some(item) = definitions.get_mut(&id) {
            item.cyclic = true;
        }
    }
    definitions
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExpansionError {
    MissingDefinition(TypeId),
    MissingBody(TypeId),
    InvalidReference(TypeId),
    Cycle(TypeId),
    Arity(TypeId),
    Limit,
}

pub(crate) fn expand(ty: &hir::Type, synonyms: &SynonymMap) -> Option<hir::Type> {
    try_expand(ty, synonyms).ok()
}

pub(crate) fn try_expand(
    ty: &hir::Type,
    synonyms: &SynonymMap,
) -> Result<hir::Type, ExpansionError> {
    expand_inner(ty, synonyms, &mut 65_536, &mut 0)
}

fn expand_inner(
    ty: &hir::Type,
    synonyms: &SynonymMap,
    fuel: &mut usize,
    next_fresh: &mut u32,
) -> Result<hir::Type, ExpansionError> {
    let kind = match &ty.kind {
        TypeKind::Named(id) if synonyms.contains_key(id) => {
            let synonym = &synonyms[id];
            if synonym.body.is_none() {
                return Err(ExpansionError::MissingBody(*id));
            }
            if synonym.cyclic {
                return Err(ExpansionError::Cycle(*id));
            }
            if synonym.parameters.is_empty() {
                return expand_synonym(*id, Vec::new(), synonyms, fuel, next_fresh);
            }
            return Ok(ty.clone());
        }
        TypeKind::Opaque(id) if synonyms.contains_key(id) => {
            return Err(ExpansionError::InvalidReference(*id));
        }
        TypeKind::Application(function, argument) => {
            let function = expand_inner(function, synonyms, fuel, next_fresh)?;
            let argument = expand_inner(argument, synonyms, fuel, next_fresh)?;
            let applied = hir::Type {
                kind: TypeKind::Application(Box::new(function), Box::new(argument)),
                span: ty.span,
            };
            let (head, arguments) = flatten_spine(&applied);
            if let TypeKind::Named(id) = head.kind
                && let Some(synonym) = synonyms.get(&id)
                && synonym.parameters.len() == arguments.len()
            {
                return expand_synonym(id, arguments, synonyms, fuel, next_fresh);
            }
            return Ok(applied);
        }
        TypeKind::Function { parameter, result } => TypeKind::Function {
            parameter: Box::new(expand_inner(parameter, synonyms, fuel, next_fresh)?),
            result: Box::new(expand_inner(result, synonyms, fuel, next_fresh)?),
        },
        TypeKind::Forall { variables, body } => TypeKind::Forall {
            variables: variables
                .iter()
                .map(|variable| {
                    Ok(hir::TypeParameter {
                        name: variable.name.clone(),
                        name_span: variable.name_span,
                        kind: match &variable.kind {
                            Some(kind) => Some(expand_inner(kind, synonyms, fuel, next_fresh)?),
                            None => None,
                        },
                        visible: variable.visible,
                    })
                })
                .collect::<Result<Vec<_>, ExpansionError>>()?,
            body: Box::new(expand_inner(body, synonyms, fuel, next_fresh)?),
        },
        TypeKind::Constrained { constraint, body } => TypeKind::Constrained {
            constraint: Box::new(expand_inner(constraint, synonyms, fuel, next_fresh)?),
            body: Box::new(expand_inner(body, synonyms, fuel, next_fresh)?),
        },
        TypeKind::Row { fields, tail } => TypeKind::Row {
            fields: expand_fields(fields, synonyms, fuel, next_fresh)?,
            tail: match tail {
                Some(tail) => Some(Box::new(expand_inner(tail, synonyms, fuel, next_fresh)?)),
                None => None,
            },
        },
        TypeKind::Record { fields, tail } => TypeKind::Record {
            fields: expand_fields(fields, synonyms, fuel, next_fresh)?,
            tail: match tail {
                Some(tail) => Some(Box::new(expand_inner(tail, synonyms, fuel, next_fresh)?)),
                None => None,
            },
        },
        TypeKind::Kinded { expression, kind } => TypeKind::Kinded {
            expression: Box::new(expand_inner(expression, synonyms, fuel, next_fresh)?),
            kind: Box::new(expand_inner(kind, synonyms, fuel, next_fresh)?),
        },
        _ => return Ok(ty.clone()),
    };
    Ok(hir::Type {
        kind,
        span: ty.span,
    })
}

fn expand_fields(
    fields: &[hir::TypeField],
    synonyms: &SynonymMap,
    fuel: &mut usize,
    next_fresh: &mut u32,
) -> Result<Vec<hir::TypeField>, ExpansionError> {
    fields
        .iter()
        .map(|field| {
            Ok(hir::TypeField {
                label: field.label.clone(),
                label_span: field.label_span,
                ty: expand_inner(&field.ty, synonyms, fuel, next_fresh)?,
                span: field.span,
            })
        })
        .collect()
}

fn expand_synonym(
    id: TypeId,
    arguments: Vec<hir::Type>,
    synonyms: &SynonymMap,
    fuel: &mut usize,
    next_fresh: &mut u32,
) -> Result<hir::Type, ExpansionError> {
    let synonym = synonyms
        .get(&id)
        .ok_or(ExpansionError::MissingDefinition(id))?;
    if synonym.parameters.len() != arguments.len() {
        return Err(ExpansionError::Arity(id));
    }
    if synonym.cyclic {
        return Err(ExpansionError::Cycle(id));
    }
    if *fuel == 0 {
        return Err(ExpansionError::Limit);
    }
    let body = synonym
        .body
        .as_ref()
        .ok_or(ExpansionError::MissingBody(id))?;
    *fuel -= 1;
    let mapping = synonym
        .parameters
        .iter()
        .cloned()
        .zip(arguments)
        .collect::<HashMap<_, _>>();
    let instantiated = hir::substitute_type_variables(body, &mapping, next_fresh);
    expand_inner(&instantiated, synonyms, fuel, next_fresh)
}

fn flatten_spine(ty: &hir::Type) -> (&hir::Type, Vec<hir::Type>) {
    let mut head = ty;
    let mut arguments = Vec::new();
    while let TypeKind::Application(function, argument) = &head.kind {
        arguments.push(argument.as_ref().clone());
        head = function;
    }
    arguments.reverse();
    (head, arguments)
}

/// Counts only aliases that still owe arguments after transparent substitution.
/// Builtin function constructors have no synonym saturation requirement.
pub(crate) fn remaining_partial_applications(ty: &hir::Type, synonyms: &SynonymMap) -> usize {
    let partial = |head: &hir::Type, count: usize| match &head.kind {
        TypeKind::Named(id) | TypeKind::Opaque(id) => usize::from(
            synonyms
                .get(id)
                .is_some_and(|alias| count < alias.parameters.len()),
        ),
        _ => 0,
    };
    let visit = |value: &hir::Type| remaining_partial_applications(value, synonyms);
    match &ty.kind {
        TypeKind::Application(..) => {
            let (head, arguments) = flatten_spine(ty);
            partial(head, arguments.len()) + arguments.iter().map(visit).sum::<usize>()
        }
        TypeKind::Named(_) | TypeKind::Opaque(_) => partial(ty, 0),
        TypeKind::Function { parameter, result } => visit(parameter) + visit(result),
        TypeKind::Forall { variables, body } => {
            variables
                .iter()
                .filter_map(|variable| variable.kind.as_ref())
                .map(visit)
                .sum::<usize>()
                + visit(body)
        }
        TypeKind::Constrained { constraint, body } => visit(constraint) + visit(body),
        TypeKind::Row { fields, tail } | TypeKind::Record { fields, tail } => {
            fields.iter().map(|field| visit(&field.ty)).sum::<usize>()
                + tail.as_deref().map(visit).unwrap_or(0)
        }
        TypeKind::Kinded { expression, kind } => visit(expression) + visit(kind),
        TypeKind::Variable(_)
        | TypeKind::Wildcard
        | TypeKind::Hole(_)
        | TypeKind::Constructor(_)
        | TypeKind::OperatorChain { .. }
        | TypeKind::Integer(_)
        | TypeKind::String(_) => 0,
    }
}
