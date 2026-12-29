use std::time::{Duration, SystemTime};

use crate::carrying::{Carrying, Turn};
use crate::clock::Clock;
use crate::comparison::Group;
use crate::failure::{Failure, LastRequest, WhatBecameOfIt};
use crate::memory::InFlight;
use crate::reading::{AnswerOfAReading, ThingRead, WhatToRead};
use crate::request::{Answer, Kind, Request};
use crate::rows::Assigned;
use crate::there::{Kept, WhatBecameOfAChange};
use crate::write::{NoteOfTheRequest, Write};

const NO_SUCH_THING: &str = "it has no such thing";

pub(crate) enum Stage {
    FindsOut(Box<InFlight>),
    GoesOn {
        due: Option<Box<Write>>,
        last: Option<LastRequest>,
    },
    WritesTheRequestAgain(Box<InFlight>),
    Ends(Box<Ending>),
}

pub(crate) struct Ending {
    failure: Failure,
    note: NoteOfTheRequest,
    last: Option<LastRequest>,
}

pub(crate) enum Purpose {
    FindsOut(Box<InFlight>),
    Compares,
    GoesOn,
}

pub struct Run {
    carrying: Box<Carrying>,
    stage: Stage,
}

pub struct Waiting {
    run: Run,
    time: Duration,
}

pub struct Looking {
    carrying: Box<Carrying>,
    in_flight: Box<InFlight>,
}

pub struct Reading {
    carrying: Box<Carrying>,
    group: Group,
    purpose: Purpose,
}

pub struct Sending {
    carrying: Box<Carrying>,
    in_flight: Box<InFlight>,
    clock: Clock,
}

pub enum Act {
    Wait(Waiting),
    Look(Looking),
    Read(Reading),
    Send(Sending),
    End,
}

fn sends_after_the_write(
    mut carrying: Box<Carrying>,
    in_flight: Box<InFlight>,
) -> Result<Act, Failure> {
    let clock = Clock::started();
    let write = Write {
        request: NoteOfTheRequest::Is(in_flight.note()),
        ..Write::default()
    };
    carrying.write(write, None)?;
    Ok(Act::Send(Sending {
        carrying,
        in_flight,
        clock,
    }))
}

fn finds_out(mut carrying: Box<Carrying>, in_flight: Box<InFlight>) -> Result<Act, Failure> {
    if let Some(time) = carrying.time_until_the_request_is_over()? {
        let stage = Stage::FindsOut(in_flight);
        let run = Run { carrying, stage };
        return Ok(Act::Wait(Waiting { run, time }));
    }
    if in_flight.request.kind() == Kind::Create {
        return Ok(Act::Look(Looking {
            carrying,
            in_flight,
        }));
    }
    let group = Carrying::group_to_find_out(&in_flight);
    if in_flight.request.kind() == Kind::Update && group.names_no_field() {
        return goes_on(carrying, Some(without_the_request()), None);
    }
    Ok(Act::Read(Reading {
        carrying,
        group,
        purpose: Purpose::FindsOut(in_flight),
    }))
}

fn without_the_request() -> Write {
    Write {
        request: NoteOfTheRequest::IsTakenOut,
        ..Write::default()
    }
}

fn goes_on(
    mut carrying: Box<Carrying>,
    due: Option<Write>,
    last: Option<LastRequest>,
) -> Result<Act, Failure> {
    let is_due = due.is_some();
    let mut write = due.unwrap_or_default();
    if let Some(group) = carrying.next_to_compare()? {
        if is_due {
            carrying.write(write, last)?;
        }
        return Ok(Act::Read(Reading {
            carrying,
            group,
            purpose: Purpose::Compares,
        }));
    }
    let clock = Clock::started();
    match carrying.next_turn(&mut write)? {
        Turn::Reads(group) => {
            if is_due || write.holds_rows() {
                carrying.write(write, last)?;
            }
            Ok(Act::Read(Reading {
                carrying,
                group,
                purpose: Purpose::GoesOn,
            }))
        }
        Turn::Sends(in_flight) => {
            write.request = NoteOfTheRequest::Is(in_flight.note());
            carrying.write(write, last)?;
            Ok(Act::Send(Sending {
                carrying,
                in_flight,
                clock,
            }))
        }
        Turn::Fails(failure) => {
            write.has_ended = true;
            carrying.write(write, last)?;
            Err(failure)
        }
        Turn::Ends => {
            write.has_ended = true;
            carrying.write(write, last)?;
            Ok(Act::End)
        }
    }
}

