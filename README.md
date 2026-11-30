# gdl.rust

**Write Geometry Dash levels as code.** `gdl` is a small scripting language and toolchain, written in Rust, that
generates Geometry Dash 2.2 objects and triggers and writes them into your level file. Loops, functions and
variables replace hours of copy-and-paste in the editor.

```
let door = group()
for i in 0..6 {
  add_group(block("brick", 300, 15 + i * 30), door)       // a wall of six bricks
}
pickup(90, 75, 1, 1)                                       // item 1 += 1
count(120, 75, 1, door, 3, false)                         // at 3, deactivate the wall
move(150, 75, door, 0, 180, 1.5, easing = EASE_IN_OUT)     // and slide it away
```

- **129 wrapped triggers**: 45 written by hand (move, rotate, scale, pulse, color, gradient, camera, song/SFX, pickup,
  count, item edit, item compare, timers, collision, random...) and 84 more generated from community data (shaders,
  area / enter / edit-area effects, keyframes, advanced follow, particles, UI, events...). [Full reference](docs/TRIGGERS.md).
- **Named options** for the long tail of trigger settings: `move(0, 0, 1, 0, 60, 2, easing = EASE_OUT)`.
- **About 3,900 named objects** (`block("spike", x, y)`, `rect(B_BASIC, x, y, 4, 3)`, `block("grid_inner", 0, 45)`):
  92 hand-written ([BLOCKS.md](docs/BLOCKS.md)) plus every object the community tables name
  ([OBJECTS.md](docs/OBJECTS.md), or `gdl blocks --all`).
- **Anything unnamed** via `obj(id, x, y)`, `trigger(id, x, y)` and `set(handle, key, value)`.
- **`.gdlrust` projects**: one plain-text file with your script and the level's wrapper. Convert a `.gdlvl` into a
  `.gdlrust` and the whole level comes out as **readable code** (`block("brick", 300, 15)`, `move(...)`,
  `rect(...)`), not raw records. Edit it and compile it back. [Format](docs/GDLRUST_FORMAT.md).
- **Live preview editor** that runs in a browser (and on Cloudflare Workers) and redraws as you type.
- **Zero dependencies** in the core. Runs as a CLI and as WebAssembly.

> **Status:** early (0.x). Output is covered by automated tests and cross-checked against community property
> tables, but it has not been exhaustively tested inside the game. **Always keep a backup of your level.**
> Nothing here ever overwrites your original file.

## Install

