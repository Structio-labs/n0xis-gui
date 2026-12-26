# N0xis GUI: settings

The settings of the native window ([`native/`](../native/README.md)). File ▸ Settings… or Ctrl+, opens them. The yes/no ones
are in the command palette too (F1), by the same names.

They are kept in `~/.config/n0xis/` (`$XDG_CONFIG_HOME/n0xis/` where that is set, `%APPDATA%\n0xis\` on Windows):

| File | Holds |
| --- | --- |
| `settings.json` | analysis, projects and cache |
| `ui-settings.json` | theme and font size |
| `keybindings.json` | keys you changed |
| `ui-layout.json` | where the panels are, in each workspace |
| `recent.json` | the last targets opened |
| `themes/` | theme files of your own |

A file that cannot be read is not used: the defaults are, and the window says why.

## Analysis

| Setting | Default | What it does |
| --- | --- | --- |
| Run the analysis | on | When a target opens, run the engine's `analyze` beside the session: it finds functions and class names and writes the index that Cross-references reads. Analyze ▸ Run Analysis starts it by hand. |
| Warm the decompiler cache | off | That pass also decodes and keeps every function, so the first decompile of any of them is quick. It costs time and disk when the target opens. |

## Projects and cache

A project is what the engine keeps for a target in a `.n0x/` folder: your names, comments and types, and its caches.

| Setting | Default | What it does |
| --- | --- | --- |
| Project folder | Central | *Central*: a folder for each target under `~/.local/share/pro.n0xis.gui/projects/`, nothing beside your files. *Beside the target*: a `<file>.n0xis` folder next to it. *A folder you choose*. A place that cannot be written to falls back to Central, and the window says so. |
| Keep the cache when a target closes | on | Off clears the target's caches when another target opens or the window closes. |

A change of the folder applies to the next target you open, and starts a separate project there. What you wrote stays in the
project it was written in.

The page also shows how much disk the caches of the open target take, with **Clear now**. Only what the engine can build again
from the file is a cache, and the engine says which folders those are (`project cache`). Names, comments and types are never
cleared.

## Keys

Every command with its keys. *Record* takes the next keys you press (Escape cancels), *Unbind* and *Default* undo it, *Reset
all keys* puts every default back. A key that another command had is taken from it, and a notice says which.

## Appearance

Theme, font size, interface scale (90 to 125 %), and whether the graph's edges turn in curves.

## The prototype

The web prototype (`ui/`) keeps its own settings in the browser store. They are listed in
[CURRENT-UI.md](CURRENT-UI.md) §10.
