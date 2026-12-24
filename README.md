# N0xis GUI

The desktop front end for **N0xis**, a decompiler for native code. Static *and* live analysis, built as a
**thin client** over the `n0xis` engine.

> Early. The engine lives in its own repo, [Structio-labs/N0xis](https://github.com/Structio-labs/N0xis); this repo is only the GUI.

Two front ends are here:

| Path | What |
| --- | --- |
| [`native/`](native/README.md) | **The one being built**: all Rust, on [GPUI](https://gpui-kit.com). It opens a target, decompiles, draws graphs, renames and annotates, and scans a running process. Not finished: what is missing is listed in [`docs/CURRENT-UI.md`](docs/CURRENT-UI.md) §12. |
| `ui/` + `src-tauri/` | The prototype, a web page in a Tauri window: a look or a behaviour can be tried here first, and is then moved to `native/`. Several of its panels show sample data, and `docs/CURRENT-UI.md` §6 says which. |

## Run

```bash
cd native
cargo run -p n0xis-ui -- /path/to/binary
```

The engine is a separate program: `$N0XIS_BIN`, then `~/.local/bin/n0xis`, then `n0xis` on `PATH`.
Tests, themes, keys and every panel are described in [`native/README.md`](native/README.md).

The prototype: `cargo tauri dev` from the root (needs the Tauri v2 CLI and webkit2gtk-4.1), or only its page with
sample data: `cd ui && python3 -m http.server 5177`.

## How it is built

- **The engine is never linked in.** The GUI drives it as a separate process, the way a person or a script would, so a
  file that breaks a parser ends the engine and not the window.
- **The GUI holds no analysis.** A panel shows what one engine command answered, and says so when there is no answer.
- **Every panel is an ordinary widget**: it can be moved, put in tabs, closed and opened again; layouts are kept per workspace.

## Credits

Icons: [Lucide](https://lucide.dev) (ISC License) — inlined as 24×24 SVG markup in `ui/app.js` (`ICON`).

## License

Source-available, developed under the Structio name.

- **Free for noncommercial use** — personal projects, research, education,
  CTFs, hobby reverse engineering, and use by noncommercial organizations,
  under the [PolyForm Noncommercial License 1.0.0](LICENSE).
- **Commercial use requires a paid license** — see
  [COMMERCIAL.md](https://github.com/Structio-labs/N0xis/blob/main/COMMERCIAL.md)
  in the N0xis engine repository.

Not sure whether your use case is commercial? Open an issue or email
<structio.dev@gmail.com> — I'd rather answer a question than chase a violation.
