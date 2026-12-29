#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) start: usize,
    pub(crate) end: usize,
}

pub(crate) struct Timeline<T> {
    entries: Vec<(usize, Option<T>)>,
}

impl<T> Default for Timeline<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<T> Timeline<T> {
    pub(crate) fn set(&mut self, moment: usize, value: Option<T>) {
        self.entries.push((moment, value));
    }

    pub(crate) fn now(&self) -> Option<&T> {
        self.entries.last().and_then(|(_, value)| value.as_ref())
    }

    pub(crate) fn first_moment(&self) -> Option<usize> {
        self.entries.first().map(|(since, _)| *since)
    }

    fn count_until(&self, moment: usize) -> usize {
        self.entries.partition_point(|(since, _)| *since <= moment)
    }

    pub(crate) fn at(&self, moment: usize) -> Option<&T> {
        let last = self.count_until(moment).checked_sub(1)?;
        let (_, value) = self.entries.get(last)?;
        value.as_ref()
    }

    pub(crate) fn last_value_given_in(&self, step: Step) -> Option<&T> {
        let entries = self.count_until(step.start)..self.count_until(step.end);
        self.entries
            .get(entries)?
            .iter()
            .rev()
            .find_map(|(_, value)| value.as_ref())
    }
}
