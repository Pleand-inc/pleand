use crate::families::FAMILIES;
use crate::short_histories::History;

#[test]
fn every_short_history_of_small_states() {
    for (family, count) in FAMILIES {
        let held = family.count_of_the_histories_that(History::assert_that_folding_gives_the_same);
        assert_eq!(held, count);
    }
}
