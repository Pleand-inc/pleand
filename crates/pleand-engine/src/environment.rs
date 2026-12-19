use std::num::NonZeroUsize;
use std::time::Duration;

use pleand_migrations::{Past, Plan};
use pleand_state::{Address, Environment};

use crate::carrying::Carrying;
use crate::failure::{Failure, RefusedRecords};
use crate::memory::Memory;
use crate::request::Kind;
use crate::run::{Run, Stage};
use crate::store::{HeldRecords, HeldRequest, Store};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub to_go_out: Duration,
    pub on_its_way: Duration,
    pub age_of_a_reading: Duration,
    pub things_of_a_reading: NonZeroUsize,
}

impl Limits {
    #[must_use]
    pub fn of_a_request(self) -> Duration {
        self.to_go_out.saturating_add(self.on_its_way)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastRun {
    None,
    Ended,
    NotEnded { since_its_last_write: Duration },
}

pub struct EnvironmentOfTheRecords {
    store: Store,
    memory: Memory,
    held: Option<HeldRecords>,
    plan: Plan,
    count_of_the_things_ahead: usize,
}

impl EnvironmentOfTheRecords {
    pub fn read(mut store: Store, environment: Environment, past: Past) -> Result<Self, Failure> {
        let mut held = store.records()?;
        if let Some(held) = held.as_ref().filter(|held| held.name != environment.name) {
            return Err(RefusedRecords::OfAnotherEnvironment {
                held: held.name.clone(),
                named: environment.name,
            }
            .into());
        }
        let memory = Memory::of(environment, past, held.as_mut());
        let standing = memory.standing()?;
        memory.keeps_the_accounts()?;
        let plan = memory.plan_from(&standing);
        memory.can_carry_out(&plan)?;
        if let Some(request) = held.as_ref().and_then(|held| held.request.as_ref()) {
            memory.in_flight(request)?;
        }
        Ok(Self {
            store,
            memory,
            held,
            plan,
            count_of_the_things_ahead: standing.count_of_the_things_ahead(),
        })
    }

    #[must_use]
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    #[must_use]
    pub fn count_of_the_things_ahead(&self) -> usize {
        self.count_of_the_things_ahead
    }

    #[must_use]
    pub fn last_run(&self) -> LastRun {
        match &self.held {
            None => LastRun::None,
            Some(held) if held.has_ended => LastRun::Ended,
            Some(held) => LastRun::NotEnded {
                since_its_last_write: held.since_the_write,
            },
        }
    }

    fn held_request(&self) -> Option<&HeldRequest> {
        self.held.as_ref()?.request.as_ref()
    }

    #[must_use]
    pub fn request_without_an_answer(&self) -> Option<(Kind, &Address)> {
        let request = self.held_request()?;
        Some((request.kind, &request.address))
    }

    #[must_use]
    pub fn time_to_wait(&self, limits: Limits) -> Option<Duration> {
        match self.last_run() {
            LastRun::None | LastRun::Ended => None,
            LastRun::NotEnded {
                since_its_last_write,
            } => {
                let left = limits.of_a_request().checked_sub(since_its_last_write)?;
                (!left.is_zero()).then_some(left)
            }
        }
    }

    pub fn begin(mut self, limits: Limits) -> Result<Run, Failure> {
        let in_flight = self
            .held_request()
            .map(|request| self.memory.in_flight(request))
            .transpose()?;
        let number = match &self.held {
            None => {
                let name = self.memory.name_of_the_environment();
                self.store.begin_in_a_new_environment(name)?
            }
            Some(held) => self.store.begin_after(held, limits.of_a_request())?,
        };
        let carrying = Carrying::begun((self.store, number), limits, self.memory);
        let stage = match in_flight {
            Some(in_flight) => Stage::FindsOut(Box::new(in_flight)),
            None => Stage::of_a_start(),
        };
        Ok(Run::of(Box::new(carrying), stage))
    }
}
