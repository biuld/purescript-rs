//! Levels and transactional scope entry for quantified equations.

use super::*;

#[cfg(test)]
mod tests;

/// A complete entry snapshot. Producers must consume it with `finish_scope`
/// or `abort_scope` in stack order, preserving diagnostics outside the solver.
#[must_use]
pub struct KindScopeCheckpoint {
    saved: KindState,
    scope: u64,
}

impl KindState {
    pub fn begin_scope(&mut self) -> KindScopeCheckpoint {
        let saved = self.clone();
        self.next_scope += 1;
        let scope = self.next_scope;
        self.scope_path.push(scope);
        self.scope_depth += 1;
        KindScopeCheckpoint { saved, scope }
    }

    /// Resolves and checks every exported term and its metadata dependencies.
    /// Flexible exports move to the parent; local rigid exports are errors.
    /// Any failure restores the entry snapshot, including allocation counters.
    pub fn finish_scope(
        &mut self,
        checkpoint: KindScopeCheckpoint,
        exports: &[Kind],
        span: TextRange,
    ) -> Result<Vec<Kind>, KindError> {
        let result = (|| {
            self.check_checkpoint(&checkpoint, span)?;
            let exports = exports
                .iter()
                .map(|term| self.resolve(term.clone()))
                .collect::<Vec<_>>();
            let mut promotions = HashMap::new();
            let mut active = HashSet::new();
            let mut done = HashSet::new();
            for term in &exports {
                self.promote_term(
                    term,
                    checkpoint.saved.scope_depth,
                    span,
                    &mut active,
                    &mut done,
                    &mut promotions,
                )?;
            }
            self.apply_promotions(promotions);
            Ok(exports)
        })();
        match result {
            Ok(exports) => {
                self.scope_path.pop();
                self.scope_depth = checkpoint.saved.scope_depth;
                Ok(exports)
            }
            Err(error) => {
                *self = checkpoint.saved;
                Err(error)
            }
        }
    }

    pub fn abort_scope(
        &mut self,
        checkpoint: KindScopeCheckpoint,
        span: TextRange,
    ) -> Result<(), KindError> {
        let result = self.check_checkpoint(&checkpoint, span);
        *self = checkpoint.saved;
        result
    }

    fn check_checkpoint(
        &self,
        checkpoint: &KindScopeCheckpoint,
        span: TextRange,
    ) -> Result<(), KindError> {
        if self.scope_path.last() != Some(&checkpoint.scope) {
            return Err(KindError {
                code: "InvalidHir",
                span,
                message: "kind scopes must exit in stack order",
            });
        }
        Ok(())
    }

    pub(crate) fn validate_variables(&self, kind: &Kind, span: TextRange) -> Result<(), KindError> {
        let mut missing = false;
        crate::visit_free_variables(kind, |id| {
            let live = self
                .variable_scopes
                .get(&id)
                .is_some_and(|scope| *scope == 0 || self.scope_path.contains(scope));
            missing |= !self.levels.contains_key(&id) || !live;
        });
        if missing {
            return Err(KindError {
                code: "InvalidHir",
                span,
                message: "kind equation contains an unowned or expired solver variable",
            });
        }
        Ok(())
    }

    pub(crate) fn live_binding_kinds(&self) -> Vec<(u32, Option<Kind>)> {
        self.substitution
            .keys()
            .filter_map(|id| {
                self.validate_variables(&Kind::Variable(*id), TextRange::new(0, 0))
                    .ok()
                    .map(|()| (*id, self.variable_kind(*id)))
            })
            .collect()
    }

    /// No local term is returned. Successful equations may promote flexible
    /// dependencies, but a local skolem cannot enter an older cell. Failure
    /// restores the complete graph, allocation counter and metadata.
    pub(super) fn with_quantified_scope(
        &mut self,
        span: TextRange,
        check: impl FnOnce(&mut Self) -> Result<(), KindError>,
    ) -> Result<(), KindError> {
        let checkpoint = self.begin_scope();
        match check(self) {
            Ok(()) => self.finish_scope(checkpoint, &[], span).map(|_| ()),
            Err(error) => {
                self.abort_scope(checkpoint, span)?;
                Err(error)
            }
        }
    }

    pub(super) fn apply_promotions(&mut self, promotions: HashMap<u32, u32>) {
        for (id, level) in promotions {
            let scope = if level == 0 {
                0
            } else {
                self.scope_path[level as usize - 1]
            };
            self.levels.insert(id, level);
            self.variable_scopes.insert(id, scope);
        }
    }

    pub(super) fn binding_promotions(
        &self,
        variable: u32,
        kind: &Kind,
        level: u32,
        span: TextRange,
    ) -> Result<HashMap<u32, u32>, KindError> {
        let mut promotions = HashMap::new();
        let mut active = HashSet::new();
        let mut done = HashSet::new();
        for term in [&Kind::Variable(variable), kind] {
            self.promote_term(term, level, span, &mut active, &mut done, &mut promotions)?;
        }
        Ok(promotions)
    }

    fn promote_term(
        &self,
        kind: &Kind,
        level: u32,
        span: TextRange,
        active: &mut HashSet<u32>,
        done: &mut HashSet<u32>,
        promotions: &mut HashMap<u32, u32>,
    ) -> Result<(), KindError> {
        let kind = self.resolve(kind.clone());
        self.validate_variables(&kind, span)?;
        let mut variables = Vec::new();
        crate::visit_free_variables(&kind, |id| variables.push(id));
        for id in variables {
            if done.contains(&id) {
                continue;
            }
            if !active.insert(id) {
                return Err(infinite_kind(span));
            }
            let current = self.levels[&id];
            if current > level {
                if self.is_rigid(id) {
                    return Err(KindError {
                        code: KINDS_DO_NOT_UNIFY,
                        span,
                        message: "a quantified kind variable would escape its scope",
                    });
                }
                promotions.insert(id, level);
            }
            if let Some(sort) = self.variable_kind(id) {
                self.promote_term(&sort, level, span, active, done, promotions)?;
            }
            active.remove(&id);
            done.insert(id);
        }
        Ok(())
    }
}
