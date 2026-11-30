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
- **Level file (.gdlvl)**: shows the level's existing objects underneath; *Patch & download* appends your script.
- **Convert level to code**: turns the chosen `.gdlvl` into readable gdl code in the editor (`block(...)`, `move(...)`,
  `rect(...)`, the same decompiler as `gdl convert`). The project it creates carries the level's wrapper, so after
  *Save .gdlrust* (or straight away) *Compile* works **with no `.gdlvl` chosen**. The level file input is cleared after
  converting, because patching the original with the code would add every object twice. Levels with more than 5,000
  objects, or whose code can't be proven to rebuild the level exactly, are opened as data instead (with a note); the
  `gdl convert` command has no such limit.
- **Project (.gdlrust)**: open a project, *Save .gdlrust* to download it, *Compile* to download a level.
  Choosing a `.gdlvl` and then saving makes a project from it (objects kept as data; use *Convert level to code* for code).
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
- **No level at all**: you can still write a script, see the preview and save a `.gdlrust`. Compiling needs somewhere to
  write, so either choose a `.gdlvl` (your objects are added to it) or start from *Convert level to code*.
- The preview starts `group()` / `color()` at the same ids that *Compile* will, so a project that already has objects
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
