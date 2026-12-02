# The web editor and Cloudflare Worker

`worker/` wraps the Rust core in WebAssembly (`wasm-bindgen`) and serves an editor page from a Cloudflare Worker.

## Run it locally

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd worker
wasm-pack build --target web --out-dir pkg
npx wrangler dev          # open the printed URL; works from a phone on the same network
```

## Deploy

```sh
cd worker
wasm-pack build --target web --out-dir pkg
npx wrangler deploy
```

If you deploy through Cloudflare's Git integration instead, set the project's root directory to `worker` and use
`wasm-pack build --target web --out-dir pkg` as the build step. Check your project's Builds settings for how it treats
non-production branches (preview builds). The Worker needs the compiled `pkg/` folder, which is not committed.

## What the editor does

- Redraws a preview 350 ms after you stop typing (blocks, spikes, slabs, orbs and pads as shapes, triggers as labelled
  diamonds, dashed lines from a trigger to the objects in its group).
- Tap an object to see its properties and highlight the script line that made it.
- **Four actions, in two pairs.** *Open level* and *Open project* bring work in; *Save project* and *Export level* take it
  out. A status line under the toolbar always says what is open and what Export will do.
  - **Open level** (`.gdlvl`) turns the level into readable gdl code in the editor (`block(...)`, `move(...)`, `rect(...)`;
    the same decompiler as `gdl convert`). The project it makes carries the level's own settings. Levels with more than
    5,000 objects, or whose code can't be proven to rebuild the level exactly, are opened with their objects kept as
    data instead, and the status line says so. The `gdl convert` command has no such limit.
  - **Open project** (`.gdlrust`) loads a saved project. A name ending `.gdlrust.txt`, which some phones produce, opens
    fine and is saved back as `.gdlrust`.
  - **Save project** downloads the `.gdlrust`. It **never needs a level**: a script on its own can be saved. The status
    line shows *Not saved yet* after an edit and *Saved* after saving; Ctrl+S (or Cmd+S) saves too.
  - **Export level** downloads a `.gdlvl`. This is the one step that needs a level to write into, because a `.gdlvl`
    carries the settings the game expects and gdl can't make those up. If the project came from a level (Open level, or a
    project saved from one) the level is already inside and Export just works. Otherwise a short dialog explains this and
    asks you to choose a `.gdlvl`; your script's objects are added to a copy of it, and the file you chose is not changed.
- **More** holds the rarer tools: *Add this script to a level file* (shows that level's objects in grey underneath, then
  downloads the level with your script added), *Look inside a level file*, and *List a level file's objects*.
- **Shapes and sizes**: objects are drawn as what they are, not all as squares. Gameplay objects use their real
  hitbox from the community tables (blocks and slabs as rectangles of that size, slopes and spikes as triangles,
  sawblades and orbs as circles, pads low in their cell, portals tall at 34 x 86). Everything else is classified by
  the words in its name: `pulsing_circle`, `glow_ball_particle` and `large_colored_gear` are round,
  `wavy_black_slope` is a slope, and so on; anything unrecognised is a 30 x 30 square. An object's own **scale**
  (properties 32, 128, 129), **rotation** and **flips** are applied. This is an approximation of the art, not the
  game's renderer: the real sprite sizes of decorations aren't in any data this tool uses, so a decoration is drawn at
  its natural 30 units, then scaled.
- **Named portals, pads, orbs and pickups**: objects that carry the interactive flag are labelled with their name when
  you zoom in, and are only drawn as trigger diamonds if they really are triggers.
- **Grid and coordinates**: each square is one block (30 units); a darker line every 10 blocks (300 units) is labelled
  in units. Hovering shows `x`, `y` and the block the pointer is in, so positions can be read off exactly.
- **Labels**: every wrapped trigger (all 129, not just the hand-written ones) is drawn as a labelled diamond, and tapping
  an object shows its name, e.g. `id 2905 (shader_shockwave...)`. The names come from the Rust core, so they match the
  command line tool.
- **Errors** appear under the script with the line number and, where it helps, the valid arguments. *Go to line N*
  jumps to it. The script has line numbers (hidden for scripts over 5,000 lines, such as a whole level).
- **The view.** The picture is a dark blueprint with a ground band below y = 0 and distance markers every 300 units. A
  level too long to read at once opens at its start at a readable zoom; *fit* shows all of it. On a phone the Script and
  Picture views are switched with two tabs.
- The preview starts `group()` / `color()` at the same ids that *Export level* will, so a project that already has objects
  (or a decompiled level) previews the same groups it compiles to.

## Privacy

No cookies, localStorage, sessionStorage, KV, D1 or R2. Uploaded files are processed in memory for the request and
returned. The page warns before you close it with unsaved changes, because nothing is saved for you.

## API

All endpoints are `POST`. Limits: 10 MB per file, 1 MB per script (a decompiled level is a large script), and 5,000
objects for `/api/decompile`, because decompiling checks every object by running it.

| path | body | returns |
|---|---|---|
| `/api/preview` | script text; optional query `?g=N&c=N` (first group / colour id for `group()` / `color()`) | JSON `{ok, objects, lines, logs}` or `{ok:false, error}` |
| `/api/check` | script text | plain-text report |
| `/api/base` | multipart `file` (.gdlvl) | JSON of the level's objects |
| `/api/inspect` | multipart `file` | layout dump |
| `/api/objects` | multipart `file` | one line per object |
| `/api/patch` | multipart `file` + `script` | patched `.gdlvl` download |
| `/api/decompile` | multipart `file` (.gdlvl), optional `name` | JSON `{ok, project, name, script, objects, next_group, next_color, decompiled, note, summary}`: `project` is the new `.gdlrust` text, `script` the code, `objects` empty when the level became code |
| `/api/open` | `.gdlrust` text | JSON `{ok, name, script, header, objects, has_template, next_group, next_color}` |
| `/api/save` | multipart `project`, `script`, `name`, optional `file` | `.gdlrust` text |
| `/api/compile` | multipart `project`, `script`, `name`, optional `file` | compiled `.gdlvl` download |
