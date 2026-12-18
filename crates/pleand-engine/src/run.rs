use std::time::{Duration, SystemTime};

use crate::carrying::{Carrying, ThingThatChanged};
use crate::clock::Clock;
use crate::failure::{Failure, LastRequest, WhatBecameOfIt};
use crate::memory::InFlight;
use crate::request::{Answer, Kind, Request};
use crate::rows::Assigned;
use crate::write::{NoteOfTheRequest, Write};

const NO_SUCH_THING: &str = "it has no such thing";

pub(crate) enum Stage {
    FindsOut(Box<InFlight>),
    GoesOn,
    Writes {
        changed: Box<ThingThatChanged>,
        last: Option<LastRequest>,
    },
    WritesTheRequestAgain(Box<InFlight>),
    Ends(Box<Ending>),
}

pub(crate) struct Ending {
    failure: Failure,
    note: NoteOfTheRequest,
    last: LastRequest,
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

pub struct Sending {
    carrying: Box<Carrying>,
    in_flight: Box<InFlight>,
    clock: Clock,
}

pub enum Act {
    Wait(Waiting),
    Look(Looking),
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
    match in_flight.request.kind() {
        Kind::Create => Ok(Act::Look(Looking {
            carrying,
            in_flight,
        })),
        Kind::Update | Kind::Delete => sends_after_the_write(carrying, in_flight),
    }
}

fn goes_on(
    mut carrying: Box<Carrying>,
    changed: Option<ThingThatChanged>,
    last: Option<LastRequest>,
) -> Result<Act, Failure> {
    let clock = Clock::started();
    let in_flight = carrying.writes_the_next_request_after(changed, last)?;
    Ok(match in_flight {
        Some(in_flight) => Act::Send(Sending {
            carrying,
            in_flight: Box::new(in_flight),
            clock,
        }),
        None => Act::End,
    })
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
            Stage::GoesOn => goes_on(carrying, None, None),
            Stage::Writes { changed, last } => goes_on(carrying, Some(*changed), last),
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
                carrying.write(write, Some(last))?;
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

    fn carried_out(self, assigned: Assigned) -> Stage {
        let last = Some(self.last(WhatBecameOfIt::CarriedOut));
        let mut row = self.row;
        if self.request.kind() == Kind::Create {
            row.assigned = assigned;
        }
        let origin = self.origin;
        Stage::Writes {
            changed: Box::new(ThingThatChanged { origin, row }),
            last,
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
            last: self.last(WhatBecameOfIt::Refused),
        }))
    }

    fn without_an_answer(&self, failure: Failure) -> Stage {
        Stage::Ends(Box::new(Ending {
            failure,
            note: NoteOfTheRequest::Stays,
            last: self.last(WhatBecameOfIt::NotKnown),
        }))
    }

    fn after(self, answer: Answer) -> Stage {
        match (answer, self.request.kind()) {
            (Answer::CarriedOut(assigned), _) => self.carried_out(assigned),
            (Answer::NotThere, Kind::Delete) => self.carried_out(Assigned::default()),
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
        let count = things.len();
        let stage = match things.pop() {
            None => Stage::GoesOn,
            Some(assigned) if count == 1 => self.in_flight.carried_out(assigned),
            Some(_) => {
                let address = self.in_flight.request.address.clone();
                let failure = Failure::MoreThanOneFits { address, count };
                self.in_flight.without_an_answer(failure)
            }
        };
        Run::of(self.carrying, stage)
    }
}

impl Sending {
    #[must_use]
    pub fn request_within_its_time(&self) -> Option<&Request> {
        let is_in_time = self.clock.is_within(self.carrying.times().to_go_out);
        is_in_time.then_some(&self.in_flight.request)
    }

    #[must_use]
    pub fn answered(self, answer: Answer) -> Run {
        Run::of(self.carrying, self.in_flight.after(answer))
    }

    #[must_use]
    pub fn did_not_go_out(self) -> Run {
        Run::of(self.carrying, Stage::WritesTheRequestAgain(self.in_flight))
    }
}
