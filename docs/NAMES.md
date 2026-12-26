# N0xis GUI — names & annotations

Functions, variables and addresses carry **names** from several sources, resolved
as one layer so they render everywhere the same way (decompiler, function list,
linear listing, cross-references):

1. **Your renames** (highest priority) — right-click ▸ *Rename…* or **F2** on a
   function/variable; right-click ▸ *Comment…* or **Ctrl+/** for a note. These are
   your truth: they win over everything and are kept, versioned, in the target's
   `.n0x/annotations.json` (every change appended, never overwritten). They survive
   closing the window.
2. **Recovered class names** — `analyze` reads the binary's C++ type information, as MSVC writes
   it or as GCC and Clang do (Itanium), and names each class's vtable (`Class::vftable`)
   and its virtual methods (`Class::vfN`). A large program can hold tens of thousands of
   them. They appear by themselves after the first analysis. Persisted in `.n0x/rtti-symbols.json` (derived cache —
   safe to delete, rebuilt by re-analyzing).
3. **What the file and its neighbours state** — symbols, exports and imports, a PDB, an
   imported IL2CPP index, and signature files. Anything still anonymous stays `sub_<address>`.

## How it stays fast and correct

- A **rename shows instantly** in every open view. The engine's IR cache is keyed
  on the current name set, so the decompiler recomputes the renamed function (and
  its callers) rather than serving the old name — no manual refresh, no stale cache.
- Renaming does **not** re-parse the (large) recovered-name file: the two name
  sources are cached independently, so editing stays snappy even on a target with
  many thousands of classes.
- Names always resolve against **this** binary's `.n0x/` (the session runs in its
  project dir), so two different targets never share names.

## The same from a script

- Rename: `annotate name --addr <va> --value <name>` (omit `--value` to clear).
- Comment: `annotate comment --addr <va> --value <text>`. Type note: `annotate type …`.
- Read back: `annotate show --addr <va>` / `annotate list`.
- Recover class names for the whole image: `analyze --file <image>` (writes
  `rtti-symbols.json`; `--no-cfg` skips the decompile warm-up).
- The decompiler is the authoritative named surface; `xref` rows carry a `sym`
  field naming the referenced target when it is known.

Run these in the target's project directory (the GUI's session already does), so
they read and write that target's `.n0x/`.
