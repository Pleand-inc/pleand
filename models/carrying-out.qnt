module carryingOut {
  const ON_DRIFT: str
  const TAKEN_AWAY: str
  const A_READING_GETS_OLD: bool
  const MOST_FAULTS: int
  const MOST_EDITS: int
  const MOST_RUNS: int

  pure val NOTES_A_REQUEST_BEFORE_IT_GOES_OUT: bool = TAKEN_AWAY != "the note"
  pure val LOOKS_FOR_WHAT_WAS_MADE: bool = TAKEN_AWAY != "the look"
  pure val WAITS_FOR_A_LATE_REQUEST: bool = TAKEN_AWAY != "the wait"
  pure val SENDS_ONLY_WITHIN_THE_TIME: bool = TAKEN_AWAY != "the time"
  pure val ASKS_FOR_ITS_NUMBER: bool = TAKEN_AWAY != "the number"
  pure val KEEPS_THE_ORDER: bool = TAKEN_AWAY != "the order"
  pure val READS_BEFORE_IT_WRITES: bool = TAKEN_AWAY != "the reading"
  pure val READS_WHAT_BECAME_OF_A_CHANGE: bool = TAKEN_AWAY != "the reading of a lost change"
  pure val KEEPS_WHAT_MAY_HAVE_BEEN_THERE: bool = TAKEN_AWAY != "what may have been there"

  type Kind = Making | Change | Deletion
  type Request = { thing: str, kind: Kind, value: int, until: int, there: int }
  type Note = NoRequest | Requested(Request)
  type Phase =
    | Idle
    | FindsOut
    | Looked(str)
    | Compares
    | Writes
    | Sends(Request)
    | Answered(Request)
    | Refused
    | WithoutAnAnswer
  type Run = {
    phase: Phase, number: int, until: int, age: int, drifted: Set[str], read: str -> int,
  }
  type Held = { copies: int, value: int }
  type Records = {
    number: int,
    hasEnded: bool,
    last: int,
    ahead: str -> int,
    made: Set[str],
    request: Note,
    kept: Set[(str, int)],
  }

  pure val THINGS: Set[str] = Set("category", "product")
  pure val RUNS: Set[str] = Set("one", "two")
  pure val VALUES: Set[int] = Set(0, 1, 2)
  pure val MOST_MIGRATIONS: int = 2
  pure val TIME_TO_GO_OUT: int = 1
  pure val TIME_ON_ITS_WAY: int = 1
  pure val TIME_OF_A_REQUEST: int = TIME_TO_GO_OUT + TIME_ON_ITS_WAY + 1
  pure val NOT_AHEAD: int = -1
  pure val NOT_READ: int = -1
  pure val OF_THE_PERSON: Set[int] = Set(3, 4)
  pure val NOTHING_READ: str -> int = THINGS.mapBy(_ => NOT_READ)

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
  var edits: int
  var unseen: Set[str]
  var writtenOver: Set[(str, int)]
  var failNeverWroteOver: bool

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
    there: NOT_READ,
  }

  pure def rankInAStep(request: Request): int = match request.kind {
    | Making => if (request.thing == "category") 0 else 1
    | Change => if (request.thing == "category") 2 else 3
    | Deletion => if (request.thing == "product") 4 else 5
  }

  def rankOf(held: Records, request: Request): int =
    if (held.isLeft(request.thing, request.until)) 2 + rankInAStep(request)
    else if (request.thing == "category") 0
    else 1

  def requestsLeft(held: Records, until: int, drifted: Set[str]): Set[Request] =
    THINGS.filter(thing => held.isLeft(thing, until) or thing.in(drifted)).map(thing => held.requestFor(thing, until))

  def mayBeNext(held: Records, until: int, drifted: Set[str]): Set[Request] = {
    val left = held.requestsLeft(until, drifted)
    left.filter(request => KEEPS_THE_ORDER implies left.forall(other => held.rankOf(request) <= held.rankOf(other)))
  }

  pure def withWhatWasThere(held: Records, request: Request): Set[(str, int)] =
    if (request.there.in(OF_THE_PERSON)) held.kept.union(Set((request.thing, request.there))) else held.kept

  pure def withTheResultOf(held: Records, request: Request): Records = {
    ...held,
    made: if (request.kind == Deletion) held.made.exclude(Set(request.thing)) else held.made.union(Set(request.thing)),
    ahead: held.ahead.set(request.thing, request.until),
    kept: held.withWhatWasThere(request),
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

  pure def idle(number: int): Run = {
    phase: Idle, number: number, until: 0, age: TIME_TO_GO_OUT, drifted: Set(), read: NOTHING_READ,
  }

  def stops(who: str): str -> Run = runs.set(who, idle(runs.get(who).number))

  def ends(who: str, phase: Phase): str -> Run =
    runs.set(who, { ...runs.get(who), phase: phase, drifted: Set(), read: NOTHING_READ })

  def sends(who: str, request: Request): str -> Run =
    runs.set(who, { ...runs.get(who), phase: Sends(request), age: 0 })

  action theFilesStay = all { migrations' = migrations, edits' = edits, unseen' = unseen }

  action itIsSeen(who: str, things: Set[str]): bool = all {
    migrations' = migrations, edits' = edits,
    unseen' = if (isTheLast(who)) unseen.exclude(things) else unseen,
  }

  action noValueIsWrittenOver = all { writtenOver' = writtenOver, failNeverWroteOver' = failNeverWroteOver }

  action itWritesOver(request: Request): bool = {
    val held = service.get(request.thing).value
    val isOver = not(comesOutOfOrder(request)) and held.in(OF_THE_PERSON) and request.there.in(Set(held, NOT_READ))
    all {
      writtenOver' = if (isOver) writtenOver.union(Set((request.thing, held))) else writtenOver,
      failNeverWroteOver' = (failNeverWroteOver and not(isOver and ON_DRIFT == "Fail" and request.kind != Deletion)),
    }
  }

  action theServiceStays = all { service' = service, late' = late, sinceItLeft' = sinceItLeft, noValueIsWrittenOver }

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
      number: 0, hasEnded: true, last: 0, ahead: NOTHING_AHEAD, made: Set(), request: NoRequest, kept: Set(),
    },
    runs' = RUNS.mapBy(_ => idle(0)),
    edits' = 0, unseen' = Set(), writtenOver' = Set(), failNeverWroteOver' = true,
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
    edits' = edits, unseen' = unseen,
    theServiceStays, theRecordsStay, noFault, theVerdictsStay,
    runs' = runs,
  }

  def hasToCompare(held: Records): bool = ON_DRIFT != "Ignore" and held.made != Set()

  action begin(who: str): bool = all {
    runs.get(who).phase == Idle,
    records.number < MOST_RUNS,
    WAITS_FOR_A_LATE_REQUEST implies (records.hasEnded or sinceTheWrite >= TIME_OF_A_REQUEST),
    records' = { ...records, number: records.number + 1, hasEnded: false },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = runs.set(who, {
      phase: if (records.request != NoRequest) FindsOut else if (records.hasToCompare()) Compares else Writes,
      number: records.number + 1,
      until: count,
      age: TIME_TO_GO_OUT,
      drifted: Set(),
      read: NOTHING_READ,
    }),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  def whatBecameOf(request: Request): str = {
    val held = service.get(request.thing)
    match request.kind {
      | Making => if (LOOKS_FOR_WHAT_WAS_MADE and held.copies > 0) "arrived" else "did not arrive"
      | Change =>
          if (held.value == request.there) "did not arrive"
          else if (held.value == request.value) "arrived"
          else "other"
      | Deletion => if (held.copies == 0) "arrived" else "did not arrive"
    }
  }

  action look(who: str): bool = all {
    runs.get(who).phase == FindsOut,
    WAITS_FOR_A_LATE_REQUEST implies sinceTheRequest >= TIME_OF_A_REQUEST,
    match records.request {
      | Requested(request) => all {
          request.kind == Making or READS_WHAT_BECAME_OF_A_CHANGE,
          runs' = who.goesTo(Looked(whatBecameOf(request))),
        }
      | NoRequest => all { false, runs' = runs }
    },
    theFilesStay, theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  def isDrifted(who: str, thing: str): bool = and {
    ON_DRIFT != "Ignore",
    records.valueIn(thing) > 0,
    wanted(thing, runs.get(who).until) > 0,
    service.get(thing).value != records.valueIn(thing),
    service.get(thing).value != wanted(thing, runs.get(who).until),
  }

  def readsMoreThanOnce: bool = records.made.size() > 1

  action compare(who: str): bool = all {
    runs.get(who).phase == Compares,
    val drifted = THINGS.filter(thing => who.isDrifted(thing))
    runs' =
      if (ON_DRIFT == "Fail" and drifted != Set()) who.ends(Refused)
      else runs.set(who, {
        ...runs.get(who),
        phase: Writes,
        drifted: drifted,
        read: THINGS.mapBy(thing => if (thing.in(records.made)) service.get(thing).value else NOT_READ),
      }),
    who.itIsSeen(THINGS),
    records' = records, sinceTheRequest' = sinceTheRequest,
    sinceTheWrite' = if (isTheLast(who) and readsMoreThanOnce) 0 else sinceTheWrite,
    theServiceStays, noFault, theVerdictsStay,
  }

  action read(who: str): bool = all {
    runs.get(who).phase == Writes,
    READS_BEFORE_IT_WRITES,
    val left = records.mayBeNext(runs.get(who).until, runs.get(who).drifted)
    all {
      left != Set(),
      nondet request = left.oneOf()
      val thing = request.thing
      all {
        request.kind != Making,
        runs.get(who).read.get(thing) != NOT_READ implies A_READING_GETS_OLD,
        runs' =
          if (ON_DRIFT == "Fail" and who.isDrifted(thing)) who.ends(Refused)
          else runs.set(who, {
            ...runs.get(who), read: runs.get(who).read.set(thing, service.get(thing).value),
          }),
        who.itIsSeen(Set(thing)),
      },
    },
    theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  action isReplaced(who: str): bool = all {
    not(isTheLast(who)),
    runs' = who.stops(),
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
    runs' = who.stops(),
    everyGoodEndWasRight' = (everyGoodEndWasRight and THINGS.forall(thing => {
      val value = wanted(thing, runs.get(who).until)
      val held = service.get(thing)
      held.copies == (if (value == 0) 0 else 1) and or {
        held.value == value,
        held.value.in(OF_THE_PERSON) and (ON_DRIFT == "Ignore" or thing.in(unseen)),
      }
    })),
    everyOrderWasRight' = everyOrderWasRight,
    theFilesStay, theServiceStays, noFault,
  }

  action writesTheResultAlone(who: str, held: Records, phase: Phase): bool = all {
    isTheLast(who),
    records' = { ...held, request: NoRequest },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = who.goesTo(phase),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action writesWhatFollows(who: str, held: Records, mine: Run): bool =
    if (held.requestsLeft(mine.until, mine.drifted) == Set()) who.writesTheEnd(held)
    else {
      nondet request = held.mayBeNext(mine.until, mine.drifted).oneOf()
      val asked = { ...request, there: mine.read.get(request.thing) }
      val goesOut = request.kind == Making or not(READS_BEFORE_IT_WRITES) or asked.there != NOT_READ
      all {
        isTheLast(who),
        goesOut or runs.get(who).phase != Writes,
        records' = {
          ...held,
          request: if (goesOut and NOTES_A_REQUEST_BEFORE_IT_GOES_OUT) Requested(asked) else NoRequest,
        },
        sinceTheWrite' = 0,
        sinceTheRequest' = if (goesOut) 0 else sinceTheRequest,
        runs' = runs.set(who, { ...mine, phase: if (goesOut) Sends(asked) else Writes, age: if (goesOut) 0 else mine.age }),
        theFilesStay, theServiceStays, noFault, theVerdictsStay,
      }
    }

  def withoutTheReadingOf(who: str, thing: str): Run =
    { ...runs.get(who), read: runs.get(who).read.set(thing, NOT_READ) }

  def afterTheResultOf(who: str, thing: str): Run =
    { ...who.withoutTheReadingOf(thing), drifted: runs.get(who).drifted.exclude(Set(thing)) }

  action writesWhatBecameOfIt(who: str, held: Records): bool =
    if (held.hasToCompare()) who.writesTheResultAlone(held, Compares) else who.writesWhatFollows(held, runs.get(who))

  action readsAgain(who: str, request: Request): bool = all {
    isTheLast(who),
    records' = { ...records, request: NoRequest },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = runs.set(who, { ...who.withoutTheReadingOf(request.thing), phase: Writes }),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action writesThatItEnded(who: str, held: Records): bool = all {
    isTheLast(who),
    records' = { ...held, hasEnded: true },
    sinceTheWrite' = 0,
    sinceTheRequest' = sinceTheRequest,
    runs' = who.stops(),
    theFilesStay, theServiceStays, noFault, theVerdictsStay,
  }

  action nothingToWrite(who: str): bool = all {
    false,
    runs' = runs,
    theFilesStay, theServiceStays, theRecordsStay, noFault, theVerdictsStay,
  }

  action writesWhatItKnows(who: str): bool = match runs.get(who).phase {
    | Writes => who.writesWhatFollows(records, runs.get(who))
    | Compares => who.nothingToWrite()
    | Answered(request) =>
        who.writesWhatFollows(records.withTheResultOf(request), who.afterTheResultOf(request.thing))
    | Looked(became) => match records.request {
        | Requested(request) => who.writesWhatBecameOfIt(
            if (became == "arrived") records.withTheResultOf(request)
            else if (became == "other" and KEEPS_WHAT_MAY_HAVE_BEEN_THERE)
              { ...records, kept: records.withWhatWasThere(request) }
            else records)
        | NoRequest => who.nothingToWrite()
      }
    | FindsOut => match records.request {
        | Requested(request) => all {
            request.kind != Making,
            not(READS_WHAT_BECAME_OF_A_CHANGE),
            WAITS_FOR_A_LATE_REQUEST implies sinceTheRequest >= TIME_OF_A_REQUEST,
            who.writesTheRequest(records, request),
          }
        | NoRequest => who.nothingToWrite()
      }
    | Sends(request) => all {
        SENDS_ONLY_WITHIN_THE_TIME and runs.get(who).age >= TIME_TO_GO_OUT,
        if (request.kind == Making) who.writesTheRequest(records, request)
        else who.readsAgain(request),
      }
    | Refused => who.writesThatItEnded({ ...records, request: NoRequest })
    | WithoutAnAnswer => who.writesThatItEnded(records)
    | Idle => who.nothingToWrite()
  }

  def isAboutToWrite(who: str): bool = match runs.get(who).phase {
    | Idle => false
    | Compares => false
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
        itWritesOver(request),
        service' = serviceAfter(request),
        everyOrderWasRight' =
          (everyOrderWasRight and not(comesOutOfOrder(request) and runs.get(who).number == records.number)),
        runs' = if (comesOutOfOrder(request)) who.ends(Refused) else who.goesTo(Answered(request)),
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
    runs' = who.ends(Refused),
    theFilesStay, theServiceStays, theRecordsStay, theVerdictsStay,
  }

  action lose(who: str): bool = all {
    faults < MOST_FAULTS,
    late == NoRequest,
    requestToSend(who) != NoRequest,
    faults' = faults + 1,
    late' = requestToSend(who),
    sinceItLeft' = 0,
    service' = service, noValueIsWrittenOver,
    runs' = who.ends(WithoutAnAnswer),
    theFilesStay, theRecordsStay, theVerdictsStay,
  }

  action cut(who: str): bool = all {
    faults < MOST_FAULTS,
    runs.get(who).phase != Idle,
    faults' = faults + 1,
    runs' = who.stops(),
    theFilesStay, theServiceStays, theRecordsStay, theVerdictsStay,
  }

  action arrive = match late {
    | Requested(request) => all {
        itWritesOver(request),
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
    service' = service, noValueIsWrittenOver,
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
    service' = service, noValueIsWrittenOver,
    late' = late,
    theFilesStay, noFault, theVerdictsStay,
  }

  action edit = all {
    edits < MOST_EDITS,
    nondet thing = THINGS.oneOf()
    all {
      service.get(thing).copies == 1,
      service' = service.set(thing, { ...service.get(thing), value: 3 + edits }),
      unseen' = unseen.union(Set(thing)),
    },
    edits' = edits + 1,
    migrations' = migrations, runs' = runs,
    late' = late, sinceItLeft' = sinceItLeft, noValueIsWrittenOver,
    theRecordsStay, noFault, theVerdictsStay,
  }

  action step = any {
    merge,
    edit,
    tick,
    arrive,
    vanish,
    nondet who = RUNS.oneOf()
    any {
      begin(who),
      look(who),
      compare(who),
      read(who),
      write(who),
      answer(who),
      refuse(who),
      lose(who),
      cut(who),
    },
  }

  val nothingIsMadeTwice: bool = THINGS.forall(thing => service.get(thing).copies <= 1)
  val eachValueOfThePersonIsKept: bool = writtenOver.forall(((thing, value)) => or {
    (thing, value).in(records.kept),
    match records.request {
      | Requested(request) => request.thing == thing and request.there == value
      | NoRequest => false
    },
  })
  val safe: bool = and {
    nothingIsMadeTwice, everyGoodEndWasRight, everyOrderWasRight, eachValueOfThePersonIsKept, failNeverWroteOver,
  }

  val noRunEndsWellAfterEachFault: bool =
    not(faults == MOST_FAULTS and records.last == MOST_MIGRATIONS and records.number > 1)
}

