# The .gdlrust format

A `.gdlrust` file is one plain UTF-8 text file holding a whole project. It is meant to be read, edited, diffed and
committed like source code.

**What it contains:** your script, the level header, and the level's XML wrapper (with the level string replaced by a
placeholder). A project made with `--raw` (or one that could not be decompiled) also holds the objects that were in the
level, as data.

**What it never contains:** cookies, browser storage, save-game data, account data you typed, or compiled binary.
The editor does not read or write any of those either. A project is exactly this file.

## Layout

```text
#gdlrust 1
name: My Level
created_with: gdl 0.1.0
wrap: base64
k4: compressed
header: kS38,1_40_2_125_3_255
first_group: 5
first_color: 1
%%% script
let g = group()
...
%%% objects
1,1,2,15,3,15,57,4
1,8,2,45,3,15
%%% template
<?xml version="1.0"?>
<plist ...><dict><k>k2</k><s>My Level</s><k>k4</k><s>{{LEVEL}}</s></dict></plist>
```

| part | meaning |
|---|---|
| `#gdlrust 1` | magic and format version. Files with a newer version are rejected with a clear message |
| `name` | project name (taken from the level's name when converting) |
| `created_with` | informational; ignored when reading |
| `wrap` | outer layer of the original `.gdlvl`: `xml`, `gzip`, `base64` or `base64-urlsafe` |
| `k4` | `compressed` if the level string was gzip + base64, `raw` if plain text |
| `header` | the level header (colours, settings), kept verbatim |
| `first_group`, `first_color` | optional. The first group / colour id that `group()` and `color()` may hand out. Written when a level is decompiled, because its objects then live in the script and their ids can't be found by scanning `%%% objects` |
| `%%% script` | your gdl script. After `gdl convert` this is the level itself, as readable code |
| `%%% objects` | objects kept as data, one record per line, without the trailing `;`. Empty after a normal `gdl convert`, because the objects are in the script |
| `%%% template` | the level XML with the level string replaced by `{{LEVEL}}`. Optional |

Section markers are lines starting with `%%% `. They can never start a valid script line (`%` is an operator), so a
script cannot collide with them. Unknown header keys are ignored, so newer tools can add fields without breaking old
files.

## Converting and compiling

```text
.gdlvl  --convert-->  .gdlrust  --compile-->  .gdlvl
```

`gdl convert Level.gdlvl` decodes the level, stores its header and wrapper, and **decompiles its objects into gdl
code** in the script section (see below). Compiling again gives a level with the **same header and the same objects**.
(The bytes can differ because the gzip stream is re-encoded, and the properties inside a record are written in
ascending key order; the content does not change.) This is covered by tests for every supported wrapping.

`gdl convert --raw Level.gdlvl` is the older behaviour: the objects are stored as data under `%%% objects` and the
script starts empty.

## Decompiling

The decompiler turns each object into the most readable code that rebuilds it **exactly**:

1. `block("brick", x, y)` or a wrapped trigger call such as `move(x, y, group, dx, dy, secs, easing = EASE_OUT)`, with
   named constants (`EASE_IN_OUT`, `OP_ADD`, `CMP_GTE`...) where the value matches one;
2. otherwise `trigger(ID_X, x, y)` / `obj(id, x, y)`, then `set(...)` for the other properties;
3. as a last resort `obj(1, 0, 0)` and a `set(...)` for every property.

Groups become `add_group(o12, 7)`, rotation, scale, flips, z layer and colours use their helpers, and runs of identical
plain objects on the 30-unit grid become one `rect(...)`. Properties the game left out are written as `nil` (see the
[language guide](LANGUAGE.md#nil-leave-a-property-unset)), so no value is ever invented.

Every object's code is run through the real interpreter and compared with the original, and so is the finished script.
If anything doesn't match, or the level is bigger than the interpreter's object limit (150,000), `gdl convert` keeps the
objects as data instead and says so. `gdl decompile Level.gdlvl` prints the code and reports how many objects were
written as readable calls and how many needed `obj()` / `set()`.

`gdl compile Project.gdlrust` runs the script and writes:

```text
header ; imported objects ; objects made by the script
```

back into the template, re-applying the original `wrap` and `k4` encoding. Imported objects are never altered or
reordered.

**Group and colour ids.** Before running the script, the tool scans the imported objects and starts `group()` and
`color()` above the highest group / colour id they use, so new groups don't collide with existing ones. (It checks
properties 57, 51, 71 and 21 to 23. Ids you pick by hand are yours to manage.) For a decompiled project the objects are
in the script, so `first_group` / `first_color` carry that starting point instead.

**Fresh projects.** `gdl new Name` makes a project with no template, which cannot be compiled alone. Compile it into a
level with `gdl compile Name.gdlrust --into Level.gdlvl`, which appends the script's objects to that level.

## Safety

- Compiling and converting never modify the input. Output goes to a new file (`<name>.compiled.gdlvl`,
  `<name>.gdlrust`), and an existing file is never replaced without `--force`.
- Keep backups of levels anyway. The output has been checked structurally and by round-trip tests, but not
  exhaustively inside the game.
