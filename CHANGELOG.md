# Changelog

## Unreleased

### Added
- 45 table-driven Geometry Dash 2.2 triggers, including gradient, camera, song/SFX, pickup, count, item edit,
  item compare, timers, collision and random. Generated reference in `docs/TRIGGERS.md`.
- Named arguments for calls: `move(0, 0, 1, 0, 60, 2, easing = EASE_OUT)`, also for user functions.
- Constants for easing, item operators, comparisons, camera, gradient layers and blends.
- Block catalog (`block()`, `rect()`, `B_*` constants), 92 entries; helpers `set_rotation`, `set_scale`, `flip_x`,
  `flip_y`, `set_z`, `set_color`, `set_detail_color`.
- **Decompiler.** `gdl convert Level.gdlvl` now writes the level as readable gdl code (`block(...)`, trigger calls,
  `add_group(...)`, `rect(...)`) in the project's script instead of raw object records. Each object is checked by running
  its code, and the whole script is checked against the original objects; if that can't be proven the objects are kept as
  data as before. `gdl convert --raw` keeps the old behaviour, and `gdl decompile` prints the code.
- **Editor redesign.** The page is now a tool layout: a toolbar with four plainly named actions (*Open level*, *Open project*,
  *Save project*, *Export level*), a status line that says what is open and what Export will do, the script (with line
  numbers) beside the picture, and a Script/Picture switch on phones. *Export level* explains in a short dialog when it needs a
  level file instead of failing, *More* holds the rarer tools, and errors have a *Go to line* link. The picture is a dark
  blueprint with a ground band and distance markers; a long level opens at a readable zoom instead of a thin strip. Fixed on
  the way: the picture was blank when first opened on the phone's second tab, and the status line collapsed on phones.
- **Saved `.gdlrust` files keep their name.** The editor labelled the download `text/plain`, so some browsers and phones
  renamed it to `.gdlrust.txt`. It is now a generic binary download, and opening `Name.gdlrust.txt` saves back as
  `Name.gdlrust`.
- **Editor drawing.** Objects are drawn by shape and size instead of all as 30 x 30 squares: hitboxes for gameplay
  objects, name rules for the rest (circles, particles, gears, slopes, spikes, slabs, portals, pads), plus each object's
  scale, rotation and flips. Named portals, pads and orbs are labelled with their name instead of being drawn as
  trigger diamonds with a bare id (the unlinked blue teleport portal was one). The grid has a darker line every 10
  blocks, labelled in units, and hovering shows the exact coordinates. New `geometry` module in the core; the
  generator also reads the hitbox table.
- **Every trigger and (nearly) every block.** 84 more triggers are wrapped (129 in all: shaders, area / enter /
  edit-area effects, keyframes, advanced follow, particles, UI, events and more) and about 3,900 objects have names, so
  `gdl convert` no longer leaves bare ids: on 37 real levels (about 700,000 objects) 98% of objects became readable calls,
  up from 18%. The new tables are generated from the data tables of gmdkit (MIT, see NOTICE.md) by
  `tools/gen_objects.py`; the hand-written tables always win. New: `gdl blocks --all`, `docs/OBJECTS.md`, `P_*` names.
- **Decompiler on real data.** `180.0` and `180` are the same number; repeated properties keep the last value (as the
  game does); start-position `kA*` text keys work (`set(h, "kA9", 1)`); the check runs in bounded pieces, big scripts run
  statement by statement, and `gdl compile` has no object limit, so a 310,000-object level converts and compiles back
  with no differences. Constants are one shared table, which made conversion about three times faster.
  `tools/check_levels.py` checks real levels end to end.
- **Web editor.** New *Convert level to code* button (`POST /api/decompile`): the chosen `.gdlvl` becomes readable code in
  the editor, and the project it makes compiles with no `.gdlvl` chosen. The preview now starts `group()` / `color()` at
  the ids *Compile* will use (`/api/preview?g=&c=`), and the script limit is 1 MB so decompiled levels fit.
- `nil` for a trigger argument leaves that property unset (the game omits defaults), so decompiled levels rebuild
  exactly. `.gdlrust` gains optional `first_group` / `first_color` lines.
- `.gdlrust` project format; `gdl new`, `gdl convert` (both directions) and `gdl compile`; `gdl run` accepts `.gdlrust`.
- `group()`/`color()` skip ids already used by a project's imported objects.
- Web editor: open/save/compile `.gdlrust`, unsaved-changes warning, shapes for spikes, slabs, orbs and pads,
  labels for the new triggers.
- Documentation overhaul, examples, contributor guide and CI.

### Changed
- `move`, `alpha`, `toggle`, `pulse`, `color_trigger`, `spawn`, `rotate`, `shake` and `stop` now come from the trigger
  table. Existing calls produce the same output; each gained optional named settings.
