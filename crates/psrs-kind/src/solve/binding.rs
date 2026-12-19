//! The single substitution writer, reached after resolving an equation.

use super::*;

impl KindState {
    pub(super) fn bind_unbound(
        &mut self,
        variable: u32,
        kind: Kind,
        span: TextRange,
    ) -> Result<(), KindError> {
        debug_assert!(!self.substitution.contains_key(&variable));
        if self.is_rigid(variable) {
            return Err(kinds_do_not_unify(span));
        }
        if occurs(variable, &kind) {
            return Err(infinite_kind(span));
        }
        let level = self.levels[&variable];
        // Plan all changes before writing: a late escape through a recorded
        // sort must not leave earlier dependencies at a different level.
        let promotions = self.binding_promotions(variable, &kind, level, span)?;
        self.apply_promotions(promotions);
        self.substitution.insert(variable, kind);
        Ok(())
    }
}
