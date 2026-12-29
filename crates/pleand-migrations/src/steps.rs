use std::collections::HashSet;

use crate::folding::Folding;
use crate::lives::{Life, Lives};
use crate::starts::Starts;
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

impl Folding {
    fn divides(&self, lives: &Lives, id: usize) -> bool {
        let Some(life) = lives.life(id) else {
            return false;
        };
        let step = self.step_of(id);
        match (life.addresses.at(step.start), life.addresses.at(step.end)) {
            (_, Some(_)) => life.keeps_a_value_that_the_step_gave(step),
            (Some(address), None) => lives.id_at(address, step.end).is_some(),
            (None, None) => false,
        }
    }

    fn whose_division_may_change_at_the_end(&self, lives: &Lives) -> Vec<usize> {
        let named = lives.named_by_the_migration_before(self.end);
        let at_the_addresses_of_the_named = named
            .iter()
            .filter_map(|id| lives.life(*id))
            .flat_map(|life| [self.end - 1, self.end].map(|moment| life.addresses.at(moment)))
            .flatten()
            .flat_map(|address| self.starts.ids_at(lives, address));
        named
            .iter()
            .copied()
            .chain(at_the_addresses_of_the_named)
            .collect()
    }

    fn longest_from(starts: Starts, lives: &Lives) -> Self {
        let shortest = starts.furthest().max(starts.common() + 1);
        let mut longest = shortest;
        let mut dividing = HashSet::new();
        let mut folding = Self {
            end: starts.common(),
            starts,
        };
        while folding.end < lives.moment() {
            folding.end += 1;
            for id in folding.whose_division_may_change_at_the_end(lives) {
                if folding.divides(lives, id) {
                    dividing.insert(id);
                } else {
                    dividing.remove(&id);
                }
            }
            if dividing.is_empty() && folding.end > shortest {
                longest = folding.end;
            }
        }
        folding.end = longest;
        folding
    }
}

impl Lives {
    pub(crate) fn foldings_from(&self, starts: &Starts) -> Vec<Folding> {
        let mut foldings = Vec::new();
        let mut starts = starts.clone();
        while starts.common() < self.moment() {
            let folding = Folding::longest_from(starts, self);
            starts = Starts::at(folding.end);
            foldings.push(folding);
        }
        foldings
    }
}
