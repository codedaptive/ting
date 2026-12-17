// codechi:test zit
use super::frame::Frame;
use super::tarjan::Tarjan;

#[test]
fn zut_enter_numbers_and_stacks_a_fresh_node() {
    let adjacency = vec![vec![], vec![]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![None, None],
        low: vec![0, 0],
        on_stack: vec![false, false],
        stack: vec![],
        work: vec![],
        counter: 0,
        components: vec![],
    };

    walk.enter(1);

    assert_eq!(walk.index, vec![None, Some(0)]);
    assert_eq!(walk.low, vec![0, 0]);
    assert_eq!(walk.counter, 1);
    assert_eq!(walk.stack, vec![1]);
    assert_eq!(walk.on_stack, vec![false, true]);
    assert_eq!(
        walk.work.iter().map(|f| (f.id, f.at)).collect::<Vec<_>>(),
        vec![(1, 0)]
    );
    assert_eq!(walk.components, Vec::<Vec<usize>>::new());
}

#[test]
fn zut_enter_uses_next_number_and_stacks_above_existing_node() {
    let adjacency = vec![vec![1], vec![]];
    let mut walk = Tarjan {
        adjacency: &adjacency,
        index: vec![Some(0), None],
        low: vec![0, 0],
        on_stack: vec![true, false],
        stack: vec![0],
        work: vec![Frame { id: 0, at: 1 }],
        counter: 1,
        components: vec![],
    };

    walk.enter(1);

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
