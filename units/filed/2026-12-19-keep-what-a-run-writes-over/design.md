# Design

## Context

- `pleand-engine` gives out one act after another, which are to wait, to look for a thing that was made, and to send a request. It writes the records in between. The model `models/carrying-out.qnt` holds the order.
- `docs/principles.md` holds C-3 and C-5 without a check, and `docs/language.md` says what `pleand migrate` reads with each value of `on_drift`.
- Read before it: the domains of Home on declarative engines, cafe24 and Naver Commerce. Terraform reads each thing of its state again before a plan, and its users turn that off for large states, because many services have no request for many things. Crossplane writes back whatever was changed outside it. No page that those domains hold names a change of cafe24 or of Naver that goes through only when the value is still the one that was read. Products of cafe24 come 100 in one answer, which can come out of a cache for up to 97 seconds, and a parameter with a new value passes that cache.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- A value that a person set is either left alone or found again in the records, wherever a run was cut.
- A person who acts on a difference gets a run that goes on: by taking the value into the files, by giving the field or the thing up there, or by setting the value back.
- As few readings as that needs.

**Non-Goals:**

- `pleand migrate`, `pleand drift` and `pleand history`, and the requests of a service.
- To find who changed a value. The services are not asked for it.
- To make a thing again that a person deleted in the service.

## Decisions

### Reading is an act of the engine, for some things of one type

- The act names a target, a type, and for each thing what the service gave to it, with the names of the fields or the word that the whole is asked. The answer has for each thing its fields in the form of the language, or that it is not there. The whole of a thing is the text of the JSON that the service gave.
- The provider gives the most things of one reading, which is one request of its service.
- Reason: principle D-1. The engine stays without a word of a service, and the limits of a service count a reading as a request.
- The run writes the time into the records after each reading. Otherwise another run would take a long row of readings for a run that was cut.

### A thing is read again when its reading is older than a given time

- With `Fail` and `Revert` every thing is read at the start. A short run uses those readings for its changes, and a long one reads the next things again right before their turn.
- Reason: between a reading and a write a person can change a value, and no change is known that the service refuses then. So the time between the two has to be short, and the provider sets it.
- The time counts from the answer of the reading. Counted from its start, a service whose readings take longer than that time would be read without end.
- A reading is used for one request. After a request for a thing its reading is thrown away.
- Rejected: to read each thing right before its change, always. It doubles the requests of a short run.
- Rejected: to read at the start alone. A run of 10,000 changes takes more than an hour at two requests a second, and each change by hand in that time would be lost unseen.

### What was there stands with the request until the result is known

- The row of the request gets the names of the fields that are sent and what the service had in them. The result moves it into `pleand.kept`, in the one statement that also writes the thing and the next request.
- Reason: C-3 asks that a value is in the records before it is written over, and a value that was never written over is not to stand among the kept ones.
- When the answer is lost, the next run reads the thing. A change is one request and is carried out whole. So it was carried out when a field has the value that was sent and none still has the one that was there, also when a person has changed another field since. Otherwise each value that the service still has was not written over, and is not kept. Each one that it no longer has is kept: the request may have arrived, and a person changed the value after it. The model loses a value of the person without this.

### A change without an answer is read and not sent again

- Reason: after the request was lost, a person can set a value before the next run starts. Sending the request again writes over that value unseen. The model finds this.
- It also saves the second request when the first one arrived.
- A change of secrets alone is sent again. The service is not asked for a secret, and a second one with the same value does no harm.
- This replaces "A change and a deletion it sends again" of the last unit.

### A difference is a value that nobody wrote into the files

- The value of the service is compared with the one that the migrations gave the thing when it was last written, and with the one that they give it in the end.
- Reason: `Fail` is the value when an environment names none, so a person has to get out of it. The plain way is to take the value into the state file. The next migration then changes the old value to the one of the person, which is there already. Compared with the last written value alone, that run would fail again and again.
- A field that is given up and a thing that is deleted in the files are not compared, for the same reason. What was there is kept. A field that the files begin to manage is not compared either, because the tool has written nothing there that a person could have changed.
- Rejected: to leave the change out when the service already has its value. The run would hang on one more reading being right, and the request does no harm.

