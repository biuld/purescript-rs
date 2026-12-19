use super::*;
use crate::mir::Terminator;
use crate::types::ValueId;
use psrs_span::TextRange;

fn span() -> TextRange {
    TextRange::new(0, 1)
}

fn block(id: u32, parameters: Vec<u32>, terminator: Terminator) -> BasicBlock {
    BasicBlock {
        id: BlockId(id),
        parameters: parameters.into_iter().map(ValueId).collect(),
        instructions: Vec::new(),
        terminator: Some(terminator),
    }
}

fn branch(then_block: u32, else_block: u32) -> Terminator {
    Terminator::Branch {
        condition: ValueId(0),
        then_block: BlockId(then_block),
        else_block: BlockId(else_block),
        span: span(),
    }
}

fn jump(target: u32) -> Terminator {
    Terminator::Jump {
        target: BlockId(target),
        arguments: Vec::new(),
        span: span(),
    }
}

fn return_empty() -> Terminator {
    Terminator::Return {
        value: ValueId(0),
        span: span(),
    }
}

#[test]
fn derives_a_diamond_join_from_the_edges() {
    let blocks = vec![
        block(0, vec![], branch(1, 2)),
        block(1, vec![], jump(3)),
        block(2, vec![], jump(3)),
        block(3, vec![7], return_empty()),
    ];
    assert_eq!(
        common_join(&blocks, &[BlockId(1), BlockId(2)]),
        Some(BlockId(3))
    );
}

#[test]
fn derives_the_nearest_common_join() {
    // B0 -> {B1, B2}; B1 -> {B3, B4} -> B5; B2 -> B6; B5 -> B6.
    // The inner join B5 is not reachable from B2, so the outer join is B6.
    let blocks = vec![
        block(0, vec![], branch(1, 2)),
        block(1, vec![], branch(3, 4)),
        block(2, vec![], jump(6)),
        block(3, vec![], jump(5)),
        block(4, vec![], jump(5)),
        block(5, vec![8], jump(6)),
        block(6, vec![9], return_empty()),
    ];
    assert_eq!(
        common_join(&blocks, &[BlockId(3), BlockId(4)]),
        Some(BlockId(5))
    );
    assert_eq!(
        common_join(&blocks, &[BlockId(1), BlockId(2)]),
        Some(BlockId(6))
    );
}

#[test]
fn reports_no_join_when_arms_terminate_independently() {
    let blocks = vec![
        block(0, vec![], branch(1, 2)),
        block(1, vec![], return_empty()),
        block(2, vec![], return_empty()),
    ];
    assert_eq!(common_join(&blocks, &[BlockId(1), BlockId(2)]), None);
}

#[test]
fn dominance_matches_path_removal_for_cycles_and_region_boundaries() {
    fn paths_without(
        function: &Function,
        stop: Option<BlockId>,
        removed: Option<BlockId>,
    ) -> HashSet<BlockId> {
        let mut seen = HashSet::new();
        let mut pending = vec![function.entry];
        while let Some(id) = pending.pop() {
            if Some(id) == stop || Some(id) == removed || !seen.insert(id) {
                continue;
            }
            let block = function.blocks.iter().find(|b| b.id == id).unwrap();
            pending.extend(successors(block.terminator.as_ref().unwrap()));
        }
        seen
    }

    let mut seed = 17_u64;
    for sample in 0..128 {
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 32) as u32
        };
        let mut blocks = (0..7)
            .map(|index| {
                let choice = next();
                let terminator = if choice % 4 == 0 {
                    return_empty()
                } else {
                    branch(3 + 7 * (next() % 7), 3 + 7 * (next() % 7))
                };
                block(3 + 7 * index, Vec::new(), terminator)
            })
            .collect::<Vec<_>>();
        blocks.reverse();
        let function = Function {
            id: crate::types::FunctionId(0),
            symbol: psrs_hir::SymbolId::new(psrs_hir::ModuleId(0), 0),
            name: "graph".into(),
            parameters: vec![ValueId(0)],
            values: vec![crate::types::ValueDecl {
                id: ValueId(0),
                ty: crate::types::ValueType::Boolean,
            }],
            entry: BlockId(3),
            blocks,
            result: ValueId(0),
            result_type: crate::types::ValueType::Boolean,
            frame_weight: 0,
            span: span(),
        };
        for stop in [None, Some(BlockId(24)), Some(function.entry)] {
            let reachable = paths_without(&function, stop, None);
            let actual = dominators_from(&function, function.entry, stop);
            assert_eq!(actual.keys().copied().collect::<HashSet<_>>(), reachable);
            for target in &reachable {
                let expected = reachable
                    .iter()
                    .copied()
                    .filter(|candidate| {
                        !paths_without(&function, stop, Some(*candidate)).contains(target)
                    })
                    .collect::<HashSet<_>>();
                assert_eq!(actual[target], expected, "sample {sample}, stop {stop:?}");
            }
        }
    }
}
