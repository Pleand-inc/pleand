use std::collections::HashSet;

use crate::lives::{Life, Lives};
use crate::timeline::Step;

impl Life {
    fn keeps_a_value_that_the_step_gave(&self, step: Step) -> bool {
        self.fields.iter().any(|(_, values)| {
            values.at(step.end).is_none()
                && values
                    .last_value_given_in(step)
                    .is_some_and(|last| values.at(step.start) != Some(last))
        })
    }
}

impl Lives {
    pub(crate) fn steps_after(&self, moment: usize) -> Vec<Step> {
        let mut steps = Vec::new();
        let mut start = moment;
        while start < self.moment() {
            let step = self.step_from(start);
            start = step.end;
            steps.push(step);
        }
        steps
    }

    fn step_from(&self, start: usize) -> Step {
        let mut dividing = HashSet::new();
        let mut longest = Step {
            start,
            end: start + 1,
        };
        for end in start + 1..=self.moment() {
            let step = Step { start, end };
            for id in self.whose_division_may_change_at_the_end_of(step) {
                if self.divides(step, id) {
                    dividing.insert(id);
                } else {
                    dividing.remove(&id);
                }
            }
            if dividing.is_empty() {
                longest = step;
            }
        }
        longest
    }

    fn whose_division_may_change_at_the_end_of(&self, step: Step) -> Vec<usize> {
        let named = self.named_by_the_migration_before(step.end);
        let at_the_addresses_of_the_named = named
            .iter()
            .filter_map(|id| self.life(*id))
            .flat_map(|life| [step.end - 1, step.end].map(|moment| life.addresses.at(moment)))
            .flatten()
            .filter_map(|address| self.id_at(address, step.start));
        named
            .iter()
            .copied()
            .chain(at_the_addresses_of_the_named)
            .collect()
    }

    fn divides(&self, step: Step, id: usize) -> bool {
        let Some(life) = self.life(id) else {
            return false;
        };
        match (life.addresses.at(step.start), life.addresses.at(step.end)) {
            (_, Some(_)) => life.keeps_a_value_that_the_step_gave(step),
            (Some(address), None) => self.id_at(address, step.end).is_some(),
            (None, None) => false,
        }
    }
}