### `Revert` writes back before the steps, and within a change of the first step

- Reason: a thing that gets a change anyway needs no second request. What is written back refers to things that are there already, so no order has to be kept.
- A thing that is written back keeps the migration that its row names. It is not ahead of the others.

### A thing that a person deleted is not made again

- With `Fail` and with `Revert` the run ends and names it. A person deletes it in the files too, or gives it a new making by two migrations.
- A thing that is gone and that the files delete gets no request at all, also when an earlier step changes it. Otherwise giving it up in the files would not end the failure.
- Reason: a thing that is made again has another number. Its orders, its reviews and the links to it stay with the old one, and each thing that refers to it has to be changed. A tool does not decide that for a person.
- This takes a part out of `docs/language.md`, which says that `Revert` writes each difference back.

### One row for each kept value

- `pleand.kept` has a row for each field, and one for a deleted thing. A row says whether the tool had written the value.
- Reason: the question that it answers is "where is what I set there", and a query for a thing and a field that the tool had not written gives it.
- Rejected: one row for each request with all values in it. Each query would have to open it.
- The whole of a deleted thing is kept as the service gave it, and not in the form of the language, because most of its fields have no name there.
- No row is ever taken out. The table grows with each change. `docs/language.md` says so.

### The form of the records stays 1

- Reason: no command writes records, so no database of a person has them in the form before.

### The model

- The model has a person who changes a value at any time, the comparison, the reading before a change, the age of a reading, and the kept values.
- A test goes through all states for each value of `on_drift`, with one fault, one change of the person and two runs: 755,620 states with `Fail`, 1,007,940 with `Revert` and 670,996 with `Ignore`. It takes about 20 seconds for each. Another test goes along 20,000 random paths for each value, with three faults, two changes and three runs.
- Once, beside the tests, all states with three runs, one fault and one change were gone through, and none broke a rule: 4,973,416 with `Fail`, 8,356,852 with `Revert` and 3,852,200 with `Ignore`.
- Each of the nine safeguards taken away breaks a rule. Eight are found on random paths. The keeping of a value that may have been written over needs two changes of the person around one lost request, which 90,000 random paths did not meet, so the test goes through the states until it finds it.
- The paths that are replayed in the engine use each reading while it is fresh. The engine decides by the clock of the computer when a reading is too old, and a test of its own shows that.
- The model holds no thing that a person deletes and no field beside another one. Tests of the engine show these.

### What the tests do not tell apart

- `cargo mutants` changed the new code of the engine in 209 ways. After the tests that it called for, one change stays that no test notices: in `Carrying::reading_for`, a reading that holds the fields of a deletion and not the whole counts as enough. The comparison reads a thing for its first work, so it asks for the whole when that work is the deletion, and a thing that the migrations delete in the end has no field to compare. A history that the tool writes and that reuses a reading without the whole for a deletion was not found. The check stays, because without it such a deletion would keep nothing.
- 17 changes made the tests run past their time instead of failing. The ones that were read make a run read the same thing again without end.

## Risks / Trade-offs

- [A person changes a value between the reading and the write] → It is written over and not kept. No request of the services closes this. The time of a reading bounds it, and `docs/language.md` says it.
- [A service that gives a value back in another form, such as a name without its last space] → Each run tells a difference that nobody made. The provider brings a value into the form of the language, and its unit tries this on a shop.
- [A change that the service carried out in part, and whose answer was lost] → The run tells the part as a difference when `on_drift` is `Fail`. A person sets it, or runs with `Revert`.
- [A deleted thing that holds personal data] → Its whole goes into the database of the records. The things of the first provider are products and categories.
- [A run with `Fail` reads everything, also when little changes] → 10,000 things are 100 readings at 100 things each. `Ignore` reads only what it changes.
- [The whole of a thing holds a text that PostgreSQL does not keep] → The run ends before the deletion, as the spec says.

