# Using a `.gdlrust` project with an AI assistant

A `.gdlrust` file is plain text, so you can paste it, or attach it, to any AI assistant. The language (gdl) is new, though, and no
assistant has been trained on it, so how well it does depends on what you give it besides the file. This page says what to include
and where the limits are.

## What to give it

1. **The file you want changed**: all of it for a small project, or just the part you care about (see "big files" below).
2. **The repository, or at least these three files**: [LANGUAGE.md](LANGUAGE.md) (the language, 5 KB),
   [GDLRUST_FORMAT.md](GDLRUST_FORMAT.md) (the file format, 7 KB) and [TRIGGERS.md](TRIGGERS.md) (every trigger and its
   arguments; it is big, 130 KB, so an assistant that can search files is better than one that has to read it all).
   [OBJECTS.md](OBJECTS.md) lists every object name for `block("name", x, y)`.
3. **A sentence on what you want**, in game terms: "move group 7 up 90 units over 1.5 seconds when the player passes x = 600".

## Facts an assistant needs (and often gets wrong without them)

- A `.gdlrust` file has sections. **Only `%%% script` is meant to be edited.** The header and the level wrapper (the XML
  template) must stay exactly as they are, or the level won't compile or the game won't read it.
- A level that came from `gdl convert` has **the whole level as code** in `%%% script`: `block("brick", 300, 45)`,
  `move(330, 75, 7, 0, 90, 1)`, `rect(B_BASIC, 15, 15, 40, 1)`. Editing or deleting those lines edits the level.
- **Units:** a block is 30 units, so `x = 300` is 10 blocks along. An object's position is its centre, so the first block on
  the ground is `block("basic", 15, 15)`.
- **Groups are plain numbers** the level already uses (`add_group(o12, 7)`). New groups should come from `group()`, which
  never reuses one that exists.
- **`nil`** in a trigger call means "this property is not set in the level" (the game leaves out values at their default).
  Keep it as it is unless you mean to set the value.
- Trigger names, argument names and object names must exist. If it isn't in [TRIGGERS.md](TRIGGERS.md) or
  [OBJECTS.md](OBJECTS.md), it isn't there: use `obj(id, x, y)` and `set(handle, key, value)` for anything unnamed.
  Assistants tend to invent plausible-looking trigger names; the check below catches that straight away.
- The 84 triggers marked as generated in TRIGGERS.md take every argument by name and some arguments are only described as
  "property N", because the community data they come from has no better name. Don't assume what such an argument means.

## Big files

A level converted to code is large: roughly 400 bytes per object. A 5,000-object level is about 2 MB, which is more than most
assistants can read at once, and a 300,000-object level is over 100 MB. So:

- Don't paste the whole thing. Give it the lines you care about (for example everything touching group 7: `grep -n ", 7)" level.gdlrust`)
  and ask for the replacement lines.
- Or, if the assistant can run commands or search files, give it the repository and the file and let it look things up.
- Ask for **new code to add** (a new section at the end of the script) rather than a rewrite of the file.

## Check what it wrote

Never import an assistant's work into the game unchecked.

```sh
gdl run script.gdl          # runs just the script: errors name the line and what is wrong
gdl compile Level.gdlrust   # builds the level (the script is checked again)
```

`gdl run` also prints the objects the script makes, and the [web editor](WORKER.md) draws them. If it reports an unknown
function or argument, paste the error back to the assistant; the messages are specific. Then test the level in the game on a
**copy** of your level.

## A prompt that works

> I'm editing a Geometry Dash level with `gdl`. Read `docs/LANGUAGE.md`, `docs/GDLRUST_FORMAT.md` and look up anything else in
> `docs/TRIGGERS.md` and `docs/OBJECTS.md`; don't use a trigger or object name that isn't listed there. I'll give you part of the
> `%%% script` section of my project. Change only that script, keep one block per cell of 30 units, and give me just the lines to
> replace or add. Here is what I want: ...
