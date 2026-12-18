use pleand_evaluation::{Limits, Problem};

use crate::helpers::{program_of, MAIN};
use crate::projects_at_random::Maker;

const START: u64 = 20_261_218;

const PROJECTS: usize = 10_000;

const FAR_MORE_THAN_A_RECURSION_THAT_ENDS_TAKES: Limits = Limits {
    steps: 100_000,
    values: 100_000,
};

#[test]
fn each_recursion_that_is_accepted_ends_and_some_that_are_refused_do_not() {
    let mut maker = Maker::new(START);
    let mut accepted = 0;
    let mut without_end = 0;
    for _ in 0..PROJECTS {
        let (text, calls) = maker.project();
        if calls == 0 {
            continue;
        }
        let (program, of_the_recursion) = program_of(&[(MAIN, &text)]);
        let found = program.evaluated(FAR_MORE_THAN_A_RECURSION_THAT_ENDS_TAKES);
        if of_the_recursion.is_empty() {
            accepted += 1;
            assert!(found.is_ok(), "{text} gave {:?}", found.unwrap_err());
        } else if let Err(faults) = found {
            assert!(
                matches!(
                    faults[0].problem,
                    Problem::MoreSteps(_) | Problem::MoreValues(_)
                ),
                "{text} gave {faults:?}"
            );
            without_end += 1;
        }
    }
    assert!(accepted > 500, "{accepted} recursions were accepted");
    assert!(without_end > 500, "{without_end} recursions had no end");
}
