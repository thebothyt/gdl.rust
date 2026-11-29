//! gdl_core: a tiny scripting language that generates Geometry Dash level objects.
//!
//! Pipeline: source -> lexer -> parser (AST) -> interpreter -> objects -> level string.
//! `codec` handles the file side (.gdlvl: base64 / gzip / XML patching).

pub mod ast;
pub mod blocks;
pub mod codec;
pub mod decompile;
pub mod interp;
pub mod lexer;
pub mod level;
pub mod parser;
pub mod project;
pub mod triggers;

pub use level::{Obj, RunOutput};

/// Run a script and return JSON for the visual preview (never fails; errors are JSON too).
pub fn preview_json(source: &str) -> String {
    match run(source) {
        Ok(o) => o.to_json(),
        Err(e) => level::error_json(&e),
    }
}

/// Like [`preview_json`], but `group()` / `color()` start at the given ids, so the preview matches
/// what a project with objects (or a decompiled level) will compile to.
pub fn preview_json_with(source: &str, first_group: u32, first_color: u32) -> String {
    match run_with(source, first_group.max(1), first_color.max(1)) {
        Ok(o) => o.to_json(),
        Err(e) => level::error_json(&e),
    }
}

/// JSON describing the objects already in a .gdlvl file, for drawing under the script's objects.
pub fn base_json(file: &[u8]) -> String {
    match codec::level_objects(file) {
        Ok((header, objects)) => format!(
            "{{\"ok\":true,\"header\":{},\"objects\":{}}}",
            level::json_escape(&header),
            level::json_escape(&objects)
        ),
        Err(e) => level::error_json(&e),
    }
}

/// Run a script and return the objects it created plus anything it printed.
pub fn run(source: &str) -> Result<RunOutput, String> {
    run_with(source, 1, 1)
}

/// Like [`run`], but `group()` / `color()` start at the given ids (so a project that already
/// contains objects doesn't reuse their groups).
pub fn run_with(source: &str, first_group: u32, first_color: u32) -> Result<RunOutput, String> {
    let tokens = lexer::lex(source)?;
    let program = parser::parse(tokens)?;
    interp::execute_with(&program, first_group, first_color)
}

/// Convert a `.gdlvl` file into `.gdlrust` text.
pub fn level_to_project(file: &[u8], name: &str) -> Result<String, String> {
    project::Project::from_level(file, name)?.to_text()
}

/// Convert a `.gdlvl` file into `.gdlrust` text whose script is readable gdl code
/// (`block(...)`, `move(...)`, `rect(...)`) instead of raw object records. Falls back to keeping
/// the raw objects if the code can't be proven to rebuild the level exactly.
pub fn level_to_project_decompiled(file: &[u8], name: &str) -> Result<String, String> {
    project::Project::from_level_decompiled(file, name)?.0.to_text()
}

/// Compile `.gdlrust` text back into `.gdlvl` bytes.
pub fn compile_project(text: &str) -> Result<Vec<u8>, String> {
    Ok(project::Project::parse(text)?.compile()?.bytes)
}

/// Open a `.gdlrust` for the editor: its script, header and the objects already in the level.
/// Always returns JSON: {"ok":true,"name","script","header","objects"} or {"ok":false,"error"}.
pub fn project_open_json(text: &str) -> String {
    match project::Project::parse(text) {
        Ok(p) => {
            let (next_group, next_color) = p.next_free_ids();
            format!(
                "{{\"ok\":true,\"name\":{},\"script\":{},\"header\":{},\"objects\":{},\"has_template\":{},\"next_group\":{},\"next_color\":{}}}",
                level::json_escape(&p.name),
                level::json_escape(&p.script),
                level::json_escape(&p.header),
                level::json_escape(&p.objects_string()),
                p.template.is_some(),
                next_group,
                next_color
            )
        }
        Err(e) => level::error_json(&e),
    }
}

