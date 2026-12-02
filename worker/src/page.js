// The editor page (HTML + CSS + JS in one string). Kept in its own file so index.js stays small.
// String.raw keeps the backslashes in the page script exactly as written.

export const DEMO = String.raw`let stairs = group()

for i in 0..10 {
  let b = obj(1, 15 + i * 30, 15 + i * 30)
  add_group(b, stairs)
}

move(400, 15, stairs, 0, 90, 1.5)
print("done")
`;

export const PAGE = String.raw`<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>gdl editor</title>
<style>
  :root {
    color-scheme: light dark;
    --bg: #f5f6f8; --surface: #ffffff; --strip: #eaeef6; --line: #d3d9e4; --hover: #eef1f7;
    --ink: #1a2338; --muted: #596580; --accent: #2150d4; --accent-ink: #ffffff; --danger: #b81d4a;
    --ui: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
    --code: ui-monospace, "Cascadia Mono", "SF Mono", Menlo, Consolas, monospace;
    --mark: ui-rounded, "Arial Rounded MT Bold", "Nunito", system-ui, sans-serif;
    /* the picture is always a dark blueprint, in both themes */
    --stage: #13264a; --ground: #0b1630; --groundline: #4c74d9; --grid: #b4cdff12; --gridm: #b4cdff2e;
    --stagefg: #d7e3ff; --base: #7f93bd; --mine: #f2f6ff; --trig: #ffa63d; --sel: #ff4f93;
  }
  @media (prefers-color-scheme: dark) {
    :root { --bg: #0f1522; --surface: #151c2c; --strip: #1b2438; --line: #2a3550; --hover: #1d2740;
      --ink: #e4e9f5; --muted: #97a3bd; --accent: #7ea0ff; --accent-ink: #0b1430; --danger: #ff7a9c; }
  }
  * { box-sizing: border-box; }
  body { margin: 0; display: flex; flex-direction: column; min-height: 100vh; min-height: 100dvh; background: var(--bg); color: var(--ink); font: 15px/1.45 var(--ui); }
  button, input, textarea { font: inherit; color: inherit; }
  :focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; padding: 10px 16px; background: var(--surface); border-bottom: 1px solid var(--line); }
  .brand { font: 800 23px/1 var(--mark); letter-spacing: -0.03em; }
  .pname { font-weight: 600; width: 16ch; max-width: 100%; padding: 6px 8px; border: 1px solid transparent; border-radius: 6px; background: transparent; }
  .pname:hover { border-color: var(--line); }
  .pname:focus { border-color: var(--accent); outline: none; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px 20px; margin-left: auto; align-items: center; }
  .group { display: flex; gap: 6px; }
  .btn { padding: 7px 12px; font-weight: 600; background: var(--surface); border: 1px solid var(--line); border-radius: 6px; cursor: pointer; }
  .btn:hover { background: var(--hover); }
  .btn.primary { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .btn.primary:hover { filter: brightness(1.08); }
  .btn.quiet { border-color: transparent; background: transparent; }
  .link { padding: 0; border: 0; background: none; color: var(--accent); font-weight: 600; text-decoration: underline; cursor: pointer; }

  .menuwrap { position: relative; }
  .menu { position: absolute; right: 0; top: calc(100% + 6px); z-index: 20; width: 300px; padding: 6px; background: var(--surface); border: 1px solid var(--line); border-radius: 10px; box-shadow: 0 10px 30px #0000002e; }
  .menu button { display: block; width: 100%; padding: 8px 10px; text-align: left; border: 0; border-radius: 6px; background: none; cursor: pointer; }
  .menu button:hover { background: var(--hover); }
  .menu b { display: block; font-weight: 600; }
  .menu span { display: block; font-size: 13px; color: var(--muted); }
  [hidden] { display: none !important; }

  .strip { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; min-height: 40px; padding: 8px 16px; font-size: 14px; background: var(--strip); border-bottom: 1px solid var(--line); }
  .strip .unsaved { margin-left: auto; color: var(--muted); }

  .tabs { display: none; padding: 8px 16px 0; gap: 6px; background: var(--bg); }
  .tab { padding: 7px 16px; font-weight: 600; border: 1px solid var(--line); border-radius: 6px; background: var(--surface); cursor: pointer; }
  .tab[aria-selected="true"] { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }

  main { flex: 1; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr); min-height: 0; }
  .pane { display: flex; flex-direction: column; min-height: 0; min-width: 0; }
  .script { background: var(--surface); border-right: 1px solid var(--line); }
  .editor { flex: 1 1 0; display: flex; min-height: 160px; overflow: hidden; }
  #gutter { margin: 0; padding: 12px 8px 12px 12px; min-width: 3.4ch; text-align: right; overflow: hidden; color: var(--muted); font: 14px/21px var(--code); user-select: none; border-right: 1px solid var(--line); }
  #script { flex: 1; min-width: 0; padding: 12px; border: 0; border-radius: 0; resize: none; background: transparent; font: 14px/21px var(--code); white-space: pre; overflow: auto; tab-size: 2; }
  #script:focus-visible { outline: none; box-shadow: inset 0 0 0 2px var(--accent); }
  #console { flex: none; padding: 10px 16px; border-top: 1px solid var(--line); font-size: 14px; max-height: 38%; overflow: auto; }
  #status.bad { color: var(--danger); font-weight: 500; }
  #out { margin: 8px 0 0; padding: 10px; font: 13px/1.45 var(--code); white-space: pre-wrap; word-break: break-word; background: var(--bg); border-radius: 6px; }

  .stage { background: var(--stage); }
  #view { position: relative; flex: 1 1 0; min-height: 0; background: var(--stage); overflow: hidden; }
  canvas { position: absolute; inset: 0; display: block; width: 100%; height: 100%; touch-action: none; cursor: grab; }
  #key { position: absolute; left: 10px; top: 8px; max-width: calc(100% - 70px); display: flex; flex-wrap: wrap; gap: 2px 14px; font-size: 12px; color: var(--stagefg); pointer-events: none; }
  #key i { display: inline-block; width: 10px; height: 10px; margin-right: 5px; vertical-align: -1px; border-radius: 2px; }
  #key em { font-style: normal; opacity: .7; }
  #coord { position: absolute; left: 10px; bottom: 8px; padding: 1px 7px; font: 12px/1.5 var(--code); color: var(--stagefg); background: #0b1630cc; border-radius: 4px; pointer-events: none; }
  #coord:empty { display: none; }
  #zoom { position: absolute; right: 10px; top: 8px; display: flex; flex-direction: column; gap: 4px; }
  #zoom button { width: 34px; padding: 4px 0; font-size: 18px; line-height: 1.1; color: var(--stagefg); background: #0b1630cc; border: 1px solid #b4cdff40; border-radius: 6px; cursor: pointer; }
  #zoom button:hover { background: #1b3466; }
  #info { flex: none; padding: 10px 16px; min-height: 4.4em; max-height: 32%; overflow: auto; font: 13px/1.45 var(--code); white-space: pre-wrap; overflow-wrap: anywhere; background: var(--surface); border-top: 1px solid var(--line); }

  .fine { margin: 0; padding: 8px 16px; font-size: 13px; color: var(--muted); border-top: 1px solid var(--line); background: var(--surface); }

  .scrim { position: fixed; inset: 0; z-index: 30; display: grid; place-items: center; padding: 16px; background: #080e1c80; }
  .box { width: min(440px, 100%); padding: 22px; background: var(--surface); border-radius: 10px; box-shadow: 0 14px 44px #00000047; }
  .box h2 { margin: 0 0 8px; font: 700 18px/1.3 var(--ui); }
  .box p { margin: 0 0 18px; }
  .box .row { display: flex; flex-wrap: wrap; gap: 8px; justify-content: flex-end; }

  /* on a wide screen the app fills the window and each pane scrolls on its own */
  @media (min-width: 820px) { body { height: 100vh; height: 100dvh; } }
  @media (max-width: 819px) {
    .actions { margin-left: 0; width: 100%; }
    .tabs { display: flex; }
    main { display: block; }
    .pane { display: none; height: calc(100vh - 215px); height: calc(100dvh - 215px); min-height: 440px; }
    main.show-script .script, main.show-stage .stage { display: flex; }
    .script { border-right: 0; }
    .menu { right: auto; left: 0; }
  }
</style></head><body>
<header class="bar">
  <div class="brand">gdl</div>
  <input id="pname" class="pname" value="project" aria-label="Project name" spellcheck="false" autocomplete="off" maxlength="60">
  <div class="actions">
    <div class="group">
      <button id="openlevel" class="btn">Open level</button>
      <button id="openproject" class="btn">Open project</button>
    </div>
    <div class="group">
      <button id="saveproj" class="btn primary">Save project</button>
      <button id="compile" class="btn">Export level</button>
    </div>
    <div class="menuwrap">
      <button id="more" class="btn quiet" aria-haspopup="true" aria-expanded="false" aria-controls="moremenu">More</button>
      <div id="moremenu" class="menu" hidden>
        <button id="m-patch"><b>Add this script to a level file</b><span>Keeps that level's own objects and downloads a new file.</span></button>
        <button id="m-inspect"><b>Look inside a level file</b><span>Shows its layout and settings.</span></button>
        <button id="m-objects"><b>List a level file's objects</b><span>Every object id with its raw properties.</span></button>
      </div>
    </div>
  </div>
</header>
<div id="strip" class="strip" role="status" aria-live="polite"></div>
<div class="tabs" role="tablist" aria-label="View">
  <button id="tab-script" class="tab" role="tab" aria-selected="true">Script</button>
  <button id="tab-stage" class="tab" role="tab" aria-selected="false">Picture</button>
</div>
<main id="main" class="show-script">
  <section class="pane script" aria-label="Script">
    <div class="editor">
      <pre id="gutter" aria-hidden="true">1</pre>
      <textarea id="script" wrap="off" spellcheck="false" autocapitalize="off" autocorrect="off" aria-label="Script">__DEMO__</textarea>
    </div>
    <div id="console">
      <div id="status" aria-live="polite"></div>
      <pre id="out" hidden></pre>
      <button id="hideout" class="link" hidden>Hide details</button>
    </div>
  </section>
  <section class="pane stage" aria-label="Picture">
    <div id="view">
      <canvas id="cv" aria-label="Picture of the level"></canvas>
      <div id="key"><span><i style="background:var(--base)"></i>In the level</span><span><i style="background:var(--mine)"></i>Your script</span><span><i style="background:var(--trig)"></i>Trigger</span><span><i style="background:var(--sel)"></i>Selected</span><em>1 square = 1 block = 30 units; darker line every 10 blocks</em></div>
      <div id="coord"></div>
      <div id="zoom"><button id="zin" aria-label="Zoom in">+</button><button id="zout" aria-label="Zoom out">&minus;</button><button id="fit" aria-label="Fit everything" style="font-size:13px">fit</button></div>
    </div>
    <div id="info"></div>
  </section>
</main>
<p class="fine">Nothing is stored on the server or in this browser. Your work lives in the project file you save.</p>

<div id="dlg" class="scrim" hidden><div class="box" role="dialog" aria-modal="true" aria-labelledby="dlg-title"><h2 id="dlg-title"></h2><p id="dlg-body"></p><div class="row" id="dlg-actions"></div></div></div>
<input type="file" id="levelfile" accept=".gdlvl,.gmd" hidden>
<input type="file" id="projfile" accept=".gdlrust,.txt,text/plain" hidden>
<input type="file" id="pickfile" accept=".gdlvl,.gmd" hidden>

<script>
(function () {
  var $ = function (id) { return document.getElementById(id); };
  var scriptEl = $("script"), out = $("out"), info = $("info"), status = $("status");
  var cv = $("cv"), ctx = cv.getContext("2d");

  // ---- names: OBJ.triggers = a short label for every trigger, OBJ.names = the script name of every
  // object the tool knows (both come from the Rust core, so they never drift from the command line tool) ----
  var OBJ = __OBJECTS__;
  var NAMES = { 901: "MOVE", 1346: "ROTATE", 1585: "ANIM", 1006: "PULSE", 1611: "COUNT", 1007: "ALPHA",
    1049: "TOGGLE", 1347: "FOLLOW", 1268: "SPAWN", 1616: "STOP", 1595: "TOUCH", 1811: "ICOUNT", 1812: "DEATH",
    1814: "FOLLOWY", 1815: "COLL", 1817: "PICKUP", 1818: "BGON", 1819: "BGOFF", 1520: "SHAKE", 899: "COLOR",
    1612: "HIDE", 1613: "SHOW", 3619: "ITEMEDIT", 3620: "ITEMCMP", 2903: "GRADIENT", 1913: "ZOOM", 1914: "STATIC",
    1916: "OFFSET", 2015: "CAMROT", 2062: "EDGE", 2925: "CAMMODE", 1934: "SONG", 3602: "SFX", 3614: "TIMER",
    3615: "TIMEEVT", 3617: "TIMECTL", 1912: "RANDOM", 2068: "ADVRAND", 3618: "RESET", 3609: "ICOLL", 2066: "GRAVITY",
    1935: "TIMEWARP", 3606: "BGSPEED", 3600: "END", 2067: "SCALE", 1917: "REVERSE" };
  for (var tid in OBJ.triggers) if (NAMES[tid] === undefined) NAMES[tid] = OBJ.triggers[tid];

  // ---- shapes: OBJ.shapes[id] = [shape, width, height, sitsOnBottom] for every object that is not a
  // plain 30 x 30 square (from the Rust core: hitbox table for gameplay objects, names for the rest) ----
  var SQUARE = ["rect", 30, 30, 0];
  function shapeOf(id) { return OBJ.shapes[id] || SQUARE; }
  function pretty(id) { return (OBJ.names[id] || String(id)).replace(/_/g, " "); }


  // ---- parse "k,v,k,v;k,v..." into drawable objects ----
  function parseObjects(str, source) {
    var res = [];
    var recs = (str || "").split(";");
    for (var i = 0; i < recs.length; i++) {
      var r = recs[i]; if (!r) continue;
      var p = r.split(","), o = { raw: r, src: source, idx: i, line: 0, props: {} };
      for (var j = 0; j + 1 < p.length; j += 2) o.props[p[j]] = p[j + 1];
      o.id = parseInt(o.props["1"], 10); o.x = parseFloat(o.props["2"]); o.y = parseFloat(o.props["3"]);
      if (!isFinite(o.x) || !isFinite(o.y)) continue;
      // a trigger is drawn as a diamond: the wrapped triggers, and unknown objects with the interactive
      // flag. Named portals, pads and orbs also carry that flag but are drawn as what they are.
      o.trigger = NAMES[o.id] !== undefined || (o.props["36"] === "1" && !OBJ.names[o.id] && !OBJ.shapes[o.id]);
      o.groups = o.props["57"] ? o.props["57"].split(".") : [];
      o.target = o.props["51"] || null;
      res.push(o);
    }
    return res;
  }

  var base = [], mine = [], lines = [], selected = null;
  var cam = { x: 0, y: 0, s: 1 };            // world->screen: sx = (x - cam.x) * s ; sy = H - (y - cam.y) * s

  function sizeCanvas() {
    var r = cv.getBoundingClientRect(), d = window.devicePixelRatio || 1;
    cv.width = Math.max(1, Math.round(r.width * d)); cv.height = Math.max(1, Math.round(r.height * d));
    ctx.setTransform(d, 0, 0, d, 0, 0);
  }
  function W() { return cv.getBoundingClientRect().width; }
  function H() { return cv.getBoundingClientRect().height; }
  function toScreen(x, y) { return [(x - cam.x) * cam.s, H() - (y - cam.y) * cam.s]; }
  function toWorld(sx, sy) { return [sx / cam.s + cam.x, (H() - sy) / cam.s + cam.y]; }

  // Show everything. A level too long to read in one view (blocks under about 12 px) opens at its start
  // instead, at a readable zoom; the "fit" button (all = true) still shows the whole thing.
  var needsFit = false;                      // set when asked to fit while the picture was hidden
  function fit(all) {
    if (W() < 2 || H() < 2) { needsFit = true; return; }
    var items = base.concat(mine);
    if (!items.length) { cam.x = -30; cam.y = -30; cam.s = 1; draw(); return; }
    var x0 = 1e18, y0 = 1e18, x1 = -1e18, y1 = -1e18;
    items.forEach(function (o) { x0 = Math.min(x0, o.x); x1 = Math.max(x1, o.x); y0 = Math.min(y0, o.y); y1 = Math.max(y1, o.y); });
    var pad = 45, w = Math.max(x1 - x0, 60) + pad * 2, h = Math.max(y1 - y0, 60) + pad * 2;
    var s = Math.min(W() / w, H() / h);
    if (all !== true && s < 0.4) {
      var s0 = 0.8, reach = x0 + W() / s0, top = 0;
      items.forEach(function (o) { if (o.x <= reach) top = Math.max(top, o.y + 15); });
      s = Math.max(0.4, Math.min(s0, H() / (top + 105)));
      cam.s = s; cam.x = x0 - 45; cam.y = -45;
    } else {
      cam.s = s;
      cam.x = (x0 + x1) / 2 - W() / cam.s / 2; cam.y = (y0 + y1) / 2 - H() / cam.s / 2;
    }
    draw();
  }

  function css(name) { return getComputedStyle(document.documentElement).getPropertyValue(name).trim(); }

  function num(v, dflt) { var n = parseFloat(v); return isFinite(n) ? n : dflt; }

  // The size an object is drawn at, in level units: its shape's natural size times its own scale
  // properties (32 = scale, 128 = scale x, 129 = scale y).
  function sizeOf(o) {
    var g = shapeOf(o.id), k = num(o.props["32"], 1), sx = num(o.props["128"], 1), sy = num(o.props["129"], 1);
    return [Math.abs(g[1] * k * sx), Math.abs(g[2] * k * sy)];
  }

  function drawObj(o, color, isSel) {
    var p = toScreen(o.x, o.y), half = 15 * cam.s, g = shapeOf(o.id), sz = sizeOf(o);
    var reach = Math.max(sz[0], sz[1]) * cam.s;
    if (p[0] < -reach || p[1] < -reach || p[0] > W() + reach || p[1] > H() + reach) return;
    ctx.fillStyle = color; ctx.strokeStyle = color;
    if (o.trigger) {
      var r = Math.max(3, half * 0.8);
      ctx.beginPath(); ctx.moveTo(p[0], p[1] - r); ctx.lineTo(p[0] + r, p[1]); ctx.lineTo(p[0], p[1] + r); ctx.lineTo(p[0] - r, p[1]); ctx.closePath();
      ctx.globalAlpha = 0.85; ctx.fill(); ctx.globalAlpha = 1;
      if (cam.s > 0.5) { ctx.font = "10px system-ui"; ctx.fillStyle = css("--stagefg"); ctx.textAlign = "center"; ctx.fillText(NAMES[o.id] || String(o.id), p[0], p[1] - r - 3); }
    } else {
      ctx.globalAlpha = o.src === "base" ? 0.55 : 0.9;
      var rot = num(o.props["6"], 0) * Math.PI / 180;
      var w = Math.max(2, sz[0] * cam.s), h = Math.max(2, sz[1] * cam.s);
      // objects that sit on the floor of their cell (slabs, pads, small spikes) are centred lower
      var cy = g[3] ? half - h / 2 : 0;
      ctx.save(); ctx.translate(p[0], p[1]); ctx.rotate(rot);
      ctx.scale(o.props["4"] === "1" ? -1 : 1, o.props["5"] === "1" ? -1 : 1);
      if (g[0] === "circle") { ctx.beginPath(); ctx.ellipse(0, cy, w / 2, h / 2, 0, 0, 6.2832); ctx.fill(); }
      else if (g[0] === "spike") { ctx.beginPath(); ctx.moveTo(-w / 2, cy + h / 2); ctx.lineTo(0, cy - h / 2); ctx.lineTo(w / 2, cy + h / 2); ctx.closePath(); ctx.fill(); }
      else if (g[0] === "slope") { ctx.beginPath(); ctx.moveTo(-w / 2, cy + h / 2); ctx.lineTo(w / 2, cy + h / 2); ctx.lineTo(w / 2, cy - h / 2); ctx.closePath(); ctx.fill(); }
      else if (g[0] === "portal") { ctx.globalAlpha *= 0.5; ctx.fillRect(-w / 2, cy - h / 2, w, h); ctx.globalAlpha *= 2; ctx.lineWidth = 2; ctx.strokeRect(-w / 2, cy - h / 2, w, h); }
      else if (g[0] === "pad") ctx.fillRect(-w / 2, cy - h / 2, w, h);
      else ctx.fillRect(-w / 2, cy - h / 2, g[1] === 30 && g[2] === 30 && w > 4 ? w - 1 : w, g[1] === 30 && g[2] === 30 && h > 4 ? h - 1 : h);
      ctx.restore();
      ctx.globalAlpha = 1;
      // name the interactive objects (portals, pads, orbs, pickups) so they can be told apart
      if (o.props["36"] === "1" && OBJ.names[o.id] && cam.s > 0.6) {
        ctx.font = "10px system-ui"; ctx.fillStyle = css("--stagefg"); ctx.textAlign = "center";
        ctx.fillText(pretty(o.id), p[0], p[1] - Math.max(h, 2 * half) / 2 - 3);
      }
    }
    if (isSel) { var bw = Math.max(half * 2, sz[0] * cam.s), bh = Math.max(half * 2, sz[1] * cam.s); ctx.lineWidth = 2; ctx.strokeStyle = css("--sel"); ctx.strokeRect(p[0] - bw / 2, p[1] - bh / 2, bw, bh); }
  }

  function draw() {
    var w = W(), h = H(); ctx.fillStyle = css("--stage"); ctx.fillRect(0, 0, w, h);
    // grid (30-unit cells), only when cells are big enough to read
    var cell = 30 * cam.s;
    if (cell > 6) {
      ctx.strokeStyle = css("--grid"); ctx.lineWidth = 1; ctx.beginPath();
      var gx = Math.floor(cam.x / 30) * 30, gy = Math.floor(cam.y / 30) * 30;
      for (var x = gx; (x - cam.x) * cam.s < w; x += 30) { var sx = Math.round((x - cam.x) * cam.s) + 0.5; ctx.moveTo(sx, 0); ctx.lineTo(sx, h); }
      for (var y = gy; (y - cam.y) * cam.s < h; y += 30) { var sy = Math.round(h - (y - cam.y) * cam.s) + 0.5; ctx.moveTo(0, sy); ctx.lineTo(w, sy); }
      ctx.stroke();
    }
    // a darker line every 10 blocks (300 units), labelled in units, so distances can be read off
    var major = 300 * cam.s;
    if (major > 24) {
      ctx.strokeStyle = css("--gridm"); ctx.lineWidth = 1; ctx.beginPath();
      var mx = Math.floor(cam.x / 300) * 300, my = Math.floor(cam.y / 300) * 300;
      for (var x2 = mx; (x2 - cam.x) * cam.s < w; x2 += 300) { var sx2 = Math.round((x2 - cam.x) * cam.s) + 0.5; ctx.moveTo(sx2, 0); ctx.lineTo(sx2, h); }
      for (var y2 = my; (y2 - cam.y) * cam.s < h; y2 += 300) { var sy2 = Math.round(h - (y2 - cam.y) * cam.s) + 0.5; ctx.moveTo(0, sy2); ctx.lineTo(w, sy2); }
      ctx.stroke();
      ctx.font = "10px ui-monospace, monospace"; ctx.fillStyle = css("--stagefg"); ctx.globalAlpha = 0.55; ctx.textAlign = "left";
      for (var y3 = my; (y3 - cam.y) * cam.s < h; y3 += 300) if (y3 !== 0) ctx.fillText(String(y3), 3, Math.round(h - (y3 - cam.y) * cam.s) - 3);
      ctx.globalAlpha = 1;
    }
    // the ground: y = 0 is the floor, everything below it is ground
    var fy = Math.round(toScreen(0, 0)[1]);
    if (fy < h) {
      ctx.fillStyle = css("--ground"); ctx.fillRect(0, Math.max(fy, 0), w, h - Math.max(fy, 0));
      ctx.strokeStyle = css("--groundline"); ctx.lineWidth = 2; ctx.beginPath(); ctx.moveTo(0, fy); ctx.lineTo(w, fy); ctx.stroke();
    }
    // distance markers every 10 blocks (300 units), written on the ground like a track
    if (300 * cam.s > 24) {
      var ly = Math.min(Math.max(fy + 15, 12), h - 6);
      ctx.font = "10px ui-monospace, monospace"; ctx.fillStyle = css("--stagefg"); ctx.globalAlpha = 0.7; ctx.textAlign = "left";
      for (var x3 = Math.floor(cam.x / 300) * 300; (x3 - cam.x) * cam.s < w; x3 += 300) ctx.fillText(String(x3), Math.round((x3 - cam.x) * cam.s) + 3, ly);
      ctx.globalAlpha = 1;
    }

    var all = base.concat(mine);
    // links: each trigger -> objects in its target group
    var byGroup = {};
    all.forEach(function (o) { o.groups.forEach(function (g) { (byGroup[g] = byGroup[g] || []).push(o); }); });
    ctx.lineWidth = 1; ctx.setLineDash([4, 4]); ctx.strokeStyle = css("--trig");
    all.forEach(function (t) {
      if (!t.trigger || !t.target || !byGroup[t.target]) return;
      var a = toScreen(t.x, t.y), targets = byGroup[t.target], n = Math.min(targets.length, 200);
      ctx.globalAlpha = (t === selected) ? 0.9 : 0.25;
      ctx.beginPath();
      for (var i = 0; i < n; i++) { var b = toScreen(targets[i].x, targets[i].y); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); }
      ctx.stroke();
    });
    ctx.setLineDash([]); ctx.globalAlpha = 1;

    base.forEach(function (o) { drawObj(o, o.trigger ? css("--trig") : css("--base"), o === selected); });
    mine.forEach(function (o) { drawObj(o, o.trigger ? css("--trig") : css("--mine"), o === selected); });
  }

  // ---- selection ----
  function pick(sx, sy) {
    var w = toWorld(sx, sy), best = null, bd = 1e18, all = mine.concat(base);   // script objects win ties
    all.forEach(function (o) {
      var d = Math.max(Math.abs(o.x - w[0]), Math.abs(o.y - w[1]));
      if (d < bd) { bd = d; best = o; }
    });
    var tol = Math.max(15, 14 / cam.s);
    return bd <= tol ? best : null;
  }

  function describe(o) {
    var nm = OBJ.names[o.id];
    var s = (o.src === "mine" ? "script" : "level") + " object, id " + o.id + (nm ? " (" + nm + ")" : NAMES[o.id] ? " (" + NAMES[o.id] + " trigger)" : "") +
      " at (" + o.x + ", " + o.y + ")";
    if (o.src === "mine" && o.line) s += "\nmade by script line " + o.line;
    if (o.target) s += "\ntargets group " + o.target + (countGroup(o.target) ? " (" + countGroup(o.target) + " objects)" : " (no objects in it)");
    if (o.groups.length) s += "\nin group(s) " + o.groups.join(", ");
    return s + "\n" + o.raw;
  }
  function countGroup(g) { var n = 0; base.concat(mine).forEach(function (o) { if (o.groups.indexOf(g) >= 0) n++; }); return n; }

  function selectLine(line) {            // highlight a script line in the textarea
    var t = scriptEl.value.split("\n"), start = 0;
    for (var i = 0; i < line - 1 && i < t.length; i++) start += t[i].length + 1;
    var end = start + (t[line - 1] || "").length;
    scriptEl.focus({ preventScroll: true }); scriptEl.setSelectionRange(start, end);
  }

  // ---- pointer input: drag = pan, two fingers = pinch, tap = select ----
  var ptrs = {}, moved = 0, lastDist = 0;
  function pos(e) { var r = cv.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; }
  cv.addEventListener("pointerdown", function (e) { cv.setPointerCapture(e.pointerId); ptrs[e.pointerId] = pos(e); moved = 0; lastDist = 0; cv.style.cursor = "grabbing"; });
  var coord = $("coord");
  function showCoord(e) {
    var p = pos(e), w = toWorld(p[0], p[1]);
    coord.textContent = "x " + Math.round(w[0]) + "  y " + Math.round(w[1]) + "   block (" + Math.floor(w[0] / 30) + ", " + Math.floor(w[1] / 30) + ")";
  }
  cv.addEventListener("pointerleave", function () { coord.textContent = ""; });
  cv.addEventListener("pointermove", function (e) {
    showCoord(e);
    if (!ptrs[e.pointerId]) return;
    var prev = ptrs[e.pointerId], cur = pos(e), ids = Object.keys(ptrs);
    if (ids.length === 1) {
      cam.x -= (cur[0] - prev[0]) / cam.s; cam.y += (cur[1] - prev[1]) / cam.s; moved += Math.abs(cur[0] - prev[0]) + Math.abs(cur[1] - prev[1]);
    } else if (ids.length === 2) {
      ptrs[e.pointerId] = cur;
      var a = ptrs[ids[0]], b = ptrs[ids[1]], d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (lastDist) zoomAt((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, d / lastDist);
      lastDist = d; moved += 10; draw(); return;
    }
    ptrs[e.pointerId] = cur; draw();
  });
  function endPtr(e) {
    var was = ptrs[e.pointerId]; delete ptrs[e.pointerId]; cv.style.cursor = "grab"; lastDist = 0;
    if (was && moved < 6 && Object.keys(ptrs).length === 0) {
      selected = pick(was[0], was[1]);
      info.textContent = selected ? describe(selected) : "Nothing here.";
      if (selected && selected.src === "mine" && selected.line) selectLine(selected.line);
      draw();
    }
  }
  cv.addEventListener("pointerup", endPtr); cv.addEventListener("pointercancel", endPtr);
  function zoomAt(sx, sy, f) {
    var before = toWorld(sx, sy); cam.s = Math.min(8, Math.max(0.02, cam.s * f));
    var after = toWorld(sx, sy); cam.x += before[0] - after[0]; cam.y += before[1] - after[1];
  }
  cv.addEventListener("wheel", function (e) { e.preventDefault(); var p = pos(e); zoomAt(p[0], p[1], e.deltaY < 0 ? 1.15 : 1 / 1.15); draw(); }, { passive: false });
  $("zin").onclick = function () { zoomAt(W() / 2, H() / 2, 1.4); draw(); };
  $("zout").onclick = function () { zoomAt(W() / 2, H() / 2, 1 / 1.4); draw(); };
  $("fit").onclick = function () { fit(true); };
  window.addEventListener("resize", function () { sizeCanvas(); draw(); });

  // ---- messages: one line for the latest result, optional details underneath ----
  var INFO_HELP = "Select an object to see its properties and the line of your script that made it. Drag to pan; scroll or pinch to zoom.";
  function setStatus(t, bad) {
    status.textContent = ""; status.className = bad ? "bad" : "";
    status.appendChild(document.createTextNode(t));
    var m = bad && /line (\d+)/.exec(t);
    if (m) {
      var b = document.createElement("button"); b.className = "link"; b.textContent = "Go to line " + m[1]; b.style.marginLeft = "10px";
      b.onclick = function () { goToLine(parseInt(m[1], 10)); };
      status.appendChild(b);
    }
  }
  function details(t) { out.textContent = t; out.hidden = false; $("hideout").hidden = false; }
  $("hideout").onclick = function () { out.hidden = true; this.hidden = true; };
  function goToLine(n) {
    var lines = scriptEl.value.split("\n"), start = 0;
    for (var i = 0; i < n - 1 && i < lines.length; i++) start += lines[i].length + 1;
    scriptEl.focus(); scriptEl.setSelectionRange(start, start + (lines[n - 1] || "").length);
    scriptEl.scrollTop = Math.max(0, (n - 3) * 21);
  }

  // ---- line numbers (skipped for very long scripts, such as a whole level) ----
  var gutter = $("gutter");
  function renderGutter() {
    var n = scriptEl.value.split("\n").length;
    gutter.hidden = n > 5000;
    if (gutter.hidden) return;
    var s = ""; for (var i = 1; i <= n; i++) s += i + "\n";
    gutter.textContent = s;
  }
  scriptEl.addEventListener("scroll", function () { gutter.scrollTop = scriptEl.scrollTop; });

  // ---- what is open ----
  var projectText = "", hasTemplate = false, dirty = false, savedOnce = false, patchFile = null, pending = "";
  var stripState = { kind: "blank" }, lastOpen = null, lastBase = [];
  var pname = $("pname");
  function projectName() { return (pname.value || "").replace(/[^\w .-]/g, "").trim() || "project"; }
  function setName(n) { pname.value = (n || "").replace(/[^\w .-]/g, "").trim() || "project"; }
  function strip(name) { return (name || "").replace(/\.(gdlvl|gmd)$/i, ""); }
  function q(t) { return "\u201c" + t + "\u201d"; }

  function renderStrip() {
    var el = $("strip"), s = stripState;
    el.textContent = "";
    function add(tag, text, cls) { var e = document.createElement(tag); e.textContent = text; if (cls) e.className = cls; el.appendChild(e); return e; }
    if (s.kind === "blank") {
      add("span", "This is an example script. Open a level to work on it as code, or open a project you saved.");
    } else if (s.kind === "level") {
      add("span", q(s.name) + " is open as code" + (s.count ? " (" + s.count + " objects)" : "") + ". Your changes are not in the level file until you export.");
    } else if (s.kind === "leveldata") {
      add("span", q(s.name) + " is open, with its objects kept as they are. " + s.note + " Your script is added on top when you export.");
    } else if (s.kind === "project") {
      add("span", "Project " + q(s.name) + " is open. It includes its level, so Export level works.");
    } else if (s.kind === "projectscript") {
      add("span", "Project " + q(s.name) + " is open: a script with no level attached. To export a level you will choose a .gdlvl to add it to.");
    } else if (s.kind === "patch") {
      add("span", "Adding your script to " + q(s.name) + " (" + s.count + " objects, shown in grey).");
      var go = add("button", "Download the level with my script added", "btn primary"); go.onclick = finishPatch;
      var no = add("button", "Cancel", "btn"); no.onclick = cancelPatch;
    }
    if (s.kind !== "patch") {
      if (dirty) add("span", "Not saved yet", "unsaved");
      else if (savedOnce) add("span", "Saved", "unsaved");
    }
  }
  function markDirty() { if (!dirty) { dirty = true; savedOnce = false; renderStrip(); } }
  scriptEl.addEventListener("input", function () { renderGutter(); markDirty(); });
  pname.addEventListener("input", markDirty);
  window.addEventListener("beforeunload", function (e) { if (dirty) { e.preventDefault(); e.returnValue = ""; } });

  // ---- a small dialog ----
  var dlg = $("dlg"), dlgOpener = null;
  function openDialog(title, body, actions) {
    $("dlg-title").textContent = title; $("dlg-body").textContent = body;
    var row = $("dlg-actions"); row.textContent = "";
    actions.forEach(function (a) {
      var b = document.createElement("button"); b.className = "btn" + (a.primary ? " primary" : ""); b.textContent = a.label;
      b.onclick = function () { closeDialog(); if (a.run) a.run(); };
      row.appendChild(b);
    });
    dlgOpener = document.activeElement; dlg.hidden = false;
    var first = row.querySelector(".primary") || row.querySelector("button"); if (first) first.focus();
  }
  function closeDialog() { dlg.hidden = true; if (dlgOpener && dlgOpener.focus) dlgOpener.focus(); }
  dlg.addEventListener("click", function (e) { if (e.target === dlg) closeDialog(); });
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") { if (!dlg.hidden) closeDialog(); closeMenu(); }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); $("saveproj").click(); }
  });

  // ---- the More menu ----
  var more = $("more"), menu = $("moremenu");
  function closeMenu() { menu.hidden = true; more.setAttribute("aria-expanded", "false"); }
  more.onclick = function (e) { e.stopPropagation(); var open = menu.hidden; menu.hidden = !open; more.setAttribute("aria-expanded", String(open)); };
  document.addEventListener("click", function (e) { if (!menu.contains(e.target)) closeMenu(); });
  function pickLevel(intent) { pending = intent; closeMenu(); $("pickfile").click(); }
  $("m-patch").onclick = function () { pickLevel("patch"); };
  $("m-inspect").onclick = function () { pickLevel("inspect"); };
  $("m-objects").onclick = function () { pickLevel("objects"); };

  // ---- the two views on a phone ----
  function showPane(which) {
    $("main").className = "show-" + which;
    $("tab-script").setAttribute("aria-selected", String(which === "script"));
    $("tab-stage").setAttribute("aria-selected", String(which === "stage"));
    if (which === "stage") { sizeCanvas(); if (needsFit) { needsFit = false; fit(); } else draw(); }
  }
  $("tab-script").onclick = function () { showPane("script"); };
  $("tab-stage").onclick = function () { showPane("stage"); };

  // ---- talking to the Worker ----
  var timer = 0, seq = 0;
  var nextGroup = 1, nextColor = 1;       // where group() / color() start, as export will see it
  function runPreview(first) {
    var my = ++seq;
    fetch("/api/preview?g=" + nextGroup + "&c=" + nextColor, { method: "POST", body: scriptEl.value }).then(function (r) { return r.json(); }).then(function (j) {
      if (my !== seq) return;
      if (!j.ok) { setStatus(j.error, true); return; }            // keep the last good picture on screen
      mine = parseObjects(j.objects, "mine");
      mine.forEach(function (o, i) { o.line = j.lines[i] || 0; });
      selected = null; info.textContent = INFO_HELP;
      setStatus(mine.length + " object" + (mine.length === 1 ? "" : "s") + " from your script" + (j.logs.length ? ". Printed: " + j.logs.join(" | ") : ""));
      if (first || !base.length) fit(); else draw();
    }).catch(function () { setStatus("Couldn't reach the server. Check your connection.", true); });
  }
  scriptEl.addEventListener("input", function () { clearTimeout(timer); timer = setTimeout(function () { runPreview(false); }, 350); });

  function download(blob, name) {
    var a = document.createElement("a"); a.href = URL.createObjectURL(blob); a.download = name; a.click();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }
  function projForm(levelFile) {
    var fd = new FormData();
    fd.append("project", projectText); fd.append("script", scriptEl.value); fd.append("name", projectName());
    if (levelFile) fd.append("file", levelFile);
    return fd;
  }
  function failed(what, t) { setStatus(what + " " + t, true); }

  // Open level: the level becomes code in the editor
  $("openlevel").onclick = function () { $("levelfile").click(); };
  $("levelfile").addEventListener("change", function () {
    var f = this.files[0]; this.value = ""; if (!f) return;
    if (dirty && !confirm("Open this level and replace the script in the editor? Changes you haven't saved will be lost.")) return;
    var fd = new FormData(); fd.append("file", f); fd.append("name", strip(f.name));
    setStatus("Opening " + f.name + "...");
    fetch("/api/decompile", { method: "POST", body: fd }).then(function (r) {
      return r.text().then(function (t) { if (!r.ok) throw new Error(t); return JSON.parse(t); });
    }).then(function (j) {
      if (!j.ok) { failed("Couldn't open that level.", j.error); return; }
      projectText = j.project; hasTemplate = true; setName(j.name || strip(f.name));
      scriptEl.value = j.script; base = parseObjects(j.objects, "base");
      nextGroup = j.next_group || 1; nextColor = j.next_color || 1;
      var m = /^(\d+) object/.exec(j.summary || "");
      stripState = j.decompiled ? { kind: "level", name: j.name || strip(f.name), count: m ? m[1] : "" }
                                : { kind: "leveldata", name: j.name || strip(f.name), note: j.note };
      dirty = true; renderGutter(); renderStrip(); runPreview(true); showPane("script");
    }).catch(function (e) { failed("Couldn't open that level.", e && e.message ? e.message : e); });
  });

  // Open project: a saved .gdlrust
  $("openproject").onclick = function () { $("projfile").click(); };
  $("projfile").addEventListener("change", function () {
    var f = this.files[0]; this.value = ""; if (!f) return;
    if (dirty && !confirm("Open this project and replace the script in the editor? Changes you haven't saved will be lost.")) return;
    f.text().then(function (t) {
      return fetch("/api/open", { method: "POST", body: t }).then(function (r) { return r.json(); }).then(function (j) {
        if (!j.ok) { failed("Couldn't open that project.", j.error); return; }
        projectText = t; hasTemplate = !!j.has_template;
        setName(j.name || f.name.replace(/(\.gdlrust)?(\.txt)?$/i, ""));
        scriptEl.value = j.script; base = parseObjects(j.objects, "base"); dirty = false; savedOnce = false;
        nextGroup = j.next_group || 1; nextColor = j.next_color || 1;
        stripState = { kind: hasTemplate ? "project" : "projectscript", name: projectName() };
        renderGutter(); renderStrip(); runPreview(true); showPane("script");
      });
    }).catch(function (e) { failed("Couldn't open that project.", e && e.message ? e.message : e); });
  });

  // Save project: never needs a level
  $("saveproj").onclick = function () {
    fetch("/api/save", { method: "POST", body: projForm(null) }).then(function (r) {
      return r.text().then(function (t) {
        if (!r.ok) { failed("Couldn't save.", t); return; }
        projectText = t; dirty = false; savedOnce = true; renderStrip();
        // Not text/plain: some browsers and phones then add ".txt" to the name, because the type says it is
        // a text file and they don't know ".gdlrust". A generic binary type keeps the name as it is.
        download(new Blob([t], { type: "application/octet-stream" }), projectName() + ".gdlrust");
        setStatus("Saved " + projectName() + ".gdlrust.");
      });
    });
  };

  // Export level: needs a level to write into. A project made from a level already has one inside.
  function doExport(levelFile) {
    setStatus("Exporting...");
    fetch("/api/compile", { method: "POST", body: projForm(levelFile) }).then(function (r) {
      if (!r.ok) return r.text().then(function (t) { failed("Couldn't export.", t); });
      return r.blob().then(function (b) {
        var name = projectName() + ".compiled.gdlvl";
        download(b, name); setStatus("Exported " + name + ". Import it into the game as a new level.");
      });
    });
  }
  $("compile").onclick = function () {
    if (hasTemplate) { doExport(null); return; }
    openDialog("Exporting needs a level file",
      "A .gdlvl file holds the level settings the game expects, and gdl can't make those up. Choose a level and gdl adds your script's objects to a copy of it. The file you choose is not changed.",
      [{ label: "Choose level file", primary: true, run: function () { pending = "export"; $("pickfile").click(); } },
       { label: "Cancel" }]);
  };

  // the generic "pick a level" input serves Export, Add to a level, Look inside and List objects
  $("pickfile").addEventListener("change", function () {
    var f = this.files[0], what = pending; this.value = ""; pending = ""; if (!f) return;
    if (what === "export") { doExport(f); return; }
    if (what === "patch") { startPatch(f); return; }
    var fd = new FormData(); fd.append("file", f);
    fetch(what === "inspect" ? "/api/inspect" : "/api/objects", { method: "POST", body: fd })
      .then(function (r) { return r.text().then(function (t) { if (!r.ok) failed("Couldn't read that level.", t); else { details(t); setStatus(what === "inspect" ? "Layout of " + f.name + " is shown below." : "Objects of " + f.name + " are listed below."); } }); });
  });

  // Add this script to a level file: show the level underneath, then download the result
  function startPatch(f) {
    var fd = new FormData(); fd.append("file", f);
    fetch("/api/base", { method: "POST", body: fd }).then(function (r) { return r.json(); }).then(function (j) {
      if (!j.ok) { failed("Couldn't read that level.", j.error); return; }
      if (!patchFile) { lastOpen = stripState; lastBase = base; }
      patchFile = f; base = parseObjects(j.objects, "base");
      stripState = { kind: "patch", name: f.name, count: base.length }; renderStrip(); showPane("stage"); fit();
    });
  }
  function endPatch() { patchFile = null; base = lastBase; stripState = lastOpen || { kind: "blank" }; renderStrip(); draw(); }
  function cancelPatch() { endPatch(); setStatus("Cancelled."); }
  function finishPatch() {
    var f = patchFile; if (!f) return;
    var fd = new FormData(); fd.append("file", f); fd.append("script", scriptEl.value);
    fetch("/api/patch", { method: "POST", body: fd }).then(function (r) {
      if (!r.ok) return r.text().then(function (t) { failed("Couldn't add the script.", t); });
      var name = strip(f.name) + ".patched.gdlvl";
      return r.blob().then(function (b) { download(b, name); endPatch(); setStatus("Downloaded " + name + "."); });
    });
  }

  renderGutter(); renderStrip(); info.textContent = INFO_HELP; sizeCanvas(); runPreview(true);
})();
</script></body></html>`;