impl Stage {
    pub(crate) fn of_a_start() -> Self {
        Self::GoesOn {
            due: None,
            last: None,
        }
    }

    fn after_a_write(write: Write) -> Self {
        Self::GoesOn {
            due: Some(Box::new(write)),
            last: None,
        }
    }

    fn after_a_failed_reading(failure: Failure) -> Self {
        Self::Ends(Box::new(Ending {
            failure,
            note: NoteOfTheRequest::Stays,
            last: None,
        }))
    }
}

fn after_a_reading(
    carrying: &mut Carrying,
    (group, mut things): (&Group, Vec<Option<ThingRead>>),
    purpose: Purpose,
) -> Stage {
    match purpose {
        Purpose::FindsOut(in_flight) => in_flight.found(carrying, things.pop().flatten().as_ref()),
        Purpose::Compares => {
            carrying.takes((group, things));
            match carrying.compares(group) {
                Ok(()) => Stage::after_a_write(Write::default()),
                Err(failure) => Stage::after_a_failed_reading(failure),
            }
        }
        Purpose::GoesOn => {
            carrying.takes((group, things));
            Stage::after_a_write(Write::default())
        }
    }
}

impl Run {
    pub(crate) fn of(carrying: Box<Carrying>, stage: Stage) -> Self {
        Self { carrying, stage }
    }

    pub fn next(self) -> Result<Act, Failure> {
        let Self {
            mut carrying,
            stage,
        } = self;
        match stage {
            Stage::FindsOut(in_flight) => finds_out(carrying, in_flight),
            Stage::GoesOn { due, last } => goes_on(carrying, due.map(|write| *write), last),
            Stage::WritesTheRequestAgain(in_flight) => sends_after_the_write(carrying, in_flight),
            Stage::Ends(ending) => {
                let Ending {
                    failure,
                    note,
                    last,
                } = *ending;
                let write = Write {
                    has_ended: true,
                    request: note,
                    ..Write::default()
                };
                carrying.write(write, last)?;
                Err(failure)
            }
        }
    }
}

impl Waiting {
    #[must_use]
    pub fn time(&self) -> Duration {
        self.time
    }

    #[must_use]
    pub fn is_over(self) -> Run {
        self.run
    }
}

impl InFlight {
    fn last(&self, what_became_of_it: WhatBecameOfIt) -> LastRequest {
        LastRequest {
            address: self.request.address.clone(),
            kind: self.request.kind(),
            what_became_of_it,
        }
    }

    fn carried_out(self, carrying: &mut Carrying, assigned: Assigned) -> Stage {
        let last = Some(self.last(WhatBecameOfIt::CarriedOut));
        let kept = self.there.written_over_by(&self.request);
        let assigned = (self.request.kind() == Kind::Create).then_some(assigned);
        Stage::GoesOn {
            due: Some(Box::new(carrying.carried_out(self, (assigned, kept)))),
            last,
        }
    }

    fn was_gone_already(self, carrying: &mut Carrying) -> Stage {
        Stage::after_a_write(carrying.carried_out(self, (None, Kept::Nothing)))
    }

    fn found(self, carrying: &mut Carrying, thing: Option<&ThingRead>) -> Stage {
        if self.request.kind() == Kind::Delete {
            return match thing {
                Some(_) => Stage::after_a_write(without_the_request()),
                None => self.carried_out(carrying, Assigned::default()),
            };
        }
        match self.there.what_became_of(&self.request, thing) {
            WhatBecameOfAChange::IsCarriedOut => self.carried_out(carrying, Assigned::default()),
            WhatBecameOfAChange::IsNot(kept) => Stage::after_a_write(Write {
                kept,
                ..without_the_request()
            }),
        }
    }

