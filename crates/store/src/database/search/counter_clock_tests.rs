// codechi:test zit
mod integration {
    use super::super::counter_clock::counter_clock;

    #[test]
    fn starts_from_the_clock_in_microseconds_and_stamps_milliseconds() {
        let (start, updated_at) = counter_clock();
        assert!(start > 1_790_000_000_000_000, "{start}");
        assert_eq!(updated_at, i64::try_from(start / 1_000).unwrap());
    }
}
