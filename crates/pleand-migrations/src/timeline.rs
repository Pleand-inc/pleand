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

    fn entries_until(&self, moment: usize) -> &[(usize, Option<T>)] {
        let count = self.entries.partition_point(|(since, _)| *since <= moment);
        self.entries.get(..count).unwrap_or_default()
    }

    pub(crate) fn at(&self, moment: usize) -> Option<&T> {
        let (_, value) = self.entries_until(moment).last()?;
        value.as_ref()
    }

    pub(crate) fn last_value_given_in(&self, step: Step) -> Option<&T> {
        self.entries_until(step.end)
            .iter()
            .rev()
            .take_while(|(since, _)| *since > step.start)
            .find_map(|(_, value)| value.as_ref())
    }
}