You need [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/thebothyt/gdl.rust
cd gdl.rust
cargo install --path cli        # installs the `gdl` command
gdl --help
```

Or run without installing: `cargo run -p gdl -- <command>`.

## Five-minute tour

**1. Start a project from a level you exported**

```sh
gdl convert MyLevel.gdlvl          # -> MyLevel.gdlrust  (your original is untouched)
```

The level is decompiled into code. You get something like this under `%%% script`:

```
rect(B_BASIC, 15, 15, 40, 1)                                  // the floor
let o40 = block("brick", 300, 45)
add_group(o40, 7)
move(330, 75, 7, 0, 90, 1, easing = EASE_IN_OUT)
toggle(360, 75, 7, nil)                                       // nil = property left unset, as in the level
```

(`gdl convert --raw` keeps the objects as data instead; `gdl decompile MyLevel.gdlvl` just prints the code.)

**2. Edit that code, or add your own**

```
%%% script
...
let g = group()                     // gets a group the level isn't already using
for i in 0..5 { add_group(block("basic", 300 + i * 30, 15), g) }
move(240, 45, g, 0, 90, 1, easing = EASE_IN_OUT)
```

**3. Check what it makes**

```sh
gdl run MyLevel.gdlrust            # prints the new objects and any print() output
```

**4. Compile back into a level**

```sh
gdl compile MyLevel.gdlrust        # -> MyLevel.compiled.gdlvl
```

Prefer to keep your level and script separate? `gdl patch MyLevel.gdlvl script.gdl` appends a script's objects
to a level, and `gdl new MyProject` makes an empty `.gdlrust` you can compile `--into` any level.

## Commands

| command | what it does |
|---|---|
| `gdl run <script.gdl \| project.gdlrust>` | run a script, print its objects |
| `gdl new <name>` | create `<name>.gdlrust` with a starter script |
| `gdl convert <level.gdlvl> [--raw]` | `.gdlvl` to `.gdlrust` with the level as readable code (`--raw`: keep objects as data); `.gdlrust` to `.gdlvl` |
| `gdl decompile <level.gdlvl \| project.gdlrust>` | print a level's objects as gdl code |
| `gdl compile <project.gdlrust> [--into level.gdlvl]` | run the script and write a level |
| `gdl patch <level.gdlvl> <script.gdl>` | append a script's objects to a level |
| `gdl inspect <level.gdlvl>` | show how a level file is wrapped and encoded |
| `gdl objects <level.gdlvl>` | list every object with its raw properties |
| `gdl blocks [--all]` | list the hand-written block names (`--all`: every named object) |
| `gdl preview` / `gdl base` | the JSON the web editor draws |
| `gdl docs triggers\|blocks` | print the generated references |

Output files are never written over an existing file unless you pass `--force`. Level and project files are
your work, so the tools won't replace them by surprise.

## Live preview editor

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd worker && wasm-pack build --target web --out-dir pkg && npx wrangler dev
```

Open the printed URL. The page redraws your script 350 ms after you stop typing: blocks, spikes, slabs, orbs and
pads as shapes, triggers as labelled diamonds with dashed lines to the groups they target. Tap an object to see
its properties and the script line that made it. Load a `.gdlvl` to see its existing objects underneath, press **Convert level to code**
to get the whole level as readable script (no `.gdlvl` needed from then on), or open and save `.gdlrust` projects directly. Details and deployment: [docs/WORKER.md](docs/WORKER.md).

**Privacy:** the editor and the Worker use no cookies, no localStorage and no KV or database. Files you upload are
processed in memory and returned. Your project lives in the `.gdlrust` file you save.

## Documentation

| | |
|---|---|
| [Getting started](docs/GETTING_STARTED.md) | a longer walkthrough, with troubleshooting |
| [Language guide](docs/LANGUAGE.md) | syntax, builtins, constants, limits |
| [Trigger reference](docs/TRIGGERS.md) | every wrapped trigger, argument and constant (generated) |
| [Block reference](docs/BLOCKS.md) | the hand-written block names (generated) |
| [Object names](docs/OBJECTS.md) | every named object, about 3,900 (generated) |
| [Using it with an AI](docs/USING_WITH_AI.md) | what to give an AI assistant, and what to check |
| [.gdlrust format](docs/GDLRUST_FORMAT.md) | the project file, byte for byte |
| [Cloudflare Worker](docs/WORKER.md) | running and deploying the web editor |
| [Examples](examples/) | runnable scripts: `blocks.gdl`, `triggers.gdl`, `demo.gdl` |

## Project layout

```
core/      language + codec library: lexer, parser, interpreter, trigger and block tables,
           .gdlvl codec, .gdlrust projects (no dependencies)
cli/       the `gdl` command
worker/    wasm-bindgen wrapper + Cloudflare Worker + editor page
docs/      guides; TRIGGERS.md, BLOCKS.md and OBJECTS.md are generated and checked by tests
tools/     gen_objects.py (regenerates the object and trigger tables), check_levels.py (checks real levels)
examples/  scripts and a small sample level
```

## Contributing

Issues and pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md). The most useful contributions are
new trigger entries (one table row each, see `core/src/triggers.rs`) and verifying keys against the 2.2 game.

## License and disclaimer

[MIT](LICENSE). This is an unofficial community tool, not affiliated with or endorsed by RobTop Games.
Geometry Dash is a trademark of its owner.
