// codechi:test zit
use super::frame::Frame;
use super::tarjan::Tarjan;

#[test]
fn zut_finish_root_emits_component_in_pop_order_and_clears_members() {
    let adjacency = vec![vec![1], vec![2], vec![3], vec![1]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), Some(1), Some(2), Some(3)],
        low: vec![0, 1, 1, 1],
        on_stack: vec![true, true, true, true],
        stack: vec![0, 1, 2, 3],
        work: vec![Frame { id: 0, at: 1 }, Frame { id: 1, at: 1 }],
        counter: 4,
        components: vec![vec![4]],
    };

    walk.finish();

    assert_eq!(walk.index, vec![Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(walk.low, vec![0, 1, 1, 1]);
    assert_eq!(walk.counter, 4);
    assert_eq!(walk.stack, vec![0]);
    assert_eq!(walk.on_stack, vec![true, false, false, false]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(0, 1)]
    );
    assert_eq!(walk.components, vec![vec![4], vec![3, 2, 1]]);
}

#[test]
fn zut_finish_non_root_passes_low_link_to_parent_without_emitting() {
    let adjacency = vec![vec![1], vec![2], vec![0]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), Some(1), Some(2)],
        low: vec![0, 1, 0],
        on_stack: vec![true, true, true],
        stack: vec![0, 1, 2],
        work: vec![
            Frame { id: 0, at: 1 },
            Frame { id: 1, at: 1 },
            Frame { id: 2, at: 1 },
        ],
        counter: 3,
        components: vec![],
    };

    walk.finish();

    assert_eq!(walk.index, vec![Some(0), Some(1), Some(2)]);
    assert_eq!(walk.low, vec![0, 0, 0]);
    assert_eq!(walk.counter, 3);
    assert_eq!(walk.stack, vec![0, 1, 2]);
    assert_eq!(walk.on_stack, vec![true, true, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(0, 1), (1, 1)]
    );
    assert_eq!(walk.components, Vec::<Vec<usize>>::new());
}

#[test]
fn zut_finish_with_empty_work_stack_changes_nothing() {
    let adjacency = vec![vec![], vec![]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), Some(1)],
        low: vec![0, 1],
        on_stack: vec![false, true],
        stack: vec![1],
        work: vec![],
        counter: 2,
        components: vec![vec![0]],
    };

    walk.finish();

    assert_eq!(walk.index, vec![Some(0), Some(1)]);
    assert_eq!(walk.low, vec![0, 1]);
    assert_eq!(walk.counter, 2);
    assert_eq!(walk.stack, vec![1]);
    assert_eq!(walk.on_stack, vec![false, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        Vec::<(usize, usize)>::new()
    );
    assert_eq!(walk.components, vec![vec![0]]);
}