/// For the web editor: turn an uploaded `.gdlvl` into a new project whose script is readable code.
/// Returns JSON `{ok, project, name, script, objects, next_group, next_color, decompiled, note, summary}`:
/// `project` is the `.gdlrust` text (it carries the level's wrapper, so it compiles with no level
/// file); `objects` is empty when the level became code. Levels with more than `max_objects`
/// objects, and levels whose code can't be proven to rebuild them exactly, are kept as data
/// (`decompiled: false`, with a `note` saying why) so converting never loses anything. The cap
/// exists because decompiling checks every object by running it, which takes CPU time.
pub fn decompile_level_json(file: &[u8], name: &str, max_objects: usize) -> String {
    let raw = match project::Project::from_level(file, name) {
        Ok(p) => p,
        Err(e) => return level::error_json(&e),
    };
    let n = raw.objects.len();
    let (project, decompiled, note, summary) = if n > max_objects {
        let note = format!(
            "This level has {n} objects; the web editor turns up to {max_objects} into code, so they were kept as data. The `gdl convert` command has no such limit."
        );
        (raw, false, note, String::new())
    } else {
        match project::Project::from_level_decompiled(file, name) {
            Ok((p, rep)) if rep.verified => (p, true, String::new(), rep.summary()),
            Ok((p, rep)) => {
                let note = format!(
                    "The level couldn't be turned into code that rebuilds it exactly ({} record(s) unreadable), so its objects were kept as data. Nothing was lost.",
                    rep.skipped
                );
                (p, false, note, String::new())
            }
            Err(e) => return level::error_json(&e),
        }
    };
    let text = match project.to_text() {
        Ok(t) => t,
        Err(e) => return level::error_json(&e),
    };
    let (next_group, next_color) = project.next_free_ids();
    format!(
        "{{\"ok\":true,\"project\":{},\"name\":{},\"script\":{},\"objects\":{},\"next_group\":{},\"next_color\":{},\"decompiled\":{},\"note\":{},\"summary\":{}}}",
        level::json_escape(&text),
        level::json_escape(&project.name),
        level::json_escape(&project.script),
        level::json_escape(&project.objects_string()),
        next_group,
        next_color,
        decompiled,
        level::json_escape(&note),
        level::json_escape(&summary)
    )
}

#[cfg(test)]
mod example_tests {
    /// Every script in examples/ must keep running, so the docs never show broken code.
    #[test]
    fn all_examples_run() {
        for (name, src) in [
            ("demo.gdl", include_str!("../../examples/demo.gdl")),
            ("blocks.gdl", include_str!("../../examples/blocks.gdl")),
            ("triggers.gdl", include_str!("../../examples/triggers.gdl")),
        ] {
            let out = crate::run(src).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!out.objects.is_empty(), "{name} made no objects");
        }
    }

    #[test]
    fn editor_decompile_json() {
        let level = include_bytes!("../../examples/sample.gdlvl");
        let j = crate::decompile_level_json(level, "sample", 5000);
        assert!(j.starts_with("{\"ok\":true"), "{j}");
        assert!(j.contains("\"decompiled\":true") && j.contains("\"objects\":\"\""), "{j}");
        assert!(j.contains("Decompiled from"), "{j}");
        // over the cap: kept as data, with a note, still ok
        let j = crate::decompile_level_json(level, "sample", 1);
        assert!(j.contains("\"decompiled\":false") && j.contains("kept as data"), "{j}");
        assert!(!j.contains("\"objects\":\"\""), "{j}");
        // not a level at all
        assert!(crate::decompile_level_json(b"nope", "x", 5000).starts_with("{\"ok\":false"));
    }

    #[test]
    fn preview_and_open_json_carry_group_ids() {
        let j = crate::preview_json_with("let g = group()\nprint(g)", 7, 3);
        assert!(j.contains("\"7\""), "{j}");
        let level = include_bytes!("../../examples/sample.gdlvl");
        let text = crate::level_to_project_decompiled(level, "s").unwrap();
        let open = crate::project_open_json(&text);
        assert!(open.contains("\"next_group\":") && open.contains("\"next_color\":"), "{open}");
    }

    #[test]
    fn sample_level_decompiles_and_round_trips() {
        let level = include_bytes!("../../examples/sample.gdlvl");
        let text = crate::level_to_project_decompiled(level, "sample").unwrap();
        // the script holds code, and the objects now live in it
        assert!(text.contains("// Decompiled from"), "{text}");
        let p = crate::project::Project::parse(&text).unwrap();
        assert!(p.objects.is_empty(), "{text}");
        let back = crate::compile_project(&text).unwrap();
        let (h1, o1) = crate::codec::level_objects(level).unwrap();
        let (h2, o2) = crate::codec::level_objects(&back).unwrap();
        assert_eq!(h1, h2);
        // same objects with the same properties (key order inside a record may differ)
        let norm = |s: &str| -> Vec<std::collections::BTreeMap<String, String>> {
            s.split(';')
                .filter(|r| !r.is_empty())
                .map(|r| {
                    let parts: Vec<&str> = r.split(',').collect();
                    parts.chunks(2).map(|kv| (kv[0].to_string(), kv[1].to_string())).collect()
                })
                .collect()
        };
        assert_eq!(norm(&o1), norm(&o2));
    }

    #[test]
    fn sample_level_round_trips_through_gdlrust() {
        let level = include_bytes!("../../examples/sample.gdlvl");
        let text = crate::level_to_project(level, "sample").unwrap();
        assert!(text.contains("name: Sample Level"));
        let back = crate::compile_project(&text).unwrap();
        assert_eq!(
            crate::codec::level_objects(level).unwrap(),
            crate::codec::level_objects(&back).unwrap()
        );
    }
}
