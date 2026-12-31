// codechi:test zit
use super::frame::Frame;
use super::tarjan::Tarjan;

#[test]
fn zut_step_enters_unvisited_target_and_advances_frame() {
    let adjacency = vec![vec![1], vec![]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), None],
        low: vec![0, 0],
        on_stack: vec![true, false],
        stack: vec![0],
        work: vec![Frame { id: 0, at: 0 }],
        counter: 1,
        components: vec![],
    };

    walk.step();

    assert_eq!(walk.index, vec![Some(0), Some(1)]);
    assert_eq!(walk.low, vec![0, 1]);
    assert_eq!(walk.counter, 2);
    assert_eq!(walk.stack, vec![0, 1]);
    assert_eq!(walk.on_stack, vec![true, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(0, 1), (1, 0)]
    );
    assert_eq!(walk.components, Vec::<Vec<usize>>::new());
}

#[test]
fn zut_step_lowers_low_link_to_on_stack_targets_index() {
    let adjacency = vec![vec![1], vec![2], vec![1]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), Some(1), Some(2)],
        low: vec![0, 0, 2],
        on_stack: vec![true, true, true],
        stack: vec![0, 1, 2],
        work: vec![
            Frame { id: 0, at: 1 },
            Frame { id: 1, at: 1 },
            Frame { id: 2, at: 0 },
        ],
        counter: 3,
        components: vec![],
    };

    walk.step();

    assert_eq!(walk.index, vec![Some(0), Some(1), Some(2)]);
    assert_eq!(walk.low, vec![0, 0, 1]);
    assert_eq!(walk.counter, 3);
    assert_eq!(walk.stack, vec![0, 1, 2]);
    assert_eq!(walk.on_stack, vec![true, true, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(0, 1), (1, 1), (2, 1)]
    );
    assert_eq!(walk.components, Vec::<Vec<usize>>::new());
}

#[test]
fn zut_step_ignores_finished_target_except_for_advancing_frame() {
    let adjacency = vec![vec![], vec![0]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), Some(1)],
        low: vec![0, 1],
        on_stack: vec![false, true],
        stack: vec![1],
        work: vec![Frame { id: 1, at: 0 }],
        counter: 2,
        components: vec![vec![0]],
    };

    walk.step();

    assert_eq!(walk.index, vec![Some(0), Some(1)]);
    assert_eq!(walk.low, vec![0, 1]);
    assert_eq!(walk.counter, 2);
    assert_eq!(walk.stack, vec![1]);
    assert_eq!(walk.on_stack, vec![false, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(1, 1)]
    );
    assert_eq!(walk.components, vec![vec![0]]);
}

#[test]
fn zut_step_finishes_frame_when_targets_are_exhausted() {
    let adjacency = vec![vec![0]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0)],
        low: vec![0],
        on_stack: vec![true],
        stack: vec![0],
        work: vec![Frame { id: 0, at: 1 }],
        counter: 1,
        components: vec![],
    };

    walk.step();

    assert_eq!(walk.index, vec![Some(0)]);
    assert_eq!(walk.low, vec![0]);
    assert_eq!(walk.counter, 1);
    assert_eq!(walk.stack, Vec::<usize>::new());
    assert_eq!(walk.on_stack, vec![false]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        Vec::<(usize, usize)>::new()
    );
    assert_eq!(walk.components, vec![vec![0]]);
}
