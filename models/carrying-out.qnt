module carryingOut {
  const NOTES_A_REQUEST_BEFORE_IT_GOES_OUT: bool
  const LOOKS_FOR_WHAT_WAS_MADE: bool
  const WAITS_FOR_A_LATE_REQUEST: bool
  const SENDS_ONLY_WITHIN_THE_TIME: bool
  const ASKS_FOR_ITS_NUMBER: bool
  const KEEPS_THE_ORDER: bool

  type Kind = Making | Change | Deletion
  type Request = { thing: str, kind: Kind, value: int, until: int }
  type Note = NoRequest | Requested(Request)
  type Phase =
    | Idle
    | FindsOut
    | Looked(bool)
    | Writes
    | Sends(Request)
    | Answered(Request)
    | Refused
    | WithoutAnAnswer
  type Run = { phase: Phase, number: int, until: int, age: int }
  type Held = { copies: int, value: int }
  type Records = {
    number: int,
    hasEnded: bool,
    last: int,
    ahead: str -> int,
    made: Set[str],
    request: Note,
  }

  pure val THINGS: Set[str] = Set("category", "product")
  pure val RUNS: Set[str] = Set("one", "two")
  pure val VALUES: Set[int] = Set(0, 1, 2)
  pure val MOST_MIGRATIONS: int = 2
  pure val MOST_FAULTS: int = 3
  pure val MOST_RUNS: int = 3
  pure val TIME_TO_GO_OUT: int = 1
  pure val TIME_ON_ITS_WAY: int = 1
  pure val TIME_OF_A_REQUEST: int = TIME_TO_GO_OUT + TIME_ON_ITS_WAY + 1
  pure val NOT_AHEAD: int = -1

  pure val STATES: Set[str -> int] =
    THINGS.setOfMaps(VALUES).filter(state => state.get("product") > 0 implies state.get("category") > 0)

  pure val NOTHING_AHEAD: str -> int = THINGS.mapBy(_ => NOT_AHEAD)

  var migrations: List[str -> int]
  var records: Records
  var runs: str -> Run
  var service: str -> Held
  var late: Note
  var sinceTheWrite: int
  var sinceTheRequest: int
  var sinceItLeft: int
  var faults: int
  var everyGoodEndWasRight: bool
  var everyOrderWasRight: bool

  def count: int = migrations.length() - 1
  def wanted(thing: str, moment: int): int = migrations[moment].get(thing)

  def valueIn(held: Records, thing: str): int =
    if (not(thing.in(held.made))) 0
    else wanted(thing, if (held.ahead.get(thing) == NOT_AHEAD) held.last else held.ahead.get(thing))

  def isLeft(held: Records, thing: str, until: int): bool = held.valueIn(thing) != wanted(thing, until)

  def requestFor(held: Records, thing: str, until: int): Request = {
    thing: thing,
    kind:
      if (held.valueIn(thing) == 0) Making
      else if (wanted(thing, until) == 0) Deletion
      else Change,
    value: wanted(thing, until),
    until: until,
  }

  pure def rankOf(request: Request): int = match request.kind {
    | Making => if (request.thing == "category") 0 else 1
    | Change => if (request.thing == "category") 2 else 3
    | Deletion => if (request.thing == "product") 4 else 5
  }

  def requestsLeft(held: Records, until: int): Set[Request] =
    THINGS.filter(thing => held.isLeft(thing, until)).map(thing => held.requestFor(thing, until))

  def mayBeNext(held: Records, until: int): Set[Request] = {
    val left = held.requestsLeft(until)
    left.filter(request => KEEPS_THE_ORDER implies left.forall(other => rankOf(request) <= rankOf(other)))
  }

  pure def withTheResultOf(held: Records, request: Request): Records = {
    ...held,
    made: if (request.kind == Deletion) held.made.exclude(Set(request.thing)) else held.made.union(Set(request.thing)),
    ahead: held.ahead.set(request.thing, request.until),
  }

  pure def after(held: Held, request: Request): Held = match request.kind {
    | Making => { copies: if (held.copies >= 2) 2 else held.copies + 1, value: request.value }
    | Change => { ...held, value: request.value }
    | Deletion => { copies: 0, value: 0 }
  }

  def comesOutOfOrder(request: Request): bool = match request.kind {
    | Making => request.thing == "product" and service.get("category").copies == 0
    | Change => service.get(request.thing).copies == 0
    | Deletion => request.thing == "category" and service.get("product").copies > 0
  }

  def serviceAfter(request: Request): str -> Held =
    if (comesOutOfOrder(request)) service
    else service.set(request.thing, service.get(request.thing).after(request))

  def isTheLast(who: str): bool = ASKS_FOR_ITS_NUMBER implies runs.get(who).number == records.number

  def goesTo(who: str, phase: Phase): str -> Run = runs.set(who, { ...runs.get(who), phase: phase })

  def sends(who: str, request: Request): str -> Run =
    runs.set(who, { ...runs.get(who), phase: Sends(request), age: 0 })

  action theFilesStay = migrations' = migrations

  action theServiceStays = all { service' = service, late' = late, sinceItLeft' = sinceItLeft }

  action theRecordsStay = all {
    records' = records, sinceTheWrite' = sinceTheWrite, sinceTheRequest' = sinceTheRequest,
  }

  action noFault = faults' = faults

  action theVerdictsStay = all {
    everyGoodEndWasRight' = everyGoodEndWasRight,
    everyOrderWasRight' = everyOrderWasRight,
  }

  action init = all {
    nondet first = STATES.oneOf()
    migrations' = [THINGS.mapBy(_ => 0), first],
    records' = {
      number: 0, hasEnded: true, last: 0, ahead: NOTHING_AHEAD, made: Set(), request: NoRequest,
    },
    runs' = RUNS.mapBy(_ => { phase: Idle, number: 0, until: 0, age: TIME_TO_GO_OUT }),
    service' = THINGS.mapBy(_ => { copies: 0, value: 0 }),
    late' = NoRequest,
    sinceTheWrite' = TIME_OF_A_REQUEST,
    sinceTheRequest' = TIME_OF_A_REQUEST,
    sinceItLeft' = TIME_OF_A_REQUEST,
    faults' = 0,
    everyGoodEndWasRight' = true,
    everyOrderWasRight' = true,
  }

  action merge = all {
    count < MOST_MIGRATIONS,
    nondet state = STATES.oneOf()
    all {
      THINGS.forall(thing =>
        (wanted(thing, count) == 0 and state.get(thing) > 0)
          implies 0.to(count).forall(moment => wanted(thing, moment) == 0)),
      migrations' = migrations.append(state),
    },
    theServiceStays, theRecordsStay, noFault, theVerdictsStay,
    runs' = runs,
  }

  action begin(who: str): bool = all {
    runs.get(who).phase == Idle,
    records.number < MOST_RUNS,
    WAITS_FOR_A_LATE_REQUEST implies (records.hasEnded or sinceTheWrite >= TIME_OF_A_REQUEST),
    records' = { ...records, number: records.number + 1, hasEnded: false },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = runs.set(who, {
      phase: if (records.request == NoRequest) Writes else FindsOut,
      number: records.number + 1,
      until: count,
      age: TIME_TO_GO_OUT,
    }),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action look(who: str): bool = all {
    runs.get(who).phase == FindsOut,
    WAITS_FOR_A_LATE_REQUEST implies sinceTheRequest >= TIME_OF_A_REQUEST,
    match records.request {
      | Requested(request) => all {
          request.kind == Making,
          runs' = who.goesTo(Looked(LOOKS_FOR_WHAT_WAS_MADE and service.get(request.thing).copies > 0)),
        }
      | NoRequest => all { false, runs' = runs }
    },
    theFilesStay, theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  action isReplaced(who: str): bool = all {
    not(isTheLast(who)),
    runs' = who.goesTo(Idle),
    theFilesStay, theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  action writesTheRequest(who: str, held: Records, request: Request): bool = all {
    isTheLast(who),
    records' = { ...held, request: if (NOTES_A_REQUEST_BEFORE_IT_GOES_OUT) Requested(request) else NoRequest },
    sinceTheWrite' = 0,
    sinceTheRequest' = 0,
    runs' = who.sends(request),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action writesTheEnd(who: str, held: Records): bool = all {
    isTheLast(who),
    records' = {
      ...held, hasEnded: true, last: runs.get(who).until, ahead: NOTHING_AHEAD, request: NoRequest,
    },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = who.goesTo(Idle),
    everyGoodEndWasRight' = (everyGoodEndWasRight and THINGS.forall(thing => {
      val value = wanted(thing, runs.get(who).until)
      service.get(thing) == { copies: if (value == 0) 0 else 1, value: value }
    })),
    everyOrderWasRight' = everyOrderWasRight,
    theFilesStay, theServiceStays, noFault,
  }

  action writesWhatFollows(who: str, held: Records): bool =
    if (held.requestsLeft(runs.get(who).until) == Set()) who.writesTheEnd(held)
    else {
      nondet request = held.mayBeNext(runs.get(who).until).oneOf()
      who.writesTheRequest(held, request)
    }

  action writesThatItEnded(who: str, held: Records): bool = all {
    isTheLast(who),
    records' = { ...held, hasEnded: true },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = who.goesTo(Idle),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action nothingToWrite(who: str): bool = all {
    false,
    runs' = runs,
    theFilesStay, theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  action writesWhatItKnows(who: str): bool = match runs.get(who).phase {
    | Writes => who.writesWhatFollows(records)
    | Answered(request) => who.writesWhatFollows(records.withTheResultOf(request))
    | Looked(isThere) => match records.request {
        | Requested(request) => who.writesWhatFollows(if (isThere) records.withTheResultOf(request) else records)
        | NoRequest => who.nothingToWrite()
      }
    | FindsOut => match records.request {
        | Requested(request) => all {
            request.kind != Making,
            WAITS_FOR_A_LATE_REQUEST implies sinceTheRequest >= TIME_OF_A_REQUEST,
            who.writesTheRequest(records, request),
          }
        | NoRequest => who.nothingToWrite()
      }
    | Sends(request) => all {
        SENDS_ONLY_WITHIN_THE_TIME and runs.get(who).age >= TIME_TO_GO_OUT,
        who.writesTheRequest(records, request),
      }
    | Refused => who.writesThatItEnded({ ...records, request: NoRequest })
    | WithoutAnAnswer => who.writesThatItEnded(records)
    | Idle => who.nothingToWrite()
  }

  def isAboutToWrite(who: str): bool = match runs.get(who).phase {
    | Idle => false
    | FindsOut => WAITS_FOR_A_LATE_REQUEST implies sinceTheRequest >= TIME_OF_A_REQUEST
    | Sends(_) => SENDS_ONLY_WITHIN_THE_TIME and runs.get(who).age >= TIME_TO_GO_OUT
    | _ => true
  }

  action write(who: str): bool = all {
    isAboutToWrite(who),
    if (isTheLast(who)) who.writesWhatItKnows() else who.isReplaced(),
  }

  def requestToSend(who: str): Note = match runs.get(who).phase {
    | Sends(request) =>
        if (SENDS_ONLY_WITHIN_THE_TIME implies runs.get(who).age < TIME_TO_GO_OUT) Requested(request) else NoRequest
    | _ => NoRequest
  }

  action answer(who: str): bool = match requestToSend(who) {
    | Requested(request) => all {
        service' = serviceAfter(request),
        everyOrderWasRight' =
          (everyOrderWasRight and not(comesOutOfOrder(request) and runs.get(who).number == records.number)),
        runs' = who.goesTo(if (comesOutOfOrder(request)) Refused else Answered(request)),
        everyGoodEndWasRight' = everyGoodEndWasRight,
        late' = late, sinceItLeft' = sinceItLeft,
        theFilesStay, theRecordsStay, noFault,
      }
    | NoRequest => who.nothingToWrite()
  }

  action refuse(who: str): bool = all {
    faults < MOST_FAULTS,
    requestToSend(who) != NoRequest,
    faults' = faults + 1,
    runs' = who.goesTo(Refused),
    theFilesStay, theServiceStays, theRecordsStay, theVerdictsStay,
  }

  action lose(who: str): bool = all {
    faults < MOST_FAULTS,
    late == NoRequest,
    requestToSend(who) != NoRequest,
    faults' = faults + 1,
    late' = requestToSend(who),
    sinceItLeft' = 0,
    service' = service,
    runs' = who.goesTo(WithoutAnAnswer),
    theFilesStay, theRecordsStay, theVerdictsStay,
  }

  action cut(who: str): bool = all {
    faults < MOST_FAULTS,
    runs.get(who).phase != Idle,
    faults' = faults + 1,
    runs' = who.goesTo(Idle),
    theFilesStay, theServiceStays, theRecordsStay, theVerdictsStay,
  }

  action arrive = match late {
    | Requested(request) => all {
        service' = serviceAfter(request),
        late' = NoRequest,
        sinceItLeft' = sinceItLeft,
        runs' = runs,
        theFilesStay, theRecordsStay, noFault, theVerdictsStay,
      }
    | NoRequest => "one".nothingToWrite()
  }

  action vanish = all {
    late != NoRequest,
    late' = NoRequest,
    service' = service,
    sinceItLeft' = sinceItLeft,
    runs' = runs,
    theFilesStay, theRecordsStay, noFault, theVerdictsStay,
  }

  pure def older(time: int): int = if (time < TIME_OF_A_REQUEST) time + 1 else time

  def aClockGoesOn: bool = or {
    sinceTheWrite < TIME_OF_A_REQUEST,
    sinceTheRequest < TIME_OF_A_REQUEST,
    sinceItLeft < TIME_OF_A_REQUEST,
    RUNS.exists(who => runs.get(who).age < TIME_TO_GO_OUT),
  }

  action tick = all {
    aClockGoesOn,
    late != NoRequest implies sinceItLeft < TIME_ON_ITS_WAY,
    sinceTheWrite' = older(sinceTheWrite),
    sinceTheRequest' = older(sinceTheRequest),
    sinceItLeft' = older(sinceItLeft),
    runs' = RUNS.mapBy(who => { ...runs.get(who), age: if (runs.get(who).age < TIME_TO_GO_OUT) runs.get(who).age + 1 else TIME_TO_GO_OUT }),
    records' = records,
    service' = service,
    late' = late,
    theFilesStay, noFault, theVerdictsStay,
  }

  action step = any {
    merge,
    tick,
    arrive,
    vanish,
    nondet who = RUNS.oneOf()
    any {
      begin(who),
      look(who),
      write(who),
      answer(who),
      refuse(who),
      lose(who),
      cut(who),
    },
  }

  val nothingIsMadeTwice: bool = THINGS.forall(thing => service.get(thing).copies <= 1)
  val safe: bool = nothingIsMadeTwice and everyGoodEndWasRight and everyOrderWasRight

  val noRunEndsWellAfterEachFault: bool =
    not(faults == MOST_FAULTS and records.last == MOST_MIGRATIONS and records.number > 1)
}

module asDesigned {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheNote {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = false,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheLook {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = false,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheWait {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = false,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheTime {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = false,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheNumber {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = false,
    KEEPS_THE_ORDER = true
  ).*
}

module withoutTheOrder {
  import carryingOut(
    NOTES_A_REQUEST_BEFORE_IT_GOES_OUT = true,
    LOOKS_FOR_WHAT_WAS_MADE = true,
    WAITS_FOR_A_LATE_REQUEST = true,
    SENDS_ONLY_WITHIN_THE_TIME = true,
    ASKS_FOR_ITS_NUMBER = true,
    KEEPS_THE_ORDER = false
  ).*
}
