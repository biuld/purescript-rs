use crate::{RawToken, RawTokenKind};

/// A keyword following a projection dot is a label. Only a contiguous proper
/// module path followed by `do` or `ado` starts a qualified sequencing block.
pub(super) fn is_projection_label(tokens: &[RawToken], index: usize) -> bool {
    let Some(dot_index) = tokens[..index]
        .iter()
        .rposition(|token| token.kind != RawTokenKind::Newline)
    else {
        return false;
    };
    if tokens[dot_index].kind != RawTokenKind::Dot {
        return false;
    }
    if !matches!(tokens[index].kind, RawTokenKind::Do | RawTokenKind::Ado) {
        return matches!(
            tokens[index].kind,
            RawTokenKind::LowerIdent(_) | RawTokenKind::String(_)
        ) || tokens[index].kind.keyword_label().is_some();
    }
    let mut cursor = dot_index;
    let mut end = tokens[index].span.start;
    loop {
        let dot = &tokens[cursor];
        if dot.span.end != end || cursor == 0 {
            return true;
        }
        let name = &tokens[cursor - 1];
        if !matches!(name.kind, RawTokenKind::UpperIdent(_)) || name.span.end != dot.span.start {
            return true;
        }
        if cursor < 2 || tokens[cursor - 2].kind != RawTokenKind::Dot {
            return false;
        }
        end = name.span.start;
        cursor -= 2;
    }
}
