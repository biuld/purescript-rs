use psrs_hir::{
    self as hir, CaseBranch, CaseBranchCoverage, Expr, ExprKind, Guard, GuardedExpr, LocalBinder,
    LocalBinding, LocalId, Pattern, PatternKind,
};
use std::collections::{HashMap, HashSet};

pub(super) struct FreshLocals {
    next: u32,
}

impl FreshLocals {
    pub(super) fn after_module(module: &hir::Module) -> Self {
        let mut ids = HashSet::new();
        for declaration in &module.declarations {
            collect_expr_ids(&declaration.value, &mut ids);
        }
        for instance in &module.instances {
            for member in &instance.members {
                collect_expr_ids(&member.value, &mut ids);
            }
        }
        let next = ids
            .into_iter()
            .map(|id| id.0)
            .max()
            .map(|id| id.checked_add(1).expect("local ID space exhausted"))
            .unwrap_or(0);
        Self { next }
    }

    pub(super) fn alloc(&mut self) -> LocalId {
        let id = LocalId(self.next);
        self.next = self.next.checked_add(1).expect("local ID space exhausted");
        id
    }
}

pub(super) fn clone_branch(branch: &CaseBranch, fresh: &mut FreshLocals) -> CaseBranch {
    let mut binder_ids = HashSet::new();
    collect_pattern_ids(&branch.pattern, &mut binder_ids);
    collect_expr_ids(&branch.value, &mut binder_ids);
    let mut binder_ids = binder_ids.into_iter().collect::<Vec<_>>();
    binder_ids.sort_by_key(|id| id.0);
    let mapping = binder_ids
        .into_iter()
        .map(|id| (id, fresh.alloc()))
        .collect::<HashMap<_, _>>();
    let mut clone = branch.clone();
    clone.pattern = rename_pattern(clone.pattern, &mapping);
    clone.value = rename_expr(clone.value, &mapping);
    clone.coverage = CaseBranchCoverage::Generated;
    clone
}

pub(super) fn clone_expression(expression: &Expr, fresh: &mut FreshLocals) -> Expr {
    let mut binder_ids = HashSet::new();
    collect_expr_ids(expression, &mut binder_ids);
    let mut binder_ids = binder_ids.into_iter().collect::<Vec<_>>();
    binder_ids.sort_by_key(|id| id.0);
    let mapping = binder_ids
        .into_iter()
        .map(|id| (id, fresh.alloc()))
        .collect::<HashMap<_, _>>();
    rename_expr(expression.clone(), &mapping)
}

mod collect;
mod rename;
use collect::{collect_expr_ids, collect_pattern_ids};
use rename::{rename_expr, rename_pattern};
