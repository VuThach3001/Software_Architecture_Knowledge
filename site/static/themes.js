// The colour theme, chosen on each device and kept in localStorage: the
// notes and the Today page read the same key, so a choice on one shows on
// the other. themes.css holds the colours. The page's <head> sets the theme
// before it is drawn (no flash); this script builds the menus to choose it:
// in the notes it takes the place of mdBook's own themes in the brush menu,
// on the Today page it fills the select #cfg-theme in Settings.
// The font of the text is chosen the same way (kb-font): the system's sans,
// easier to read, or monospace, like code. Headings and labels follow it.
(function () {
  "use strict";
  var KEY = "kb-theme";
  var THEMES = [
    ["terminal", "Terminal (amber on black)"],
    ["github-dark", "GitHub Dark"],
    ["github-light", "GitHub Light"],
    ["one-dark", "One Dark Pro"],
    ["dracula", "Dracula"],
    ["monokai", "Monokai"],
    ["nord", "Nord"],
    ["tokyo-night", "Tokyo Night"],
    ["catppuccin-mocha", "Catppuccin Mocha"],
    ["catppuccin-latte", "Catppuccin Latte"],
    ["gruvbox", "Gruvbox Dark"],
    ["solarized-light", "Solarized Light"],
  ];
  var ids = THEMES.map(function (theme) { return theme[0]; });
  var FONT_KEY = "kb-font";
  var FONTS = [
    ["sans", "Font: Sans (easier to read)"],
    ["mono", "Font: Mono (like code)"],
  ];

  function currentFont() {
    var font;
    try { font = localStorage.getItem(FONT_KEY); } catch (e) { /* storage off */ }
    return font === "mono" ? "mono" : "sans";
  }

  function applyFont(font) {
    if (font === "mono") document.documentElement.setAttribute("data-kb-font", "mono");
    else document.documentElement.removeAttribute("data-kb-font");
    var buttons = document.querySelectorAll(".kb-font");
    for (var i = 0; i < buttons.length; i++) {
      var on = buttons[i].getAttribute("data-font") === font;
      buttons[i].classList.toggle("theme-selected", on);
      buttons[i].setAttribute("aria-checked", on ? "true" : "false");
    }
    var select = document.getElementById("cfg-font");
    if (select) select.value = font;
  }

  function chooseFont(font) {
    try { localStorage.setItem(FONT_KEY, font); } catch (e) { /* kept for this page only */ }
    applyFont(font);
  }

  function current() {
    var id;
    try { id = localStorage.getItem(KEY); } catch (e) { /* storage off */ }
    return ids.indexOf(id) >= 0 ? id : "terminal";
  }

  function apply(id) {
    document.documentElement.setAttribute("data-kb-theme", id);
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      // mdBook sets it from the background a moment after its own theme.
      setTimeout(function () {
        meta.content = getComputedStyle(document.documentElement).getPropertyValue("--kb-bg").trim();
      }, 20);
    }
    var buttons = document.querySelectorAll(".kb-theme[data-theme]");
    for (var i = 0; i < buttons.length; i++) {
      var on = buttons[i].getAttribute("data-theme") === id;
      buttons[i].classList.toggle("theme-selected", on);
      buttons[i].setAttribute("aria-checked", on ? "true" : "false");
    }
    var select = document.getElementById("cfg-theme");
    if (select) select.value = id;
  }

  function choose(id) {
    try { localStorage.setItem(KEY, id); } catch (e) { /* kept for this page only */ }
    apply(id);
  }

  function menus() {
    // The notes: mdBook's brush menu. Its own entries are hidden, not
    // removed, because mdBook's script still looks them up.
    var list = document.getElementById("mdbook-theme-list");
    if (list && !list.querySelector(".kb-theme")) {
      for (var i = 0; i < list.children.length; i++) list.children[i].hidden = true;
      THEMES.forEach(function (theme) {
        var item = document.createElement("li");
        item.setAttribute("role", "none");
        var button = document.createElement("button");
        button.type = "button";
        button.className = "kb-theme";
        button.setAttribute("role", "menuitemradio");
        button.setAttribute("data-theme", theme[0]);
        button.textContent = theme[1];
        button.addEventListener("click", function () {
          choose(theme[0]);
          // Close the menu as mdBook does: its brush button toggles it.
          var toggle = document.getElementById("mdbook-theme-toggle");
          if (toggle && toggle.getAttribute("aria-expanded") === "true") toggle.click();
        });
        item.appendChild(button);
        list.appendChild(item);
      });
      FONTS.forEach(function (font, index) {
        var item = document.createElement("li");
        item.setAttribute("role", "none");
        var button = document.createElement("button");
        button.type = "button";
        button.className = "kb-theme kb-font" + (index ? "" : " kb-first-font");
        button.setAttribute("role", "menuitemradio");
        button.setAttribute("data-font", font[0]);
        button.textContent = font[1];
        button.addEventListener("click", function () {
          chooseFont(font[0]);
          var toggle = document.getElementById("mdbook-theme-toggle");
          if (toggle && toggle.getAttribute("aria-expanded") === "true") toggle.click();
        });
        item.appendChild(button);
        list.appendChild(item);
      });
    }
    // The Today page: a select in Settings.
    var select = document.getElementById("cfg-theme");
    if (select && !select.options.length) {
      THEMES.forEach(function (theme) {
        var option = document.createElement("option");
        option.value = theme[0];
        option.textContent = theme[1];
        select.appendChild(option);
      });
      select.addEventListener("change", function () { choose(select.value); });
    }
    var fonts = document.getElementById("cfg-font");
    if (fonts && !fonts.options.length) {
      FONTS.forEach(function (font) {
        var option = document.createElement("option");
        option.value = font[0];
        option.textContent = font[1].replace("Font: ", "");
        fonts.appendChild(option);
      });
      fonts.addEventListener("change", function () { chooseFont(fonts.value); });
    }
    apply(current());
    applyFont(currentFont());
  }

  // Another tab changed the theme.
  window.addEventListener("storage", function (event) {
    if (event.key === KEY) apply(current());
    if (event.key === FONT_KEY) applyFont(currentFont());
  });
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", menus);
  else menus();
})();
