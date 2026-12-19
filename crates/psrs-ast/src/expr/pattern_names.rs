use crate::LowerError;
use psrs_cst as cst;
use std::collections::HashSet;

pub(crate) fn check_pattern_names(
    pattern: &cst::Pattern,
    seen: &mut HashSet<String>,
) -> Option<LowerError> {
    visit_pattern_binders(pattern, &mut |name| {
        if seen.insert(name.text.clone()) {
            Ok(())
        } else {
            Err(LowerError::coded(
                name.span,
                "OverlappingArgNames",
                "two arguments share the same name",
            ))
        }
    })
    .err()
}

/// The common binding-name traversal for all concrete pattern shapes. Labels
/// with explicit patterns are not binders; record puns and tails are binders.
pub(crate) fn visit_pattern_binders(
    pattern: &cst::Pattern,
    visit: &mut impl FnMut(&cst::CstName) -> Result<(), LowerError>,
) -> Result<(), LowerError> {
    psrs_span::with_sufficient_stack(|| match &pattern.kind {
        cst::PatternKind::Var(name) => visit(name),
        cst::PatternKind::Named { name, pattern, .. } => {
            visit(name)?;
            visit_pattern_binders(pattern, visit)
        }
        cst::PatternKind::Constructor { arguments, .. }
        | cst::PatternKind::OperatorChain {
            operands: arguments,
            ..
        }
        | cst::PatternKind::Array {
            elements: arguments,
            ..
        }
        | cst::PatternKind::Tuple {
            elements: arguments,
            ..
        } => {
            for argument in arguments {
                visit_pattern_binders(argument, visit)?;
            }
            Ok(())
        }
        cst::PatternKind::Record { fields, tail, .. } => {
            for field in fields {
                if let Some((_, pattern)) = &field.value {
                    visit_pattern_binders(pattern, visit)?;
                } else {
                    visit(&field.label)?;
                }
            }
            if let Some(tail) = tail {
                visit(tail)?;
            }
            Ok(())
        }
        cst::PatternKind::Typed { pattern, .. } | cst::PatternKind::Parens { pattern, .. } => {
            visit_pattern_binders(pattern, visit)
        }
        cst::PatternKind::Wildcard(_)
        | cst::PatternKind::Integer(_)
        | cst::PatternKind::Number(_)
        | cst::PatternKind::String(_)
        | cst::PatternKind::Char(_)
        | cst::PatternKind::Boolean(_) => Ok(()),
    })
}
