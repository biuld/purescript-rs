//! CFG reachability and terminator simplification.

use super::constants;
use crate::mir::{BasicBlock, BlockId, Module, Terminator};
use std::collections::{HashMap, HashSet, VecDeque};

pub(super) fn prune_unreachable(module: &mut Module) -> bool {
    let mut changed = false;
    for function in &mut module.functions {
        let reachable = reachable_blocks_with_unwind(function);
        let original_len = function.blocks.len();
        function
            .blocks
            .retain(|block| reachable.contains(&block.id));
        changed |= function.blocks.len() != original_len;
    }
    changed
}

pub(super) fn simplify_terminators(module: &mut Module) -> bool {
    let mut changed = false;
    for function in &mut module.functions {
        // All decisions below read the same unchanged function. Analyze it at
        // most once, before applying any collected terminator rewrites.
        let rewrites = {
            let facts = std::cell::OnceCell::new();
            function
                .blocks
                .iter()
                .filter_map(|block| {
                    let terminator = block.terminator.as_ref()?;
                    let (target, span) = match terminator {
                        Terminator::Branch {
                            condition,
                            then_block,
                            else_block,
                            span,
                            ..
                        } => {
                            let target = if then_block == else_block {
                                Some(*then_block)
                            } else {
                                facts
                                    .get_or_init(|| constants::scalar_facts(function))
                                    .boolean(*condition)
                                    .map(
                                        |condition| {
                                            if condition { *then_block } else { *else_block }
                                        },
                                    )
                            }?;
                            (target, *span)
                        }
                        Terminator::Switch {
                            value,
                            cases,
                            default,
                            span,
                        } => {
                            let value = facts
                                .get_or_init(|| constants::scalar_facts(function))
                                .integer(*value)?;
                            let target = cases
                                .iter()
                                .find_map(|(case, target)| (*case == value).then_some(*target))
                                .unwrap_or(*default);
                            (target, *span)
                        }
                        Terminator::Trap { .. }
                        | Terminator::Return { .. }
                        | Terminator::Jump { .. }
                        | Terminator::ThrowRef { .. }
                        | Terminator::Throw { .. }
                        | Terminator::Try { .. }
                        | Terminator::ReturnCall { .. }
                        | Terminator::ReturnCallRef { .. } => return None,
                    };
                    Some((block.id, (target, span)))
                })
                .collect::<HashMap<_, _>>()
        };
        for block in &mut function.blocks {
            if let Some((target, span)) = rewrites.get(&block.id) {
                block.terminator = Some(Terminator::Jump {
                    target: *target,
                    arguments: Vec::new(),
                    span: *span,
                });
                changed = true;
            }
        }
    }
    changed
}

pub(super) fn reachable_blocks(entry: BlockId, blocks: &[BasicBlock]) -> HashSet<BlockId> {
    reachable_with(entry, blocks, successors)
}

/// Reachability over the CFG that includes unwind edges: a `Try`'s clause
/// handlers and a `Throw`'s named handler receive control without a normal
/// edge. Analyses that read a block's incoming values or write its contents
/// must see handlers, or they mistake catch-path joins for single-predecessor
/// blocks.
pub(super) fn reachable_blocks_with_unwind(function: &crate::mir::Function) -> HashSet<BlockId> {
    // Optimization is entered only after MIR verification. Structural edits
    // preserve region ownership and are verified again before publication.
    let graph = crate::mir::unwind::UnwindGraph::new(function, "P10 MIR optimization")
        .expect("optimization consumes verified exception regions");
    let mut seen = HashSet::new();
    let mut pending = vec![function.entry];
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            pending.extend(graph.successors(id).iter().copied());
        }
    }
    seen
}

fn reachable_with(
    entry: BlockId,
    blocks: &[BasicBlock],
    edges: impl Fn(&Terminator) -> Vec<BlockId>,
) -> HashSet<BlockId> {
    let by_id = blocks
        .iter()
        .map(|block| (block.id, block))
        .collect::<HashMap<_, _>>();
    let mut reachable = HashSet::new();
    let mut queue = VecDeque::from([entry]);
    while let Some(id) = queue.pop_front() {
        if !reachable.insert(id) {
            continue;
        }
        let Some(block) = by_id.get(&id) else {
            continue;
        };
        if let Some(terminator) = &block.terminator {
            for successor in edges(terminator) {
                queue.push_back(successor);
            }
        }
    }
    reachable
}

pub(super) fn successors(terminator: &Terminator) -> Vec<BlockId> {
    crate::mir::cfg::successors(terminator)
}
