use index_pool_memory::{Event, Events};
use std::time::Duration;

#[test]
fn pool_contract() {
    let mut events = Events {
        budgets: vec![Some(Duration::from_millis(20)), Some(Duration::ZERO)],
        stop_at: Some(1),
        ..Events::default()
    };
    index_pool_api::contracts::check(
        &mut events,
        |events, value| {
            let Some(Event::Abandoned(item, after)) = events.log.last() else { panic!("missing abandonment") };
            assert_eq!(*value, usize::MAX - item);
            (*item, *after)
        },
        |events| {
            let mut handed = 0;
            events.log.iter().filter_map(|event| match *event {
                Event::Arrived(i) | Event::Late(i, _) => Some((handed, i)),
                Event::Take(i, result) => {
                    assert_eq!(result, usize::MAX - i);
                    handed += 1;
                    Some((handed, i))
                }
                _ => None,
            }).collect()
        },
    );
    assert!(events.log.contains(&Event::Late(0, Duration::from_millis(20))));
    assert!(events.log.contains(&Event::Late(1, Duration::ZERO)));
}
