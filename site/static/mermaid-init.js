// Mermaid diagrams: a ```mermaid block of a note comes out of mdBook as
// <pre><code class="language-mermaid">. This script draws each one with
// Mermaid (mermaid/mermaid.min.js, copied in by kb build from npm, never
// from a CDN), in the colours of the theme chosen on this device, and draws
// them again when the theme changes. A click opens a diagram full screen;
// a click or Escape closes it. Without Mermaid the blocks stay code.
// The site draws every diagram alike: in a dark theme each box is a dark
// panel with light text and a thin border, gold (the accent) unless the note
// gives the box a colour of its own (classDef or style with fill:, the layer
// palette of docs/VISUALS.md), which then becomes its border. In a light
// theme the note's fills stay, with text that contrasts with them.
(function () {
  "use strict";
  // The text colour for a fill "#rgb" or "#rrggbb": dark on a light fill,
  // light on a dark one (WCAG relative luminance, split at 0.4).
  function textFor(fill) {
    var hex = fill.replace("#", "");
    if (hex.length === 3) hex = hex.replace(/./g, "$&$&");
    var lum = [0, 2, 4].map(function (at) {
      var c = parseInt(hex.substr(at, 2), 16) / 255;
      return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * lum[0] + 0.7152 * lum[1] + 0.0722 * lum[2] > 0.4 ? "#1f2328" : "#f0f0f0";
  }

  // A pale fill as a border on a dark panel: the same hue, saturated (65 to
  // 80%) and at 62% lightness, so the layer colours stay apart.
  function borderFor(fill) {
    var hex = fill.replace("#", "");
    if (hex.length === 3) hex = hex.replace(/./g, "$&$&");
    var rgb = [0, 2, 4].map(function (at) { return parseInt(hex.substr(at, 2), 16) / 255; });
    var max = Math.max.apply(null, rgb), min = Math.min.apply(null, rgb), d = max - min;
    var l = (max + min) / 2;
    var sat = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
    var hue = d === 0 ? 0 : max === rgb[0] ? ((rgb[1] - rgb[2]) / d + 6) % 6 : max === rgb[1] ? (rgb[2] - rgb[0]) / d + 2 : (rgb[0] - rgb[1]) / d + 4;
    sat = sat > 0.02 ? Math.min(Math.max(sat, 0.65), 0.8) : 0;
    l = 0.62;
    var c = (1 - Math.abs(2 * l - 1)) * sat, x = c * (1 - Math.abs((hue % 2) - 1)), m = l - c / 2;
    var parts = [[c, x, 0], [x, c, 0], [0, c, x], [0, x, c], [x, 0, c], [c, 0, x]][Math.floor(hue) % 6];
    return "#" + parts.map(function (v) { return ("0" + Math.round((v + m) * 255).toString(16)).slice(-2); }).join("");
  }

  var STYLE_LINE = /^(\s*(?:classDef|style)\s+\S+\s+)([^;%]*?)(\s*;?\s*)$/;
  var HEX = /^#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{3})$/;
  var REPLACED = /^(?:fill|stroke|color)$/;
  // A diagram's source in the site's style. Each classDef or style line that
  // sets a hex fill is rewritten; `theme` is {dark, panel, text}: in a dark
  // theme the fill's hue becomes the border, the box `panel` and its text `text`;
  // in a light one the line gets a contrasting text colour if it has none.
  function restyle(source, theme) {
    var dark = theme && theme.dark && HEX.test(theme.panel) && HEX.test(theme.text);
    return source.split("\n").map(function (line) {
      var parts = STYLE_LINE.exec(line);
      if (!parts) return line;
      var props = parts[2].split(",").map(function (prop) {
        var at = prop.indexOf(":");
        return at < 0 ? null : { name: prop.slice(0, at).trim(), value: prop.slice(at + 1).trim() };
      });
      if (props.indexOf(null) >= 0) return line;
      var fill = props.filter(function (prop) { return prop.name === "fill"; })[0];
      if (!fill || !HEX.test(fill.value)) return line;
      if (!dark) {
        if (props.some(function (prop) { return prop.name === "color"; })) return line;
        return parts[1] + parts[2] + ",color:" + textFor(fill.value) + parts[3];
      }
      var kept = props.filter(function (prop) { return !REPLACED.test(prop.name); })
        .map(function (prop) { return prop.name + ":" + prop.value; });
      return parts[1] + ["fill:" + theme.panel, "stroke:" + borderFor(fill.value), "color:" + theme.text].concat(kept).join(",") + parts[3];
    }).join("\n");
  }
  if (typeof document === "undefined") {
    // Node (site/test/pages.mjs): only the source rewriting, to test it.
    if (typeof module !== "undefined") module.exports = { restyle: restyle };
    return;
  }

  var script = document.currentScript;
  var root = (script && script.getAttribute("data-root")) || "";
  var diagrams = [];
  var count = 0;
  var loading = null;

  // The site's theme colours (themes.css), read from the page.
  function colours() {
    var style = getComputedStyle(document.documentElement);
    var get = function (name, fallback) { return style.getPropertyValue(name).trim() || fallback; };
    var dark = get("--kb-scheme", "dark") !== "light";
    return {
      darkMode: dark,
      background: get("--kb-bg", dark ? "#050505" : "#ffffff"),
      primaryColor: get("--kb-panel", dark ? "#0b0b0b" : "#f6f8fa"),
      primaryTextColor: get("--kb-fg", dark ? "#d6d6d6" : "#1f2328"),
      primaryBorderColor: get("--kb-accent", dark ? "#f5b800" : "#0969da"),
      secondaryColor: get("--kb-raised", dark ? "#141414" : "#eff2f5"),
      tertiaryColor: get("--kb-raised", dark ? "#141414" : "#eff2f5"),
      lineColor: get("--kb-muted", dark ? "#9a9a9a" : "#59636e"),
      textColor: get("--kb-fg", dark ? "#d6d6d6" : "#1f2328"),
      noteBkgColor: get("--kb-raised", dark ? "#141414" : "#eff2f5"),
      noteTextColor: get("--kb-fg", dark ? "#d6d6d6" : "#1f2328"),
      fontFamily: getComputedStyle(document.body).fontFamily,
    };
  }

  function load() {
    if (window.mermaid) return Promise.resolve(window.mermaid);
    if (loading) return loading;
    loading = new Promise(function (resolve, reject) {
      var tag = document.createElement("script");
      tag.src = root + "mermaid/mermaid.min.js";
      tag.onload = function () { window.mermaid ? resolve(window.mermaid) : reject(new Error("no mermaid")); };
      tag.onerror = function () { reject(new Error("mermaid/mermaid.min.js is not in this build")); };
      document.head.appendChild(tag);
    });
    return loading;
  }

  // A wide diagram (a long left-to-right graph) is not shrunk below 80% of
  // its own size to fit the column, where its text would be too small: it
  // keeps that width and scrolls sideways in its box. Click still enlarges it.
  // Measured again when the box changes width (a step shown, a resize).
  var MIN_SCALE = 0.8;
  function fit(box) {
    var svg = box.querySelector("svg");
    var room = box.clientWidth;
    if (!svg || !room) return;
    if (svg.dataset.kbMaxWidth === undefined) svg.dataset.kbMaxWidth = svg.style.maxWidth;
    var view = svg.viewBox && svg.viewBox.baseVal;
    var least = view && view.width ? Math.round(view.width * MIN_SCALE) : 0;
    var wide = least > room;
    svg.style.maxWidth = wide ? "none" : svg.dataset.kbMaxWidth;
    svg.style.width = wide ? least + "px" : "";
    box.classList.toggle("kb-mermaid-wide", wide);
  }
  var resized = window.ResizeObserver ? new ResizeObserver(function (entries) {
    entries.forEach(function (entry) { fit(entry.target); });
  }) : null;

  function draw(mermaid, diagram) {
    count += 1;
    var theme = colours();
    var source = restyle(diagram.source, { dark: theme.darkMode, panel: theme.primaryColor, text: theme.primaryTextColor });
    return mermaid.render("kb-mermaid-" + count, source).then(function (result) {
      diagram.box.innerHTML = result.svg;
      diagram.box.hidden = false;
      diagram.pre.hidden = true;
      fit(diagram.box);
      if (resized) resized.observe(diagram.box);
    }).catch(function (error) {
      // A diagram Mermaid cannot read stays code, with the reason beside it.
      diagram.box.hidden = true;
      diagram.pre.hidden = false;
      diagram.pre.title = String(error && error.message || error);
    });
  }

  function drawAll(mermaid) {
    mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: "base", themeVariables: colours() });
    return diagrams.reduce(function (done, diagram) {
      return done.then(function () { return draw(mermaid, diagram); });
    }, Promise.resolve());
  }

  function zoom(box) {
    var open = document.querySelector(".kb-mermaid-zoom");
    if (open) open.remove();
    if (open && open.kbFrom === box) return;
    var layer = document.createElement("div");
    layer.className = "kb-mermaid-zoom";
    layer.kbFrom = box;
    layer.setAttribute("role", "dialog");
    layer.setAttribute("aria-label", "Diagram, full screen; click or press Escape to close");
    layer.innerHTML = box.innerHTML;
    layer.addEventListener("click", function () { layer.remove(); });
    document.body.appendChild(layer);
  }

  function start() {
    var blocks = document.querySelectorAll("main pre > code.language-mermaid");
    if (!blocks.length) return;
    Array.prototype.forEach.call(blocks, function (code) {
      var pre = code.parentElement;
      var box = document.createElement("div");
      box.className = "kb-mermaid";
      box.hidden = true;
      box.tabIndex = 0;
      box.title = "Click to enlarge";
      box.addEventListener("click", function () { zoom(box); });
      box.addEventListener("keydown", function (event) { if (event.key === "Enter") zoom(box); });
      pre.parentElement.insertBefore(box, pre);
      diagrams.push({ pre: pre, box: box, source: code.textContent });
    });
    load().then(function (mermaid) {
      var drawn = JSON.stringify(colours());
      drawAll(mermaid);
      // The theme menu (themes.js) sets data-kb-theme on <html>; mdBook's own
      // sets a class, as does its sidebar: draw again only when colours change.
      new MutationObserver(function () {
        var now = JSON.stringify(colours());
        if (now === drawn) return;
        drawn = now;
        drawAll(mermaid);
      })
        .observe(document.documentElement, { attributes: true, attributeFilter: ["data-kb-theme", "class"] });
    }).catch(function () { /* no Mermaid in this build: the code stays */ });
    document.addEventListener("keydown", function (event) {
      var open = document.querySelector(".kb-mermaid-zoom");
      if (open && event.key === "Escape") open.remove();
    });
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
