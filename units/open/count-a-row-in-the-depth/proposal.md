# Proposal

## Why

`pleand check` ends by a signal of the system, with `thread 'main' has overflowed its stack`, on a file that holds one row of 200,000 operators, fields, calls or functions over a value. The spec `text-of-a-file` says that each expression that stands inside another is one level deeper and that the reader gives a fault beyond 256 levels. The reader counts no level for the left side of an operator and for the value before a call or a point, so it gives a tree that is as deep as such a row is long, and the program overflows its stack when it drops that tree.

## What Changes

- The reader counts a level for each part of a row: the left side of an operator, and the value before a call, before a field and before a function over it. A row whose parts stand more than 256 levels deep in the tree is a fault of its file, as nesting between signs already is: a row of 257 `+`, and not a row of 150 `+` between products.
- The reader counts a level for a block after `else`, which it passed over: `if b { 1 } else ` written 256 times before a last block is refused, and is read 255 times.
- No tree that the reader gives is deeper than 256 levels, so each later step may walk a tree by descending.
- `pleand check` ends with 1 and that one fault for a row of any length.
- `docs/language.md` says that a row counts in the limit.
- A file that passes the check today and holds a row of more than 256 parts is refused. `examples/shop` holds none.
- Not in this change: a limit on the length of a line that a printed fault shows, a limit on the size of a file, the time that the check of names takes on a file of many items, and the depth to which the search for a circle of names descends.

## Capabilities

### New Capabilities

none

### Modified Capabilities

- `text-of-a-file`: the limit on depth counts the parts of a row.
- `check-command`: the command ends with a status of its own for a row of any length.

## Impact

- `crates/pleand-syntax`: the reading of operators, calls, fields and functions over a value.
- `crates/pleand`: a test through the program.
- `docs/language.md`.