    fn refused(&self, words: String) -> Stage {
        Stage::Ends(Box::new(Ending {
            failure: Failure::Refused {
                address: self.request.address.clone(),
                kind: self.request.kind(),
                words,
            },
            note: NoteOfTheRequest::IsTakenOut,
            last: Some(self.last(WhatBecameOfIt::Refused)),
        }))
    }

    fn without_an_answer(&self, failure: Failure) -> Stage {
        Stage::Ends(Box::new(Ending {
            failure,
            note: NoteOfTheRequest::Stays,
            last: Some(self.last(WhatBecameOfIt::NotKnown)),
        }))
    }

    fn after(self, answer: Answer, carrying: &mut Carrying) -> Stage {
        match (answer, self.request.kind()) {
            (Answer::CarriedOut(assigned), _) => self.carried_out(carrying, assigned),
            (Answer::NotThere, Kind::Delete) => self.was_gone_already(carrying),
            (Answer::NotThere, Kind::Create | Kind::Update) => {
                self.refused(NO_SUCH_THING.to_owned())
            }
            (Answer::Refused(words), _) => self.refused(words),
            (Answer::NotKnown, kind) => self.without_an_answer(Failure::NotKnown {
                address: self.request.address.clone(),
                kind,
            }),
        }
    }
}

impl Looking {
    #[must_use]
    pub fn request(&self) -> &Request {
        &self.in_flight.request
    }

    #[must_use]
    pub fn since(&self) -> SystemTime {
        self.in_flight.since
    }

    #[must_use]
    pub fn found(self, mut things: Vec<Assigned>) -> Run {
        let mut carrying = self.carrying;
        let count = things.len();
        let stage = match things.pop() {
            None => Stage::after_a_write(without_the_request()),
            Some(assigned) if count == 1 => self.in_flight.carried_out(&mut carrying, assigned),
            Some(_) => {
                let address = self.in_flight.request.address.clone();
                let failure = Failure::MoreThanOneFits { address, count };
                self.in_flight.without_an_answer(failure)
            }
        };
        Run::of(carrying, stage)
    }
}

impl Reading {
    #[must_use]
    pub fn what(&self) -> &WhatToRead {
        &self.group.what
    }

    #[must_use]
    pub fn answered(self, answer: AnswerOfAReading) -> Run {
        let Self {
            mut carrying,
            group,
            purpose,
        } = self;
        let stage = match group.what.read(answer) {
            Ok(things) => after_a_reading(&mut carrying, (&group, things), purpose),
            Err(why) => Stage::after_a_failed_reading(Failure::NotRead {
                target: group.what.target,
                ty: group.what.ty,
                why: Box::new(why),
            }),
        };
        Run::of(carrying, stage)
    }
}

impl Sending {
    #[must_use]
    pub fn request_within_its_time(&self) -> Option<&Request> {
        let is_in_time = self.clock.is_within(self.carrying.limits().to_go_out);
        let age = self.carrying.limits().age_of_a_reading;
        let is_read_in_time = self.in_flight.read_at.is_none_or(|at| at.is_within(age));
        (is_in_time && is_read_in_time).then_some(&self.in_flight.request)
    }

    #[must_use]
    pub fn answered(mut self, answer: Answer) -> Run {
        let stage = self.in_flight.after(answer, &mut self.carrying);
        Run::of(self.carrying, stage)
    }

    #[must_use]
    pub fn did_not_go_out(mut self) -> Run {
        let stage = match self.in_flight.request.kind() {
            Kind::Create => Stage::WritesTheRequestAgain(self.in_flight),
            Kind::Update | Kind::Delete => {
                self.carrying.forget_the_reading_of(&self.in_flight.origin);
                Stage::after_a_write(without_the_request())
            }
        };
        Run::of(self.carrying, stage)
    }
}