## Scenario review

One run searched 18 requirements with 44 scenarios: each one of the five delta specs. It returned 88 clauses, 36 clauses that no scenario shows or that the scenarios show in part, and 16 behaviors.

Ended: 2026-12-18T23:18:27Z

Cut:

- `values-of-a-service`, "A thing that the service no longer has ends the run": split, and "A thing to be deleted that is already gone counts as deleted" is a requirement of its own with its scenario.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A deletion is read again after a change, and when its reading is too old | | "A thing that gets two requests in one run", "A reading that is too old" |
| A service whose readings take long is read without end | "between the answer of the reading and that request lies at most the time" | "A reading that takes long" |
| A reading for each thing when the types alternate, and things of two targets | "It is filled, whatever the order of the things" | "Five products and two categories" |
| What the records hold before a change goes out, and a change that never reached the service | | "A run that stops before its change goes out" |
| A value that the tool had written earlier counts as its own | "whether it is the value that the tool had last written" | "A value that the tool had written earlier" |
| The kept row of a deletion says nothing on the values of a person | "and whether each managed field had the value that the tool had last written" | "A product with a field that is not managed" |
| A refused deletion is kept | "Of a deletion that the service refused, and of one that never reached it, nothing is kept" | "A deletion that does not happen" |
| A token of a deleted thing stands in the records | "without those that the provider knows as secrets" (C-4) | "A thing with a secret that the service shows" |
| A value that nobody changed is told as a difference, and `Revert` compares nothing | | "A value that nobody changed", "A product that was moved to another category" |
| A field that the migrations begin to manage is a difference | "one that they only begin to manage" | "A field that the migrations begin to manage, with `Fail`" |
| What a difference is told with, and an environment without `on_drift` | | "Two values that a person changed" |
| After a difference the next run waits | "The run writes that it ended, so the next one starts at once" | "Two values that a person changed" |
| What is written back goes out first | | "A thing that is changed, and one that is not" |
| A thing that disappears while the run is at work is passed over | "A run with one of the three also ends when it finds this in the reading before a change" | "A product that is gone when its change comes" |
| A thing that is gone, changed in one step and deleted in the next, fails each run | "neither its deletion nor a change of an earlier step" | "A product that a person deleted and that the files give up" |
| Each kind of a reading that gives nothing | | "Each other reading that gives nothing" |
| A reading that fails while a lost change is looked for drops what was there | "A request whose answer was still looked for stays in the records" | "A reading that fails while a lost change is looked for" |
| A lost change counts as not carried out when a person then changed another field | "It counts as carried out when the service has a value that was sent" | "A change of two fields of which a person changed one", "A change of which the service has one half" |
| A lost change of a secret counts as carried out | "A change of secrets alone cannot be read and is sent again" | "A change of a secret" |
| A change whose time was over stays in the records after a difference | "A change or a deletion is taken out of the records" | "A value that a person set while the computer slept" |
| The columns of a kept row, and the form of a value | | "The history of a price", "A reference and an empty field" |
| `Revert` and `Ignore` of an environment, and the parts of a target | | "Each value of `on_drift`", "Two environments" |

Asked:

- What a person changes between the reading and the request is written over and not kept ("A thing is read again when its reading is older than a given time").
- With `Revert`, a thing that a later step changes gets two requests ("`Revert` writes back before the steps, and within a change of the first step").
- The other behaviors that nothing written spoke of were settled as the table says, and are told with the approval.

Dropped:

- "The provider gives that time": each scenario with a time gives it as the provider does.
- "It is at work, or it was cut", and the line for a deletion without an answer (`plan-command`): the main spec holds both sentences, and this unit changes neither.
- "The time of a request begins before it is written down": the main spec holds the sentence, and the model shows it with "the time after which a request is not sent".

Not searched: each scenario and each sentence that the table names.