module fails {
  import carryingOut(
    ON_DRIFT = "Fail", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 1, MOST_EDITS = 1, MOST_RUNS = 2
  ).*
}

module reverts {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 1, MOST_EDITS = 1, MOST_RUNS = 2
  ).*
}

module ignores {
  import carryingOut(
    ON_DRIFT = "Ignore", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 1, MOST_EDITS = 1, MOST_RUNS = 2
  ).*
}

module failsAtMore {
  import carryingOut(
    ON_DRIFT = "Fail", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module revertsAtMore {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module ignoresAtMore {
  import carryingOut(
    ON_DRIFT = "Ignore", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module failsOnFreshReadings {
  import carryingOut(
    ON_DRIFT = "Fail", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = false, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module revertsOnFreshReadings {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = false, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module ignoresOnFreshReadings {
  import carryingOut(
    ON_DRIFT = "Ignore", TAKEN_AWAY = "nothing", A_READING_GETS_OLD = false, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheNote {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the note", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheLook {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the look", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheWait {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the wait", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheTime {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the time", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheNumber {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the number", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheOrder {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the order", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheReading {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the reading", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutTheReadingOfALostChange {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "the reading of a lost change", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}

module withoutWhatMayHaveBeenThere {
  import carryingOut(
    ON_DRIFT = "Revert", TAKEN_AWAY = "what may have been there", A_READING_GETS_OLD = true, MOST_FAULTS = 3, MOST_EDITS = 2, MOST_RUNS = 3
  ).*
}
