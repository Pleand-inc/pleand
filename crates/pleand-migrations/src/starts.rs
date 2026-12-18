use std::collections::HashMap;

use pleand_state::Address;

use crate::lives::Lives;

#[derive(Debug, Clone, Default)]
pub(crate) struct Starts {
    common: usize,
    ahead: HashMap<usize, usize>,
    ahead_at: HashMap<Address, Vec<usize>>,
}

impl Starts {
    pub(crate) fn at(common: usize) -> Self {
        Self {
            common,
            ..Self::default()
        }
    }

    pub(crate) fn put_ahead(&mut self, lives: &Lives, (id, start): (usize, usize)) {
        self.ahead.insert(id, start);
        let address = lives.life(id).and_then(|life| life.addresses.at(start));
        if let Some(address) = address {
            self.ahead_at.entry(address.clone()).or_default().push(id);
        }
    }

    pub(crate) fn common(&self) -> usize {
        self.common
    }

    pub(crate) fn count_of_the_ahead(&self) -> usize {
        self.ahead.len()
    }

    pub(crate) fn of(&self, id: usize) -> usize {
        self.ahead.get(&id).copied().unwrap_or(self.common)
    }

    pub(crate) fn furthest(&self) -> usize {
        self.ahead.values().copied().max().unwrap_or(self.common)
    }

    pub(crate) fn ids_at(&self, lives: &Lives, address: &Address) -> Vec<usize> {
        let ahead = self.ahead_at.get(address).cloned().unwrap_or_default();
        lives
            .id_at(address, self.common)
            .filter(|id| !self.ahead.contains_key(id))
            .into_iter()
            .chain(ahead)
            .collect()
    }
}
