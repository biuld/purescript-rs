use super::*;

/// Whether `variable` occurs in `kind`.
pub fn occurs(variable: u32, kind: &Kind) -> bool {
    let mut found = false;
    crate::visit_free_variables(kind, |id| found |= id == variable);
    found
}

/// Replaces the kind variables in `mapping` inside `kind`. Instantiating a
/// scheme is exactly this: one fresh kind per quantified variable, applied to
/// the scheme's kind.
pub fn substitute(kind: &Kind, mapping: &HashMap<u32, Kind>) -> Kind {
    match kind {
        Kind::Variable(variable) => mapping
            .get(variable)
            .cloned()
            .unwrap_or(Kind::Variable(*variable)),
        Kind::App(function, argument) => {
            Kind::app(substitute(function, mapping), substitute(argument, mapping))
        }
        Kind::KindApplication(function, argument) => Kind::KindApplication(
            Box::new(substitute(function, mapping)),
            Box::new(substitute(argument, mapping)),
        ),
        Kind::Constrained { constraints, body } => Kind::Constrained {
            constraints: constraints
                .iter()
                .cloned()
                .map(|constraint| {
                    constraint.map_arguments(|argument| substitute(&argument, mapping))
                })
                .collect(),
            body: Box::new(substitute(body, mapping)),
        },
        Kind::Function(parameter, result) => Kind::Function(
            Box::new(substitute(parameter, mapping)),
            Box::new(substitute(result, mapping)),
        ),
        Kind::RowExtend { label, field, tail } => Kind::RowExtend {
            label: label.clone(),
            field: Box::new(substitute(field, mapping)),
            tail: Box::new(substitute(tail, mapping)),
        },
        Kind::ForAll {
            variable,
            visible,
            kind,
            body,
        } => {
            if mapping.contains_key(variable) {
                // The binder is not free. A mapping that names it was built
                // for a different variable that happens to share the id, so
                // the quantifier stays and only the free variables of the
                // body are replaced.
                let mut inner = mapping.clone();
                inner.remove(variable);
                Kind::ForAll {
                    variable: *variable,
                    visible: *visible,
                    kind: Box::new(substitute(kind, mapping)),
                    body: Box::new(substitute(body, &inner)),
                }
            } else {
                Kind::ForAll {
                    variable: *variable,
                    visible: *visible,
                    kind: Box::new(substitute(kind, mapping)),
                    body: Box::new(substitute(body, mapping)),
                }
            }
        }
        atomic => atomic.clone(),
    }
}
