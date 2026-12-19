// Mermaid diagrams: a ```mermaid block of a note comes out of mdBook as
// <pre><code class="language-mermaid">. This script draws each one with
// Mermaid (mermaid/mermaid.min.js, copied in by kb build from npm, never
// from a CDN), in the colours of the theme chosen on this device, and draws
// them again when the theme changes. A click opens a diagram full screen;
// a click or Escape closes it. Without Mermaid the blocks stay code.
(function () {
  "use strict";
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
    return mermaid.render("kb-mermaid-" + count, diagram.source).then(function (result) {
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
