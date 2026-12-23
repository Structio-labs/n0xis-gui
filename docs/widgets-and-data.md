# Widgets and their data

A design note (not built yet): what a widget is, and who may change what it shows.

## Widgets are views over data, not the data

A widget (Watchlist, Watchpoints, Memory scanner results, Strings…) is a **view over a
data set that lives in the session**, not a private bag of DOM. The watchlist is a list of
watched addresses; the widget just renders it.

That data set has **two writers, one store**:

- a person, through the UI;
- a script, through the engine's CLI.

An address a script adds to the watchlist goes into *the same list* the user edits. This is
the Data seam: the widget survives its own rewrite as long as the data contract holds.

## Reading a data set: pages, never all of it

The engine gets commands that query a widget's data, for example:

```
n0x watchlist list --limit 50 --offset 0      # a page of entries
n0x watchlist count                            # how many there are
n0x watchlist get <id>                         # one entry
```

A list may hold thousands of entries, so every command that returns one is **paginated and
bounded**: `--limit`, `--offset`, a hard cap and a `count`. This is the envelope discipline
the CLI already has (`{ok,data,meta}` with budgeting).

## No privileged core

What a script can do to a widget a person can too, and the other way round: both go through
the same commands. Saving the edits is saving the data set, whoever made them.
