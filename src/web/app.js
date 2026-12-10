"use strict";

// The client router and the screen renderers live here; the server embeds
// this file and serves it as is, with no build step.
//
// Addresses (design D3):
//   /                              Dream (the last run) when one exists, else Changes
//   /dream                         Dream: the last run's report
//   /changes?span=24h|7d|all&path= Changes with filters
//   /files?q=                      Files with a path filter
//   /search?q=                     Search memory files by meaning
//   /file?path=<rel>&version=<n>&from=changes|files
//                                  Reader at the current or a recorded version
//   /?path=<rel>                   legacy file address, translated to the Reader

var screen = document.getElementById("screen");

// The open screen and the data the live stream keeps fresh.
var state = {
  route: { name: "changes", params: new URLSearchParams() },
  changes: [],
  files: [],
  // Per-screen state: the element a screen rebuilds and the values it shows.
  changesView: null,
  changesFeed: null,
  filesView: null,
  filesList: null,
  filesCount: null,
  searchResults: null,
  searchCount: null,
  // The paths whose version timeline is unfolded, keyed by path so the state
  // survives a re-render and is shared by both list screens (spec: a file's
  // disclosure unfolds its version timeline).
  openTimeline: {},
  // The search result paths whose matching chunk is unfolded, keyed by path so
  // the state survives a re-render (spec: a search result unfolds its chunk).
  openChunk: {},
  reader: null,
  readerBody: null,
  readerLines: null,
  readerHead: null,
  // The Dream screen's report body and its data, so a live push can rebuild it
  // (spec: `web-ui` — Dream screen shows the last run report).
  dream: null,
  dreamBody: null,
  // Where the Reader was opened from, so returning (Arrow Left or the back
  // link) restores the list, its filter, and the row cursor (design D10).
  returnAddress: null,
  returnRowHref: null,
  pendingRowFocus: null,
  // The diagrams drawn in the Reader body, so an appearance change can redraw
  // them from their sources; the token drops draws that a screen change or a
  // new file overtook (design D4).
  diagrams: [],
  diagramsToken: 0
};

// --------------------------------------------------------------- notices --

// A failed fetch or stream leaves the page working and says so inline
// (design D10).
function showNotice(message) {
  var notice = document.getElementById("notice");
  notice.textContent = message;
  notice.hidden = !message;
}

function clearNotice() {
  showNotice("");
}

// --------------------------------------------------------------- helpers --

function element(tag, className, text) {
  var node = document.createElement(tag);
  if (className) {
    node.className = className;
  }
  if (text !== undefined) {
    node.textContent = text;
  }
  return node;
}

// A path filter: the boxed `/` prompt and the search input inside one
// bordered field. The prompt is decorative; the input carries the accessible
// name the screen passes (design D5).
function filterField(value, label, onInput) {
  var field = element("div", "field");
  var prompt = element("span", "prompt", "/");
  prompt.setAttribute("aria-hidden", "true");
  var input = document.createElement("input");
  input.type = "search";
  input.placeholder = "Filter by path";
  input.value = value;
  input.setAttribute("aria-label", label);
  input.addEventListener("input", onInput);
  // Clicking the boxed `/` prompt or the field's padding focuses the input,
  // so the whole visible field behaves like one control.
  field.addEventListener("click", function (event) {
    if (event.target !== input) {
      input.focus();
    }
  });
  field.appendChild(prompt);
  field.appendChild(input);
  return field;
}

// The visible `/` hint beside a list screen's description (spec: path filters
// focus with a slash shortcut).
function filterHint() {
  var hint = element("span", "hint");
  hint.appendChild(document.createTextNode("[press "));
  hint.appendChild(element("kbd", null, "/"));
  hint.appendChild(document.createTextNode(" to filter]"));
  return hint;
}

// --------------------------------------------------------------- settings --

// The settings dialog (design D1, D2): one home for the appearance choice and
// the page width. Both settings apply live, so the dialog only opens and
// closes - there is nothing to commit and nothing to cancel (design D4).
var settingsDialog = document.getElementById("settings");
var settingsOpen = document.getElementById("settings-open");

function openSettings() {
  if (!settingsDialog || settingsDialog.open) {
    return;
  }
  if (typeof settingsDialog.showModal === "function") {
    settingsDialog.showModal();
  } else {
    settingsDialog.setAttribute("open", "");
  }
}

function closeSettings() {
  if (!settingsDialog) {
    return;
  }
  if (typeof settingsDialog.close === "function") {
    settingsDialog.close();
  } else {
    // Without the platform method there is no `close` event, so focus returns
    // here instead (design D2).
    settingsDialog.removeAttribute("open");
    settingsOpen.focus();
  }
}

if (settingsDialog && settingsOpen) {
  settingsOpen.addEventListener("click", openSettings);

  settingsDialog.addEventListener("click", function (event) {
    if (event.target.closest("[data-settings-close]")) {
      closeSettings();
      return;
    }
    // The backdrop belongs to the dialog, so a click outside the panel arrives
    // here with the dialog as its target. Compare coordinates rather than the
    // target so clicks on the dialog's own padding do not count as outside.
    var bounds = settingsDialog.getBoundingClientRect();
    var outside =
      event.clientX < bounds.left ||
      event.clientX > bounds.right ||
      event.clientY < bounds.top ||
      event.clientY > bounds.bottom;
    if (outside) {
      closeSettings();
    }
  });

  // Escape closes a native dialog and fires the same event, so focus returns to
  // the control that opened it however the dialog was dismissed (design D2).
  settingsDialog.addEventListener("close", function () {
    settingsOpen.focus();
  });
}

// The shortcuts help overlay (design D6, D7): a second native dialog, opened
// from `?` or the header control and dismissed like the settings dialog. Its
// list is static markup, so nothing here builds its contents.
var shortcutsDialog = document.getElementById("shortcuts");
var shortcutsOpen = document.getElementById("shortcuts-open");
var shortcutsOpener = null;

function openShortcuts(opener) {
  if (!shortcutsDialog || shortcutsDialog.open) {
    return;
  }
  shortcutsOpener = opener || null;
  if (typeof shortcutsDialog.showModal === "function") {
    shortcutsDialog.showModal();
  } else {
    shortcutsDialog.setAttribute("open", "");
  }
}

function closeShortcuts() {
  if (!shortcutsDialog) {
    return;
  }
  if (typeof shortcutsDialog.close === "function") {
    shortcutsDialog.close();
  } else {
    shortcutsDialog.removeAttribute("open");
    if (shortcutsOpener) {
      shortcutsOpener.focus();
    }
  }
}

if (shortcutsDialog) {
  if (shortcutsOpen) {
    shortcutsOpen.addEventListener("click", function () {
      openShortcuts(shortcutsOpen);
    });
  }

  shortcutsDialog.addEventListener("click", function (event) {
    if (event.target.closest("[data-shortcuts-close]")) {
      closeShortcuts();
      return;
    }
    var bounds = shortcutsDialog.getBoundingClientRect();
    var outside =
      event.clientX < bounds.left ||
      event.clientX > bounds.right ||
      event.clientY < bounds.top ||
      event.clientY > bounds.bottom;
    if (outside) {
      closeShortcuts();
    }
  });

  // Focus returns to the control that opened the overlay; opened from the
  // keyboard, that is wherever focus already was.
  shortcutsDialog.addEventListener("close", function () {
    if (shortcutsOpener) {
      shortcutsOpener.focus();
    }
  });
}

// ------------------------------------------------------------- appearance --

// The appearance control (design D3). prefs.js already put the stored
// choice on <html> before the body painted; this keeps the dialog's segments
// marked and records new choices. Choosing an appearance is a pure CSS change,
// so the visible screen - its filters, its scroll position, the Reader's
// version - is never rebuilt. The no-choice state needs no listener: the
// stylesheet follows the system preference through its media query.
var THEME_KEY = "memorija.theme";

// The stored choice, or "system" when none was made (the key is absent) or the
// store is unreadable.
function storedTheme() {
  try {
    var value = window.localStorage.getItem(THEME_KEY);
    return value === "light" || value === "dark" ? value : "system";
  } catch (error) {
    return "system";
  }
}

function markAppearance(choice) {
  var buttons = document.querySelectorAll("[data-theme-choice]");
  for (var i = 0; i < buttons.length; i++) {
    var pressed = buttons[i].dataset.themeChoice === choice;
    buttons[i].setAttribute("aria-pressed", pressed ? "true" : "false");
  }
}

// "system" removes the attribute, leaving the stylesheet's
// prefers-color-scheme media query in charge.
function applyAppearance(choice) {
  if (choice === "light" || choice === "dark") {
    document.documentElement.setAttribute("data-theme", choice);
  } else {
    document.documentElement.removeAttribute("data-theme");
  }
  markAppearance(choice);
  // Diagrams carry colours of their own, so they are redrawn for the new
  // palette; everything else is pure CSS and is left alone (design D4).
  redrawDiagrams();
}

// Persist the choice for later visits. A throwing or unavailable store must not
// break the page (design D4): the appearance still applies until the next load.
function storeAppearance(choice) {
  try {
    if (choice === "light" || choice === "dark") {
      window.localStorage.setItem(THEME_KEY, choice);
    } else {
      window.localStorage.removeItem(THEME_KEY);
    }
  } catch (error) {
    // Storage unavailable: the choice lasts for the current page only.
  }
}

var appearanceControl = document.getElementById("settings");
if (appearanceControl) {
  appearanceControl.addEventListener("click", function (event) {
    var button = event.target.closest("[data-theme-choice]");
    if (!button) {
      return;
    }
    storeAppearance(button.dataset.themeChoice);
    applyAppearance(button.dataset.themeChoice);
  });
  applyAppearance(storedTheme());
}

// ------------------------------------------------------------- page width --

// The page-width control (design D5): the shell reads `--shell` as a percentage
// of the window, so dragging writes that one custom property and nothing else -
// no screen is rebuilt, and filters, scroll position and the open file survive.
// The value is persisted when the drag ends, not on every intermediate value.
var WIDTH_KEY = "memorija.width";
var WIDTH_MIN = 40;
var WIDTH_MAX = 100;
var WIDTH_DEFAULT = 55;

var widthControl = document.getElementById("page-width");
var widthValue = document.getElementById("width-value");

function clampWidth(value) {
  return Math.min(WIDTH_MAX, Math.max(WIDTH_MIN, value));
}

// The width in effect: the stylesheet's `--shell`, which prefs.js already set
// from the stored choice before the body painted. Reading it back keeps the
// control honest about what is on screen.
function currentWidth() {
  var parsed = parseInt(getComputedStyle(document.documentElement).getPropertyValue("--shell"), 10);
  return isNaN(parsed) ? WIDTH_DEFAULT : clampWidth(parsed);
}

function showWidth(width) {
  var text = width + "% of the window";
  if (widthValue) {
    widthValue.textContent = text;
  }
  if (widthControl) {
    widthControl.setAttribute("aria-valuetext", text);
  }
}

function applyWidth(width) {
  document.documentElement.style.setProperty("--shell", String(width));
  showWidth(width);
}

// A throwing or unavailable store must not break the page (design D4): the
// width still applies until the next load.
function storeWidth(width) {
  try {
    window.localStorage.setItem(WIDTH_KEY, String(width));
  } catch (error) {
    // Storage unavailable: the width lasts for the current page only.
  }
}

if (widthControl) {
  var initialWidth = currentWidth();
  widthControl.value = String(initialWidth);
  showWidth(initialWidth);

  widthControl.addEventListener("input", function () {
    applyWidth(clampWidth(parseInt(widthControl.value, 10)));
  });
  widthControl.addEventListener("change", function () {
    storeWidth(clampWidth(parseInt(widthControl.value, 10)));
  });
}

// ---------------------------------------------------------------- diagrams --

// The Reader draws fenced ```mermaid blocks with a vendored Mermaid build
// served from this origin (design D1), fetched only once a rendered file is
// known to contain a diagram (design D5). The source block is never removed
// before its diagram draws, so any failure - an invalid diagram, an
// unreachable renderer - falls back to the source the server already rendered.
var MERMAID_ADDRESS = "/mermaid.js";
var MERMAID_FONT =
  "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
var mermaidLoading = null;
var diagramCounter = 0;

function diagramId() {
  diagramCounter += 1;
  return "memorija-diagram-" + diagramCounter;
}

// One promise for one script element: a second diagram in the same file, or
// the same diagram after a redraw, reuses it. A failed load clears the memo so
// a later navigation can try again.
function ensureMermaid() {
  if (window.mermaid) {
    return Promise.resolve(window.mermaid);
  }
  if (!mermaidLoading) {
    mermaidLoading = new Promise(function (resolve, reject) {
      var script = document.createElement("script");
      script.src = MERMAID_ADDRESS;
      script.async = true;
      script.addEventListener("load", function () {
        if (window.mermaid) {
          resolve(window.mermaid);
        } else {
          reject(new Error("the diagram renderer did not start"));
        }
      });
      script.addEventListener("error", function () {
        mermaidLoading = null;
        reject(new Error("the diagram renderer could not be loaded"));
      });
      document.body.appendChild(script);
    });
  }
  return mermaidLoading;
}

// A token from the appearance in effect, or a neutral fallback for the case
// where the stylesheet could not resolve it. Hex tokens are what Mermaid's
// theme variables expect.
function diagramToken(styles, name, fallback) {
  var value = styles.getPropertyValue(name).trim();
  return value || fallback;
}

// The Mermaid configuration for the palette the stylesheet already resolved:
// `base` plus the viewer's own tokens, so diagrams belong to the same theme as
// the page (design D4). `strict` keeps Mermaid's sanitising and its `click`
// handling off, and SVG text labels keep HTML and foreignObject out of the
// drawn result (spec: diagram content cannot run code).
function diagramConfig() {
  var styles = getComputedStyle(document.documentElement);
  var page = diagramToken(styles, "--page", "#ffffff");
  var panel = diagramToken(styles, "--panel", "#f4f4f4");
  var panelAlt = diagramToken(styles, "--panel-alt", "#e9e9e9");
  var rule = diagramToken(styles, "--rule", "#cccccc");
  var ink = diagramToken(styles, "--ink", "#111111");
  var muted = diagramToken(styles, "--muted", "#555555");
  var accent = diagramToken(styles, "--accent", "#0b62d6");
  var onAccent = diagramToken(styles, "--on-accent", "#ffffff");
  var codeBg = diagramToken(styles, "--code-bg", "#eeeeee");
  var codeInk = diagramToken(styles, "--code-ink", "#8a5a00");
  return {
    startOnLoad: false,
    securityLevel: "strict",
    htmlLabels: false,
    theme: "base",
    fontFamily: MERMAID_FONT,
    themeVariables: {
      fontFamily: MERMAID_FONT,
      background: page,
      primaryColor: panel,
      primaryTextColor: ink,
      primaryBorderColor: rule,
      secondaryColor: panelAlt,
      secondaryTextColor: ink,
      secondaryBorderColor: rule,
      tertiaryColor: codeBg,
      tertiaryTextColor: codeInk,
      tertiaryBorderColor: rule,
      mainBkg: panel,
      nodeBorder: rule,
      nodeTextColor: ink,
      clusterBkg: panelAlt,
      clusterBorder: rule,
      lineColor: muted,
      textColor: ink,
      edgeLabelBackground: page,
      titleColor: ink,
      noteBkgColor: codeBg,
      noteTextColor: codeInk,
      noteBorderColor: rule,
      actorBkg: panel,
      actorBorder: rule,
      actorTextColor: ink,
      actorLineColor: rule,
      signalColor: ink,
      signalTextColor: ink,
      labelBoxBkgColor: panel,
      labelBoxBorderColor: rule,
      labelTextColor: ink,
      loopTextColor: ink,
      activationBkgColor: panelAlt,
      activationBorderColor: rule,
      sequenceNumberColor: onAccent,
      pieTitleTextColor: ink,
      pieSectionTextColor: ink,
      pie1: accent,
      pie2: panelAlt,
      pie3: codeBg,
      pie4: muted,
      pie5: rule,
      pie6: panel,
      pieStrokeColor: page,
      pieOpacity: "1"
    }
  };
}

// Mermaid's SVG is data: a diagram's `click` directives can put links into it,
// and the viewer must not make them live. The string is parsed into an inert
// `<template>`, anchors are unwrapped (keeping their text), and scripts or
// embedded content are dropped before the SVG reaches the document (spec:
// diagram content cannot run code or reach the network). Mermaid's own
// `<style>` element stays - that is the one inline style the CSP allows.
function diagramSvg(markup) {
  var template = document.createElement("template");
  template.innerHTML = markup;
  var svg = template.content.querySelector("svg");
  if (!svg) {
    return null;
  }

  var forbidden = svg.querySelectorAll("script, foreignObject, iframe, object, embed");
  for (var i = 0; i < forbidden.length; i++) {
    forbidden[i].parentNode.removeChild(forbidden[i]);
  }

  var anchors = svg.querySelectorAll("a");
  for (var j = 0; j < anchors.length; j++) {
    var anchor = anchors[j];
    while (anchor.firstChild) {
      anchor.parentNode.insertBefore(anchor.firstChild, anchor);
    }
    anchor.parentNode.removeChild(anchor);
  }

  var nodes = svg.querySelectorAll("*");
  for (var k = 0; k < nodes.length; k++) {
    var attributes = nodes[k].attributes;
    for (var a = attributes.length - 1; a >= 0; a--) {
      if (attributes[a].name.toLowerCase().indexOf("on") === 0) {
        nodes[k].removeAttribute(attributes[a].name);
      }
    }
  }
  return svg;
}

// A temporary node Mermaid creates for a draw is removed again when the draw
// rejects, so a failed diagram leaves nothing behind.
function removeDiagramScratch(id) {
  ["d" + id, id].forEach(function (candidate) {
    var node = document.getElementById(candidate);
    if (node && node.parentNode) {
      node.parentNode.removeChild(node);
    }
  });
}

// Note a block as not drawn. The source block stays where the server put it,
// and the note is added once per block (design D3).
function markDiagramFailed(block) {
  if (!block || !block.parentNode) {
    return;
  }
  if (block.nextSibling && block.nextSibling.className === "diagram-error") {
    return;
  }
  var note = element(
    "p",
    "diagram-error",
    "This diagram could not be drawn; its source is shown above."
  );
  block.parentNode.insertBefore(note, block.nextSibling);
}

// Draw one block into a figure and swap it in only on success. A failure
// leaves the source block exactly as rendered plus the note.
function drawDiagram(mermaid, entry, token) {
  var id = diagramId();
  return mermaid.render(id, entry.source).then(
    function (result) {
      var svg = diagramSvg(result.svg);
      if (state.diagramsToken !== token || !svg) {
        return;
      }
      var figure = element("figure", "diagram");
      figure.appendChild(svg);
      figure.setAttribute("role", "img");
      figure.setAttribute("aria-label", "Diagram");
      entry.block.parentNode.replaceChild(figure, entry.block);
      state.diagrams.push({ source: entry.source, figure: figure });
    },
    function () {
      removeDiagramScratch(id);
      if (state.diagramsToken === token) {
        markDiagramFailed(entry.block);
      }
    }
  );
}

// Draw every mermaid block in a freshly rendered Reader body, one at a time so
// a slow diagram does not starve the others and each failure stays its own.
function renderDiagrams(body) {
  var blocks = body.querySelectorAll("pre > code.language-mermaid");
  if (blocks.length === 0) {
    return;
  }
  var pending = [];
  for (var i = 0; i < blocks.length; i++) {
    pending.push({ source: blocks[i].textContent, block: blocks[i].parentNode });
  }
  var token = state.diagramsToken;
  ensureMermaid().then(
    function (mermaid) {
      mermaid.initialize(diagramConfig());
      var index = 0;
      function next() {
        if (index >= pending.length || state.diagramsToken !== token) {
          return null;
        }
        var entry = pending[index];
        index += 1;
        return drawDiagram(mermaid, entry, token).then(next);
      }
      next();
    },
    function () {
      // No renderer: every block keeps its source and says so.
      pending.forEach(function (entry) {
        if (state.diagramsToken === token) {
          markDiagramFailed(entry.block);
        }
      });
    }
  );
}

// Redraw the diagrams already on screen for the appearance now in effect. Only
// the SVG inside each figure is replaced, so the file, version, scroll and the
// open settings dialog stay as they were (design D4). A redraw that fails
// keeps the previous drawing rather than trading a diagram for a note.
function redrawDiagrams() {
  var mermaid = window.mermaid;
  var entries = state.diagrams;
  if (!mermaid || entries.length === 0) {
    return;
  }
  mermaid.initialize(diagramConfig());
  var token = state.diagramsToken;
  var index = 0;
  function next() {
    if (index >= entries.length || state.diagramsToken !== token) {
      return null;
    }
    var entry = entries[index];
    index += 1;
    var id = diagramId();
    return mermaid.render(id, entry.source).then(
      function (result) {
        var svg = diagramSvg(result.svg);
        if (state.diagramsToken === token && svg && entry.figure.parentNode) {
          entry.figure.textContent = "";
          entry.figure.appendChild(svg);
        }
      },
      function () {
        removeDiagramScratch(id);
      }
    ).then(next);
  }
  next();
}

// With no explicit choice the stylesheet follows the system preference, so a
// flip there changes the palette too; the media query report redraws the
// diagrams that are on screen. An explicit choice wins and needs no listener.
var systemAppearance = window.matchMedia
  ? window.matchMedia("(prefers-color-scheme: dark)")
  : null;
if (systemAppearance && systemAppearance.addEventListener) {
  systemAppearance.addEventListener("change", function () {
    if (!document.documentElement.hasAttribute("data-theme")) {
      redrawDiagrams();
    }
  });
}

// ---------------------------------------------------------------- routing --

// Translate an old `/?path=<file>` bookmark before the first render, without
// adding a history entry (design D3).
function translateLegacyAddress() {
  if (location.pathname !== "/") {
    return;
  }
  var params = new URLSearchParams(location.search);
  var path = params.get("path");
  if (path) {
    history.replaceState(null, "", "/file?path=" + encodeURIComponent(path));
  }
}

// The screen an address names; anything else is the not-found screen.
function parseRoute() {
  var path = location.pathname;
  var params = new URLSearchParams(location.search);
  if (path === "/") {
    // The root shows the last run; when there is none, the Dream screen falls
    // back to Changes (spec: root address lands on the last run / on Changes).
    return { name: "dream", params: params, root: true };
  }
  if (path === "/dream") {
    return { name: "dream", params: params, root: false };
  }
  if (path === "/changes") {
    return { name: "changes", params: params };
  }
  if (path === "/files") {
    return { name: "files", params: params };
  }
  if (path === "/search") {
    return { name: "search", params: params };
  }
  if (path === "/file") {
    return { name: "file", params: params };
  }
  return { name: "notfound", params: params };
}

// Mark the header's current screen; the Reader marks itself.
function markNav(name) {
  var links = document.querySelectorAll(".screens a");
  for (var i = 0; i < links.length; i++) {
    if (links[i].dataset.screen === name) {
      links[i].setAttribute("aria-current", "page");
    } else {
      links[i].removeAttribute("aria-current");
    }
  }
}

// Navigate to an address: one history entry, then render the screen.
function navigate(address, replace) {
  if (replace) {
    history.replaceState(null, "", address);
  } else {
    history.pushState(null, "", address);
  }
  render();
}

// Render the screen the address names.
function render() {
  state.route = parseRoute();
  markNav(state.route.name);
  // The Reader's remembered origin only lives while the Reader is open; a
  // pending row focus only belongs on a list screen (design D10).
  if (state.route.name !== "file") {
    state.returnAddress = null;
    state.returnRowHref = null;
  }
  if (!isListScreen()) {
    state.pendingRowFocus = null;
  }
  // Drop the previous screen's rebuild hooks before the new screen claims them.
  state.changesFeed = null;
  state.filesList = null;
  state.filesView = null;
  state.filesCount = null;
  state.searchResults = null;
  state.searchCount = null;
  state.readerBody = null;
  state.reader = null;
  state.readerLines = null;
  state.readerHead = null;
  state.readerOffered = null;
  state.readerUpdateBanner = null;
  state.dream = null;
  state.dreamBody = null;
  // Drop the previous screen's diagrams: a draw still in flight must not land
  // on the new screen (design D4).
  state.diagrams = [];
  state.diagramsToken += 1;
  hideNewChanges();
  screen.textContent = "";
  switch (state.route.name) {
    case "changes":
      renderChanges(screen, state.route.params);
      break;
    case "files":
      renderFiles(screen, state.route.params);
      break;
    case "search":
      renderSearch(screen, state.route.params);
      break;
    case "file":
      renderReader(screen, state.route.params);
      break;
    case "dream":
      renderDream(screen, state.route.params, state.route.root);
      break;
    default:
      renderNotFound(screen);
  }
}

// A same-origin link; every screen navigation uses real <a href> elements so
// middle-click, copy-link, and open-in-new-tab work (design D7).
function link(address, text, className) {
  var anchor = document.createElement("a");
  anchor.href = address;
  anchor.textContent = text;
  if (className) {
    anchor.className = className;
  }
  return anchor;
}

// Open a list row: remember the list address and that row, so the Reader can
// return there and restore the cursor (design D10), then show the row.
function openRow(anchor) {
  state.returnAddress = location.pathname + location.search;
  state.returnRowHref = anchor.getAttribute("href");
  navigate(state.returnRowHref, false);
}

// Intercept plain left clicks on same-origin links and route them in-page.
document.addEventListener("click", function (event) {
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey
  ) {
    return;
  }
  var anchor = event.target.closest("a");
  if (!anchor || anchor.target) {
    return;
  }
  var href = anchor.getAttribute("href");
  if (!href || href.charAt(0) !== "/") {
    return;
  }
  event.preventDefault();
  if (anchor.classList && anchor.classList.contains("row")) {
    openRow(anchor);
    return;
  }
  // The back link returns to the remembered row (design D10).
  if (anchor.classList && anchor.classList.contains("back")) {
    state.pendingRowFocus = state.returnRowHref || null;
  }
  navigate(href, false);
});

window.addEventListener("popstate", render);

// The list the Reader returns to: the address it was opened from, or the origin
// screen named by `from` when it was opened directly (design D10).
function readerBackAddress(from) {
  if (state.returnAddress) {
    return state.returnAddress;
  }
  if (from === "files") {
    return "/files";
  }
  if (from === "search") {
    return "/search";
  }
  return "/changes";
}

// Return from the Reader to that list, restoring the row cursor there.
function returnToOrigin() {
  var from = state.reader ? state.reader.from : "changes";
  state.pendingRowFocus = state.returnRowHref || null;
  navigate(readerBackAddress(from), false);
}

// The current list screen's filter input, or null on a screen without one.
function currentFilter() {
  if (state.route.name === "search") {
    return screen.querySelector(".search-input");
  }
  if (state.route.name !== "changes" && state.route.name !== "files") {
    return null;
  }
  return screen.querySelector(".field input");
}

// One global key dispatcher (spec: keyboard shortcuts). Escape is handled
// first, so a focused filter is released and a native dialog's own Escape still
// closes it; then every other shortcut is suppressed while a modifier is held,
// an editable element has focus, or a dialog is open, so typing and open
// dialogs are never hijacked.
function isEditableTarget(target) {
  return !!(
    target &&
    target.closest &&
    target.closest("input, textarea, select, [contenteditable]")
  );
}

function anyDialogOpen() {
  return !!(
    (settingsDialog && settingsDialog.open) ||
    (shortcutsDialog && shortcutsDialog.open)
  );
}

// Focus the current list screen's path filter; nothing to do where there is
// none (spec: path filters focus with a slash shortcut).
function focusCurrentFilter(event) {
  var input = currentFilter();
  if (!input) {
    return;
  }
  event.preventDefault();
  input.focus();
  var end = input.value.length;
  if (input.setSelectionRange) {
    input.setSelectionRange(end, end);
  }
}

// Whether the open screen is a list whose rows the cursor walks: Changes,
// Files, or Search (spec: keyboard shortcuts — the row cursor moves through
// the current list).
function isListScreen() {
  return (
    state.route.name === "changes" ||
    state.route.name === "files" ||
    state.route.name === "search"
  );
}

// The focused row of the current list, or null on another screen (design D4).
function focusedRow() {
  if (!isListScreen()) {
    return null;
  }
  var rows = screen.querySelectorAll(".rows a.row");
  for (var i = 0; i < rows.length; i++) {
    if (rows[i] === document.activeElement) {
      return rows[i];
    }
  }
  return null;
}

// Space toggles the selected row's disclosure (spec: a file's disclosure
// unfolds its version timeline): Enter still opens the row in the Reader, and
// Space unfolds it. Returns true only when there was a timeline to toggle, so
// Space keeps its page-scroll default everywhere else.
function toggleFocusedRow() {
  var row = focusedRow();
  if (!row || !row.parentNode) {
    return false;
  }
  var twisty = row.parentNode.querySelector(".twisty");
  if (!twisty || twisty.tagName !== "BUTTON") {
    return false;
  }
  twisty.click();
  return true;
}

// Move the row cursor (design D4): DOM focus over the current list's row links,
// the first or last row when none is focused, scrolled into view. Returns true
// only when focus actually moved, so the caller swallows the arrow key just
// then - at either end of the list, and on the Reader, the arrow keeps its
// normal page scroll.
function moveRowCursor(delta) {
  if (!isListScreen()) {
    return false;
  }
  var rows = Array.prototype.slice.call(screen.querySelectorAll(".rows a.row"));
  if (rows.length === 0) {
    return false;
  }
  var current = rows.indexOf(document.activeElement);
  var next;
  if (current === -1) {
    next = delta > 0 ? 0 : rows.length - 1;
  } else {
    next = current + delta;
    if (next < 0 || next >= rows.length) {
      return false;
    }
  }
  var row = rows[next];
  row.focus();
  if (row.scrollIntoView) {
    row.scrollIntoView({ block: "nearest" });
  }
  return true;
}

// After returning to a list, put the cursor back on the row that was opened
// (design D10). A live push may render the list before the fetch lands, so the
// pending focus waits for its row rather than being dropped on a miss.
function restoreRowFocus() {
  var href = state.pendingRowFocus;
  if (!href) {
    return;
  }
  var rows = screen.querySelectorAll(".rows a.row");
  for (var i = 0; i < rows.length; i++) {
    if (rows[i].getAttribute("href") === href) {
      state.pendingRowFocus = null;
      rows[i].focus();
      if (rows[i].scrollIntoView) {
        rows[i].scrollIntoView({ block: "nearest" });
      }
      return;
    }
  }
}

document.addEventListener("keydown", function (event) {
  if (event.key === "Escape") {
    var focused = document.activeElement;
    if (focused && focused.matches && focused.matches(".field input, .search-input")) {
      focused.blur();
    }
    return;
  }
  if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) {
    return;
  }
  if (anyDialogOpen()) {
    return;
  }
  // The path filter is the one editable control the arrows leave: with it
  // focused, Arrow Down / Arrow Up drop into the list rather than staying put
  // (a single-line search box has no vertical cursor movement to lose). Every
  // other key, and every other editable element, is left alone.
  var target = event.target;
  var leavesFilter =
    (event.key === "ArrowDown" || event.key === "ArrowUp") &&
    !!(target && target.matches && target.matches(".field input"));
  if (!leavesFilter && isEditableTarget(target)) {
    return;
  }
  switch (event.key) {
    case "/":
      focusCurrentFilter(event);
      return;
    case "1":
      event.preventDefault();
      navigate("/changes", false);
      return;
    case "2":
      event.preventDefault();
      navigate("/files", false);
      return;
    case "3":
      event.preventDefault();
      navigate("/search", false);
      return;
    case "s":
      event.preventDefault();
      openSettings();
      return;
    case "?":
      event.preventDefault();
      openShortcuts(null);
      return;
    case "ArrowDown":
      if (moveRowCursor(1)) {
        event.preventDefault();
      }
      return;
    case "ArrowUp":
      if (moveRowCursor(-1)) {
        event.preventDefault();
      }
      return;
    case "ArrowLeft":
      if (state.route.name === "file") {
        event.preventDefault();
        returnToOrigin();
      }
      return;
    case "ArrowRight": {
      var selected = focusedRow();
      if (selected) {
        event.preventDefault();
        openRow(selected);
      }
      return;
    }
    case " ":
      if (toggleFocusedRow()) {
        event.preventDefault();
      }
      return;
    case "c":
      event.preventDefault();
      copyShownMarkdown(currentCopyButton());
      return;
    default:
      return;
  }
});

// ---------------------------------------------------------- relative time --

// A stored `YYYY-MM-DDTHH:MM:SSZ` timestamp as a label relative to `now`: the
// compact ladder `just now`, `Nm`, `Nh`, `Nd`, `Nw`, `Nmo`, `Ny`, ages floored
// so a label never claims more time than has passed (design D1). A timestamp
// ahead of the clock (clock skew, or a file touched with a future time) reads
// as `just now` rather than a negative age (design D6).
function relativeTime(iso, now) {
  var at = Date.parse(iso);
  if (isNaN(at)) {
    return "just now";
  }
  var seconds = Math.floor(((now === undefined ? Date.now() : now) - at) / 1000);
  if (seconds < 60) {
    return "just now";
  }
  var minutes = Math.floor(seconds / 60);
  if (minutes < 60) {
    return minutes + "m ago";
  }
  var hours = Math.floor(minutes / 60);
  if (hours < 24) {
    return hours + "h ago";
  }
  var days = Math.floor(hours / 24);
  if (days < 7) {
    return days + "d ago";
  }
  if (days < 30) {
    return Math.floor(days / 7) + "w ago";
  }
  if (days < 365) {
    return Math.floor(days / 30) + "mo ago";
  }
  return Math.floor(days / 365) + "y ago";
}

// The exact recorded time for a label's tooltip, in the reader's local zone; a
// value that does not parse falls back to the raw string so nothing disappears
// (design D4).
function timeTitle(iso) {
  var at = new Date(iso);
  if (isNaN(at.getTime())) {
    return iso;
  }
  return at.toLocaleString();
}

// A time cell: its label reads relative to now, it carries the exact timestamp
// for the ticker to recompute from, and its tooltip holds the exact time
// (design D3, D4). Every timestamp the viewer shows is built through here.
function timeNode(tag, className, iso) {
  var node = element(tag, className, relativeTime(iso));
  node.setAttribute("data-at", iso);
  node.title = timeTitle(iso);
  return node;
}

// Refresh every relative label in place as the clock advances, without
// rebuilding rows, so scroll position, row focus and an unfolded timeline stay
// put (design D3). One timer for the page's lifetime drives it (design D5).
function refreshTimes() {
  var now = Date.now();
  var nodes = document.querySelectorAll("[data-at]");
  for (var i = 0; i < nodes.length; i++) {
    nodes[i].textContent = relativeTime(nodes[i].getAttribute("data-at"), now);
  }
}

// ---------------------------------------------------------------- screens --

// The Changes screen's timespan choices, matching the CLI's common presets
// (design D4); the default is the last 24 hours.
var SPANS = ["24h", "7d", "all"];

function normalizeSpan(span) {
  return SPANS.indexOf(span) === -1 ? "24h" : span;
}

// The Changes address for a filter choice (design D3): the span is always
// recorded, the path filter only when it has text.
function changesAddress(span, filter) {
  var params = new URLSearchParams();
  params.set("span", span);
  if (filter) {
    params.set("path", filter);
  }
  return "/changes?" + params.toString();
}

// Update the address without re-rendering: typing in the filter must not
// rebuild the toolbar and lose the cursor.
function replaceChangesAddress(span, filter) {
  history.replaceState(null, "", changesAddress(span, filter));
}

// A stored `YYYY-MM-DDTHH:MM:SSZ` timestamp `ms` milliseconds before now:
// stored timestamps sort chronologically, so filtering is a string compare.
function isoSeconds(ms) {
  return new Date(ms).toISOString().slice(0, 19) + "Z";
}

// The oldest timestamp the chosen span includes; `""` for all changes.
function spanCutoff(span) {
  var day = 24 * 60 * 60 * 1000;
  if (span === "24h") {
    return isoSeconds(Date.now() - day);
  }
  if (span === "7d") {
    return isoSeconds(Date.now() - 7 * day);
  }
  return "";
}

function filterChanges(changes) {
  var view = state.changesView;
  var cutoff = spanCutoff(view.span);
  return changes.filter(function (change) {
    if (cutoff && change.recorded_at < cutoff) {
      return false;
    }
    return !view.filter || change.path.indexOf(view.filter) !== -1;
  });
}

// Fetch the feed once per screen visit; the live stream updates it later
// (design D5).
function loadChanges() {
  return fetch("/api/changes")
    .then(function (response) {
      return response.json();
    })
    .then(function (data) {
      if (data.error) {
        showNotice(data.error);
        return;
      }
      clearNotice();
      state.changes = data.changes || [];
    })
    .catch(function (error) {
      showNotice("Cannot reach the viewer: " + error);
    });
}

function renderChanges(target, params) {
  var span = normalizeSpan(params.get("span"));
  var filter = params.get("path") || "";
  state.changesView = { span: span, filter: filter };

  var head = element("div", "screen-head");
  head.appendChild(
    element(
      "p",
      "muted",
      "Changes grouped by file, most recently changed first. Select a file to read its latest version, or unfold it to see each change."
    )
  );
  head.appendChild(filterHint());
  target.appendChild(head);

  var toolbar = element("div", "toolbar");
  SPANS.forEach(function (choice) {
    var chip = link(changesAddress(choice, filter), choice, "chip");
    if (choice === span) {
      chip.className = "chip selected";
      chip.setAttribute("aria-current", "true");
    }
    toolbar.appendChild(chip);
  });

  toolbar.appendChild(
    filterField(filter, "Filter changes by path", function (event) {
      if (!state.changesView) {
        return;
      }
      var input = event.target;
      state.changesView.filter = input.value;
      replaceChangesAddress(state.changesView.span, input.value);
      renderChangesFeed();
    })
  );
  target.appendChild(toolbar);

  var feed = element("div", "feed");
  state.changesFeed = feed;
  target.appendChild(feed);

  loadChanges().then(renderChangesFeed);
}

function renderChangesFeed() {
  var feed = state.changesFeed;
  if (!feed) {
    return;
  }
  feed.textContent = "";
  if (state.changes.length === 0) {
    feed.appendChild(
      element(
        "p",
        "muted empty",
        "No changes recorded yet. As agent sessions create and edit memory files, every change shows up here automatically."
      )
    );
    return;
  }
  var filtered = filterChanges(state.changes);
  if (filtered.length === 0) {
    feed.appendChild(
      element("p", "muted empty", "No changes match the current filters.")
    );
    return;
  }
  var rows = element("div", "rows");
  groupChangesByPath(filtered).forEach(function (group) {
    rows.appendChild(changeGroup(group));
  });
  feed.appendChild(rows);
  restoreRowFocus();
}

// The feed's changes grouped by file (spec: Main page shows the changes feed
// newest first). The filtered feed is already newest first, so the first entry
// per path is the file's latest change and the map's insertion order is the
// newest-first file order.
function groupChangesByPath(changes) {
  var groups = new Map();
  changes.forEach(function (change) {
    if (!groups.has(change.path)) {
      groups.set(change.path, []);
    }
    groups.get(change.path).push(change);
  });
  return Array.from(groups.values());
}

// A file's latest version: the record with the highest recorded version number,
// never the group's first element. `recorded_at` has one-second resolution, so a
// file's newest versions routinely share a second and feed order alone cannot
// identify the latest (design D2; spec: `web-ui`, "A file's latest version is
// its highest version number"). A group with no recorded version falls back to
// its first element.
function highestVersion(changes) {
  var best = null;
  changes.forEach(function (change) {
    if (change.seq !== null && (best === null || change.seq > best.seq)) {
      best = change;
    }
  });
  return best || changes[0];
}

// One feed row: a file, not a change (spec: Main page shows the changes feed
// newest first). The row shows the file's latest change — time, path with the
// current description under it, and latest version — and links to that
// version; the disclosure unfolds the file's version timeline (design D2, D6).
// A `new` entry (no record) keeps a static marker.
function changeGroup(group) {
  var entry = element("div", "entry");
  var wrap = element("div", "row-wrap");
  // The row's badge, link and time all describe the file's latest version, which
  // is its highest recorded version rather than the group's first element
  // (design D2).
  var latest = highestVersion(group);
  // A recorded file's timeline unfolds even when it has a single version; a
  // `new` entry (no record) has nothing to unfold (design D4).
  var canUnfold = latest.seq !== null;

  var twisty;
  if (canUnfold) {
    twisty = element("button", "twisty");
    twisty.type = "button";
    twisty.setAttribute(
      "aria-expanded",
      state.openTimeline[latest.path] ? "true" : "false"
    );
    twisty.setAttribute("aria-label", "Changes for " + latest.path);
    twisty.addEventListener("click", function () {
      toggleTimeline(latest.path, entry, twisty, group, "changes");
    });
  } else {
    twisty = element("span", "twisty static");
    twisty.setAttribute("aria-hidden", "true");
  }
  wrap.appendChild(twisty);

  var row = link(
    readerAddress(latest.path, latest.seq, "changes"),
    "",
    "row group-row"
  );
  row.appendChild(timeNode("span", "when", latest.recorded_at));
  var file = element("span", "file");
  file.appendChild(element("span", "path", latest.path));
  if (latest.description) {
    file.appendChild(element("span", "desc", latest.description));
  }
  row.appendChild(file);
  var meta = element("span", "meta");
  meta.appendChild(
    element("span", "version", latest.seq === null ? "—" : "v" + latest.seq)
  );
  row.appendChild(meta);
  wrap.appendChild(row);
  entry.appendChild(wrap);

  if (canUnfold) {
    var panel = element("div", "timeline");
    panel.hidden = !state.openTimeline[latest.path];
    entry.appendChild(panel);
    if (state.openTimeline[latest.path]) {
      renderTimeline(panel, group, "changes");
    }
  }
  return entry;
}

// One file's version timeline, newest first, shared by both list screens
// (spec: a file's disclosure unfolds its version timeline): version, time,
// cause, `+N -M`, and the description when that version changed it, the latest
// version marked current. Each row links to its own version in the Reader.
function renderTimeline(panel, changes, from) {
  panel.textContent = "";
  var tl = element("div", "tl");
  // The current marker follows the file's highest version, not the first row
  // (design D2).
  var newest = highestVersion(changes);
  var latest = newest ? newest.seq : null;
  changes.forEach(function (change) {
    var row = link(readerAddress(change.path, change.seq, from), "", "tl-row");
    var version = element(
      "span",
      "v",
      change.seq === null ? "—" : "v" + change.seq
    );
    if (change.seq === latest) {
      version.className = "v current";
    }
    row.appendChild(version);
    row.appendChild(timeNode("span", "t", change.recorded_at));
    row.appendChild(element("span", "c", change.cause));
    var size = element("span", "size");
    size.appendChild(element("span", "added", "+" + change.added));
    size.appendChild(element("span", "removed", "-" + change.removed));
    row.appendChild(size);
    // The change's message, when its record carries one (spec: the message
    // appears in the timeline). A version without one shows none.
    var message = element("span", "m");
    if (change.message) {
      message.textContent = change.message;
      message.title = change.message;
    }
    row.appendChild(message);
    var description = element("span", "d");
    if (change.description_changed && change.version_description) {
      description.textContent = change.version_description;
    }
    row.appendChild(description);
    tl.appendChild(row);
  });
  panel.appendChild(tl);
}

// Fold or unfold a file's version timeline (spec: a file's disclosure unfolds
// its version timeline). The timeline is derived from the feed already held,
// so no fetch is made.
function toggleTimeline(path, entry, twisty, changes, from) {
  var open = !state.openTimeline[path];
  state.openTimeline[path] = open;
  twisty.setAttribute("aria-expanded", open ? "true" : "false");
  var panel = entry.querySelector(".timeline");
  if (!panel) {
    return;
  }
  panel.hidden = !open;
  if (open) {
    renderTimeline(panel, changes, from);
  }
}

// A file's recorded changes from the feed already held, newest first (spec:
// the timeline needs no per-file fetch). The feed is all-time and newest first,
// so a straight filter keeps that order.
function fileTimeline(path) {
  return state.changes.filter(function (change) {
    return change.path === path;
  });
}

// The "N new changes" affordance while the feed is scrolled away from the
// top (design D5): the rows stay put until the user asks for the new ones.
var newChanges = null;

function showNewChanges(count) {
  if (!newChanges) {
    newChanges = element("button", "new-changes");
    newChanges.type = "button";
    newChanges.addEventListener("click", function () {
      hideNewChanges();
      window.scrollTo(0, 0);
      renderChangesFeed();
    });
    document.body.appendChild(newChanges);
  }
  newChanges.textContent =
    count + (count === 1 ? " file changed" : " files changed");
  newChanges.hidden = false;
}

function hideNewChanges() {
  if (newChanges) {
    newChanges.hidden = true;
  }
}

function renderFiles(target, params) {
  var filter = params.get("q") || "";
  state.filesView = { filter: filter };

  var head = element("div", "screen-head");
  head.appendChild(
    element(
      "p",
      "muted",
      "Every file in your memory."
    )
  );
  var meta = element("span", "screen-meta");
  state.filesCount = element("span", "count", "");
  meta.appendChild(state.filesCount);
  head.appendChild(meta);
  target.appendChild(head);

  var toolbar = element("div", "toolbar");
  toolbar.appendChild(
    filterField(filter, "Filter files by path", function (event) {
      if (!state.filesView) {
        return;
      }
      state.filesView.filter = event.target.value;
      history.replaceState(null, "", filesAddress(event.target.value));
      renderFilesList();
    })
  );
  target.appendChild(toolbar);

  var list = element("div", "files");
  state.filesList = list;
  target.appendChild(list);

  loadFiles().then(renderFilesList);
}

// The Files address for a filter choice (design D3).
function filesAddress(filter) {
  return filter ? "/files?q=" + encodeURIComponent(filter) : "/files";
}

function loadFiles() {
  return fetch("/api/files")
    .then(function (response) {
      return response.json();
    })
    .then(function (data) {
      if (data.error) {
        showNotice(data.error);
        return;
      }
      clearNotice();
      state.files = data.files || [];
    })
    .catch(function (error) {
      showNotice("Cannot reach the viewer: " + error);
    });
}

// ---------------------------------------------------------------- search --

// The Search screen (spec: web-ui — Viewer offers semantic search): a query
// box and the ranked results, one row per matching file. The query lives in
// the address, so a reload keeps the results; a row opens the Reader, which
// returns here (design D3, D10).
function renderSearch(target, params) {
  var query = params.get("q") || "";

  var head = element("div", "screen-head");
  head.appendChild(
    element("p", "muted", "Find files by meaning, not just by name.")
  );
  var meta = element("span", "screen-meta");
  state.searchCount = element("span", "count", "");
  meta.appendChild(state.searchCount);
  head.appendChild(meta);
  target.appendChild(head);

  var form = element("form", "search-form");
  var input = document.createElement("input");
  input.type = "search";
  input.className = "search-input";
  input.placeholder = "Search your memory";
  input.value = query;
  input.setAttribute("aria-label", "Search your memory");
  form.appendChild(input);
  form.addEventListener("submit", function (event) {
    event.preventDefault();
    navigate(searchAddress(input.value.trim()), false);
  });
  target.appendChild(form);

  var results = element("div", "results");
  state.searchResults = results;
  target.appendChild(results);

  if (query.trim() === "") {
    results.appendChild(
      element("p", "muted empty", "Type a query to search your memory.")
    );
    return;
  }
  // The first search may download the model and build the index, so say so
  // rather than appearing to hang (spec: web-ui — the first search builds the
  // index).
  results.appendChild(element("p", "muted empty", "Preparing the index…"));
  runSearch(query);
  input.focus();
}

function searchAddress(query) {
  return query ? "/search?q=" + encodeURIComponent(query) : "/search";
}

function runSearch(query) {
  fetch("/api/search?q=" + encodeURIComponent(query))
    .then(function (response) {
      return response.json();
    })
    .then(function (data) {
      if (!state.searchResults) {
        return;
      }
      if (data.error) {
        showNotice(data.error);
        return;
      }
      clearNotice();
      renderSearchResults(data);
    })
    .catch(function (error) {
      showNotice("Cannot reach the viewer: " + error);
    });
}

function renderSearchResults(data) {
  var results = state.searchResults;
  if (!results) {
    return;
  }
  results.textContent = "";
  var hits = data.results || [];
  if (state.searchCount) {
    state.searchCount.textContent =
      hits.length === 0
        ? ""
        : hits.length + (hits.length === 1 ? " file" : " files");
  }
  if (hits.length === 0) {
    results.appendChild(element("p", "muted empty", "No memories match that."));
    return;
  }
  var rows = element("div", "rows");
  hits.forEach(function (hit) {
    rows.appendChild(searchEntry(hit));
  });
  results.appendChild(rows);
  restoreRowFocus();
}

// One search result: the file's path, the matching excerpt under it, and the
// line range. The row is a real link, so it opens the Reader like any other;
// the disclosure unfolds the full matching chunk in place (spec: a search
// result unfolds its matching chunk).
function searchEntry(hit) {
  var entry = element("div", "entry");
  var wrap = element("div", "row-wrap");
  var open = !!state.openChunk[hit.path];
  var twisty = element("button", "twisty");
  twisty.type = "button";
  twisty.setAttribute("aria-expanded", open ? "true" : "false");
  twisty.setAttribute("aria-label", "Matching text for " + hit.path);
  twisty.addEventListener("click", function () {
    toggleChunk(hit.path, entry, twisty, hit);
  });
  wrap.appendChild(twisty);

  var row = link(readerAddress(hit.path, null, "search"), "", "row file-row");
  var name = element("span", "file");
  name.appendChild(element("span", "path", hit.path));
  if (hit.excerpt) {
    name.appendChild(element("span", "desc", hit.excerpt));
  }
  row.appendChild(name);
  var meta = element("span", "meta");
  meta.appendChild(
    element("span", "lines", "lines " + hit.start_line + "-" + hit.end_line)
  );
  row.appendChild(meta);
  wrap.appendChild(row);
  entry.appendChild(wrap);

  var panel = element("div", "chunk");
  panel.hidden = !open;
  entry.appendChild(panel);
  if (open) {
    renderChunk(panel, hit);
  }
  return entry;
}

// Fold or unfold a search result's matching chunk (spec: a search result
// unfolds its matching chunk). The chunk text is already held, so no fetch is
// made, and the open state is keyed by path so it survives a re-render.
function toggleChunk(path, entry, twisty, hit) {
  var open = !state.openChunk[path];
  state.openChunk[path] = open;
  twisty.setAttribute("aria-expanded", open ? "true" : "false");
  var panel = entry.querySelector(".chunk");
  if (!panel) {
    return;
  }
  panel.hidden = !open;
  if (open) {
    renderChunk(panel, hit);
  }
}

// The unfolded chunk: its line range and the full matching text as plain text,
// inserted as text so it stays inert (spec: rendered content cannot execute
// scripts; markdown rendering stays a Reader concern). An empty chunk says so
// rather than showing nothing (spec: a result with no chunk text).
function renderChunk(panel, hit) {
  panel.textContent = "";
  panel.appendChild(
    element("p", "chunk-range", "lines " + hit.start_line + "-" + hit.end_line)
  );
  if (hit.chunk) {
    panel.appendChild(element("div", "chunk-text", hit.chunk));
  } else {
    panel.appendChild(
      element("p", "muted empty", "No matching text available.")
    );
  }
}

// Same-directory key; the root is the empty key (design D3).
function directoryOf(path) {
  var slash = path.lastIndexOf("/");
  return slash === -1 ? "" : path.slice(0, slash);
}

function renderFilesList() {
  var list = state.filesList;
  if (!list) {
    return;
  }
  list.textContent = "";

  var filter = state.filesView.filter;
  var filtered = state.files.filter(function (file) {
    return !filter || file.path.indexOf(filter) !== -1;
  });
  updateFilesCount(filtered.length, state.files.length, filter);

  if (state.files.length === 0) {
    list.appendChild(
      element(
        "p",
        "muted empty",
        "No memory files yet."
      )
    );
    return;
  }
  if (filtered.length === 0) {
    list.appendChild(element("p", "muted empty", "No files match the filter."));
    return;
  }

  // Group by directory, directories in path order with the root first.
  var groups = new Map();
  filtered.forEach(function (file) {
    var directory = directoryOf(file.path);
    if (!groups.has(directory)) {
      groups.set(directory, []);
    }
    groups.get(directory).push(file);
  });
  var directories = Array.from(groups.keys()).sort();
  directories.forEach(function (directory) {
    list.appendChild(
      element("h2", "group", directory === "" ? "Top level" : directory + "/")
    );
    var rows = element("div", "rows");
    groups.get(directory).forEach(function (file) {
      rows.appendChild(fileEntry(file));
    });
    list.appendChild(rows);
  });
  restoreRowFocus();
}

// The count names the files currently listed; a filter makes the total visible
// so it is clear what was narrowed away (design D4).
function updateFilesCount(shown, total, filter) {
  if (!state.filesCount) {
    return;
  }
  var noun = total === 1 ? " file" : " files";
  state.filesCount.textContent = filter
    ? shown + " of " + total + noun
    : total + noun;
}

// One Files entry: a row (the `▸` disclosure, then a link holding the path and
// its description, and the right cluster) plus the version-timeline panel the
// disclosure unfolds. The created date is the file's first recorded version
// when it has history, otherwise the filesystem's; when the two dates are the
// same instant, one stamp carries both (design D5). The link opens the Reader
// at the file's latest version.
function fileEntry(file) {
  var entry = element("div", "entry");
  var wrap = element("div", "row-wrap");

  // The disclosure is offered whenever the file has a recorded version; a file
  // with no record keeps a static marker (design D4).
  var hasTimeline = file.latest_version !== null;
  var twisty;
  if (hasTimeline) {
    twisty = element("button", "twisty");
    twisty.type = "button";
    twisty.setAttribute(
      "aria-expanded",
      state.openTimeline[file.path] ? "true" : "false"
    );
    twisty.setAttribute("aria-label", "Changes for " + file.path);
    twisty.addEventListener("click", function () {
      toggleTimeline(file.path, entry, twisty, fileTimeline(file.path), "files");
    });
  } else {
    twisty = element("span", "twisty static");
    twisty.setAttribute("aria-hidden", "true");
  }
  wrap.appendChild(twisty);

  var row = link(
    "/file?path=" + encodeURIComponent(file.path) + "&from=files",
    "",
    "row file-row"
  );
  var name = element("span", "file");
  name.appendChild(element("span", "path", file.path));
  if (file.description) {
    name.appendChild(element("span", "desc", file.description));
  }
  row.appendChild(name);

  var meta = element("span", "meta");
  var count =
    file.lines === null
      ? "—"
      : file.lines + (file.lines === 1 ? " line" : " lines");
  meta.appendChild(element("span", "lines", count));
  // Always render the version cell, empty when the file has no record, so the
  // date column starts at the same place whether or not a version is shown.
  meta.appendChild(
    element(
      "span",
      "version",
      file.latest_version === null ? "" : "v" + file.latest_version
    )
  );
  // One timestamp is enough: a file with recorded history shows when it last
  // changed (for a single version, that is also its creation); a file with no
  // record shows when it was created, from the filesystem.
  var stamp = file.last_changed || file.created;
  if (stamp) {
    meta.appendChild(timeNode("span", "stamp", stamp));
  }
  row.appendChild(meta);
  wrap.appendChild(row);
  entry.appendChild(wrap);

  if (hasTimeline) {
    var panel = element("div", "timeline");
    panel.hidden = !state.openTimeline[file.path];
    entry.appendChild(panel);
    if (state.openTimeline[file.path]) {
      renderTimeline(panel, fileTimeline(file.path), "files");
    }
  }
  return entry;
}

// The Reader's address for a file, an optional version, and its origin
// screen (design D3, D9).
function readerAddress(path, version, from) {
  var params = new URLSearchParams();
  params.set("path", path);
  if (version !== null && version !== undefined && version !== "") {
    params.set("version", version);
  }
  params.set("from", from);
  return "/file?" + params.toString();
}

function loadFile(path, version, from) {
  var address = "/api/file?path=" + encodeURIComponent(path);
  if (version) {
    address += "&version=" + encodeURIComponent(version);
  }
  // The Reader's origin travels with the request so a document link the server
  // rewrites carries it, keeping the back link's list (design D5).
  if (from) {
    address += "&from=" + encodeURIComponent(from);
  }
  return fetch(address)
    .then(function (response) {
      return response.json().then(function (data) {
        return { status: response.status, data: data };
      });
    })
    .catch(function (error) {
      return {
        status: 0,
        data: { error: "Cannot reach the viewer: " + error }
      };
    });
}

// ------------------------------------------------------------ copy markdown --

// The Reader's copy control (design D3): a labelled button in the head row
// that copies the raw markdown of the version on screen. The source travels
// with the rendered HTML in `state.reader.data.markdown`, so the copy is the
// exact source and always matches the shown version (design D5).
var COPY_LABEL = "Copy markdown";
var COPIED_LABEL = "Copied";

// The Reader's live copy control, when one is on screen: the `c` shortcut uses
// it so the label still flips (design D5).
function currentCopyButton() {
  return state.readerHead ? state.readerHead.querySelector(".copy-markdown") : null;
}

function copyControl() {
  var button = element("button", "copy-markdown", COPY_LABEL);
  button.type = "button";
  button.setAttribute("aria-label", "Copy this file's markdown to the clipboard");
  // The visible label swap is the confirmation; announce it too (design D4).
  button.setAttribute("aria-live", "polite");
  button.addEventListener("click", function () {
    copyShownMarkdown(button);
  });
  return button;
}

// Write `text` to the clipboard, preferring the async API and falling back to
// a hidden selection for a non-secure context (a LAN bind), an older browser,
// or a refused async write (design D2). Resolves on success, rejects when both
// paths fail.
function writeClipboard(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    return navigator.clipboard.writeText(text).catch(function () {
      return legacyCopy(text);
    });
  }
  return legacyCopy(text);
}

// The selection-based copy: a hidden textarea holds the text, so it works
// without the clipboard API. Rejects when the browser refuses the copy too.
function legacyCopy(text) {
  return new Promise(function (resolve, reject) {
    var area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.setAttribute("aria-hidden", "true");
    // Off-screen but still selectable, so the copy works without moving the
    // page or the scroll position.
    area.style.position = "fixed";
    area.style.top = "-1000px";
    area.style.left = "-1000px";
    document.body.appendChild(area);
    var selection = document.getSelection();
    var previous =
      selection && selection.rangeCount > 0 ? selection.getRangeAt(0) : null;
    area.select();
    var copied = false;
    try {
      copied = document.execCommand("copy");
    } catch (error) {
      copied = false;
    }
    document.body.removeChild(area);
    if (previous && selection) {
      selection.removeAllRanges();
      selection.addRange(previous);
    }
    if (copied) {
      resolve();
    } else {
      reject(new Error("the browser refused the clipboard write"));
    }
  });
}

// Copy the shown content and report the outcome without touching the screen's
// state: a brief label swap on success, the shared inline notice on failure
// (design D4). The shown file, version, and scroll position stay as they are.
// The button is optional - the `c` shortcut calls this with whatever copy
// control is on screen, or none - so the label swap is skipped when absent.
function copyShownMarkdown(button) {
  var reader = state.reader;
  if (!reader || !reader.data || typeof reader.data.markdown !== "string") {
    return;
  }
  writeClipboard(reader.data.markdown).then(
    function () {
      clearNotice();
      if (!button) {
        return;
      }
      button.textContent = COPIED_LABEL;
      button.classList.add("copied");
      window.setTimeout(function () {
        if (button.parentNode) {
          button.textContent = COPY_LABEL;
          button.classList.remove("copied");
        }
      }, 1200);
    },
    function () {
      showNotice("Could not copy the markdown to the clipboard.");
    }
  );
}

function renderReader(target, params) {
  var path = params.get("path");
  var version = params.get("version");
  var from = params.get("from") === "files" ? "files" : "changes";
  state.reader = { path: path, version: version, from: from, data: null };

  // The back link and the shown version's line count share the top row.
  var head = element("div", "screen-head reader-head");
  head.appendChild(
    link(
      readerBackAddress(from),
      from === "files" ? "← All files" : "← Recent changes",
      "back"
    )
  );
  state.readerLines = element("span", "lines", "");
  head.appendChild(state.readerLines);
  state.readerHead = head;
  target.appendChild(head);

  if (!path) {
    target.appendChild(
      element(
        "p",
        "muted empty",
        "No file selected. Pick one from Changes or Files."
      )
    );
    return;
  }

  var slot = element("div", "reader");
  state.readerBody = slot;
  target.appendChild(slot);

  loadFile(path, version, from).then(function (result) {
    if (state.readerBody === slot) {
      renderReaderData(result);
    }
  });
}

function renderReaderData(result) {
  var reader = state.reader;
  var slot = state.readerBody;
  var data = result.data;
  if (!reader || !slot) {
    return;
  }
  slot.textContent = "";
  if (result.status !== 200 || data.error) {
    if (state.readerLines) {
      state.readerLines.textContent = "";
    }
    slot.appendChild(
      element(
        "p",
        "error empty",
        data.error || "That file could not be read."
      )
    );
    return;
  }
  reader.data = data;
  if (state.readerLines && typeof data.lines === "number") {
    state.readerLines.textContent =
      data.lines + (data.lines === 1 ? " line" : " lines");
  }

  renderFileBar(slot, data);

  // Offer the copy control only once content is actually shown (spec: no
  // content to copy).
  if (state.readerHead && state.readerHead.parentNode) {
    var previous = state.readerHead.querySelector(".copy-markdown");
    if (previous) {
      previous.parentNode.removeChild(previous);
    }
    state.readerHead.appendChild(copyControl());
  }

  if (!data.is_current) {
    var past = element("div", "past-version");
    past.appendChild(
      element(
        "span",
        null,
        "Viewing version " +
          data.version +
          " of v" +
          data.latest_version +
          ", not the latest."
      )
    );
    past.appendChild(
      link(
        readerAddress(data.path, null, reader.from),
        "View latest",
        "latest-link"
      )
    );
    slot.appendChild(past);
  }

  var body = element("div", "file-body");
  // The server rendered and escaped this markdown; this assignment and the
  // inert `<template>` parse in `diagramSvg` are the only innerHTML uses, and
  // the existing trust boundary (design D3).
  body.innerHTML = data.html;
  slot.appendChild(body);
  state.diagrams = [];
  state.diagramsToken += 1;
  renderDiagrams(body);
}

// The file bar: the identity block (the `:: path` line and the shown version's
// description, which wraps in full) above the version row, which has the bar's
// whole width (design D1, D5). HEAD is the current content (no version in the
// address); every recorded version is a real link, the shown one is filled, and
// a long history keeps its ends and collapses the middle (design D2, D3, D6).
function renderFileBar(slot, data) {
  var bar = element("div", "file-bar");
  var name = element("span", "name");
  var nameLine = element("span", "name-line");
  nameLine.appendChild(element("span", "sig", "::"));
  nameLine.appendChild(element("span", "path", data.path));
  name.appendChild(nameLine);
  // The shown version's description sits under the path, in full (spec: Reader
  // shows the file's description).
  if (data.description) {
    name.appendChild(element("span", "desc", data.description));
  }
  bar.appendChild(name);

  var versions = element("div", "versions");
  versions.setAttribute("aria-label", "Recorded versions");

  if (data.history && data.history.length > 0) {
    appendVersionChips(versions, data);
  } else {
    versions.appendChild(element("span", "chip head-badge", "HEAD"));
  }

  bar.appendChild(versions);
  slot.appendChild(bar);
}

// The recorded versions the bar keeps as chips: the file's first two, its last
// three, and the version on screen when it is a recorded one (design D2). The
// rest collapse into the jump control, so a long history stays reachable
// without sideways scrolling (spec: a long version history stays reachable).
var VERSIONS_FIRST = 2;
var VERSIONS_LAST = 3;

function appendVersionChips(versions, data) {
  var history = data.history;
  var shown = data.is_current ? null : data.version;
  var keep = {};
  function keepSeq(seq) {
    if (seq !== null && seq !== undefined) {
      keep[seq] = true;
    }
  }
  history.slice(0, VERSIONS_FIRST).forEach(function (entry) {
    keepSeq(entry.seq);
  });
  history.slice(-VERSIONS_LAST).forEach(function (entry) {
    keepSeq(entry.seq);
  });
  keepSeq(shown);

  // A control that hides a single chip is worse than the chip; collapse only
  // when at least two versions would go behind it (design D2).
  var collapsed = history.filter(function (entry) {
    return !keep[entry.seq];
  });
  var elide = collapsed.length >= 2;
  var controlAdded = false;

  history.forEach(function (entry) {
    if (elide && !keep[entry.seq]) {
      if (!controlAdded) {
        versions.appendChild(jumpControl(data));
        controlAdded = true;
      }
      return;
    }
    versions.appendChild(versionChip(data, entry));
  });

  var head = link(
    readerAddress(data.path, null, state.reader.from),
    "HEAD",
    "chip"
  );
  head.title = "Current content";
  if (data.is_current) {
    head.className = "chip selected";
    head.setAttribute("aria-current", "true");
  }
  versions.appendChild(head);
}

// One recorded version as a chip, marked when it is the version on screen.
function versionChip(data, entry) {
  var chip = link(
    readerAddress(data.path, entry.seq, state.reader.from),
    "v" + entry.seq,
    "chip"
  );
  chip.title = versionTitle(entry);
  if (!data.is_current && entry.seq === data.version) {
    chip.className = "chip selected";
    chip.setAttribute("aria-current", "true");
  }
  return chip;
}

// The tooltip for a version chip or timeline link: the change's message first
// when it has one, then its time, cause and size.
function versionTitle(entry) {
  var base =
    entry.recorded_at +
    " · " +
    entry.cause +
    " (+" +
    entry.added +
    " -" +
    entry.removed +
    ")";
  return entry.message ? entry.message + " — " + base : base;
}

// The collapse control (design D3, D4): a native disclosure whose summary reads
// the file's version count and whose panel lists every recorded version plus
// HEAD as the Reader's own links, so a collapsed version stays bookmarkable and
// middle-clickable. The panel is bounded and scrolls on its own, so a long
// history never grows the bar.
function jumpControl(data) {
  var details = document.createElement("details");
  details.className = "versions-jump";
  var summary = document.createElement("summary");
  summary.className = "chip";
  summary.textContent =
    data.history.length +
    (data.history.length === 1 ? " version" : " versions");
  summary.title = "All recorded versions";
  details.appendChild(summary);

  var panel = element("div", "versions-panel");
  data.history.forEach(function (entry) {
    panel.appendChild(versionLink(data, entry.seq));
  });
  panel.appendChild(versionLink(data, null));
  details.appendChild(panel);
  return details;
}

// A panel entry: the same address a chip uses, so a version in the collapsed
// middle stays a real link. `seq` null is HEAD, the current content.
function versionLink(data, seq) {
  var entry = null;
  if (seq !== null) {
    entry = data.history.filter(function (candidate) {
      return candidate.seq === seq;
    })[0];
  }
  var item = link(
    readerAddress(data.path, seq, state.reader.from),
    seq === null ? "HEAD" : "v" + seq,
    "version-link"
  );
  item.title = entry ? versionTitle(entry) : "Current content";
  if (seq === null ? data.is_current : !data.is_current && seq === data.version) {
    item.className = "version-link selected";
    item.setAttribute("aria-current", "true");
  }
  return item;
}

// --------------------------------------------------------------- dream --
//
// The Dream screen (spec: `web-ui` — Dream screen shows the last run report):
// the last consolidation run's report, rendered from `dreaming/last-run.md`
// through the same file endpoint and markdown pipeline as the Reader. At `/`, a
// store with no run falls back to the Changes screen; `/dream` shows an empty
// state instead.
var DREAM_PATH = "dreaming/last-run.md";

function renderDream(target, params, isRoot) {
  state.dream = { isRoot: !!isRoot, data: null };

  var head = element("div", "screen-head dream-head");
  head.appendChild(
    element(
      "p",
      "muted",
      "The most recent consolidation run: what it changed and the findings it proposes for review."
    )
  );
  target.appendChild(head);

  var slot = element("div", "dream-report");
  state.dreamBody = slot;
  target.appendChild(slot);

  loadFile(DREAM_PATH, null, null).then(function (result) {
    if (state.dreamBody !== slot) {
      return;
    }
    if (result.status !== 200 || result.data.error) {
      if (isRoot) {
        fallBackToChanges(target);
        return;
      }
      slot.appendChild(
        element(
          "p",
          "muted empty",
          "No dream run yet. Run the dream prompt to consolidate the store; its report will appear here."
        )
      );
      return;
    }
    state.dream.data = result.data;
    renderDreamData(result.data);
  });
}

function renderDreamData(data) {
  var slot = state.dreamBody;
  if (!slot) {
    return;
  }
  slot.textContent = "";
  var body = element("div", "file-body");
  // The server rendered and escaped this markdown; this is the same innerHTML
  // trust boundary as the Reader (design D3).
  body.innerHTML = data.html;
  slot.appendChild(body);
  state.diagrams = [];
  state.diagramsToken += 1;
  renderDiagrams(body);
}

// `/` with no last run shows the Changes screen; the address stays `/`.
function fallBackToChanges(target) {
  state.dream = null;
  state.dreamBody = null;
  state.route = { name: "changes", params: new URLSearchParams() };
  markNav("changes");
  target.textContent = "";
  renderChanges(target, state.route.params);
}

// A live push moved the report: re-read and re-render it in place, without a
// reload (spec: a run updates the report live).
function refreshDream() {
  var slot = state.dreamBody;
  if (!slot) {
    return;
  }
  loadFile(DREAM_PATH, null, null).then(function (result) {
    if (state.dreamBody !== slot) {
      return;
    }
    if (result.status !== 200 || result.data.error) {
      return;
    }
    state.dream.data = result.data;
    renderDreamData(result.data);
  });
}

function renderNotFound(target) {
  var heading = document.createElement("h2");
  heading.textContent = "Not found";
  target.appendChild(heading);
  var body = document.createElement("p");
  body.appendChild(document.createTextNode("That address is not part of the viewer. "));
  body.appendChild(link("/changes", "Go to Changes"));
  target.appendChild(body);
}

// ----------------------------------------------------------- live updates --

// One stream for the page's lifetime (design D5): switching screens never
// reconnects it. The server pushes the whole feed and file index whenever
// the version store or the memory root's shape moves.
var events = new EventSource("/api/events");

events.addEventListener("changes", function (message) {
  var payload;
  try {
    payload = JSON.parse(message.data);
  } catch (error) {
    return;
  }
  if (payload.error) {
    showNotice(payload.error);
    return;
  }
  clearNotice();
  applyPush(payload.changes || [], payload.files || []);
});

// EventSource reconnects on its own; say so while it is down (design D10).
events.onerror = function () {
  showNotice("Live updates paused; reconnecting…");
};

// Apply a pushed payload to whichever screen is visible, without reloading.
function applyPush(changes, files) {
  var arriving = newGroupsSince(state.changes, changes);
  state.changes = changes;
  state.files = files;

  if (state.route.name === "changes" && state.changesFeed) {
    if (arriving > 0 && window.scrollY > 40) {
      // Keep the rows the user is reading and offer the new ones instead.
      showNewChanges(arriving);
    } else {
      hideNewChanges();
      renderChangesFeed();
    }
  }

  if (state.route.name === "files" && state.filesList) {
    // The list rebuilds; an unfolded timeline re-derives from the fresh feed
    // (spec: an unfolded timeline stays current).
    renderFilesList();
  }

  if (state.route.name === "dream" && state.dreamBody) {
    // A run rewrote the report: show the new one without a reload (spec: a run
    // updates the report live).
    refreshDream();
  }

  if (state.route.name === "file" && state.reader && state.reader.data) {
    var entry = files.filter(function (file) {
      return file.path === state.reader.data.path;
    })[0];
    if (entry && entry.latest_version !== null) {
      var shown = state.reader.data.latest_version;
      if (shown === null || entry.latest_version > shown) {
        offerNewerVersion(entry);
      }
    }
  }
}

// A feed row's identity: a recorded change by path and per-path sequence, a
// `new` entry by path alone (it has no sequence).
function feedKey(change) {
  return change.path + ":" + (change.seq === null ? "new" : change.seq);
}

// The files with a change in `next` that is not in `previous`: the grouped
// feed's new top-level rows (design D7).
function newGroupsSince(previous, next) {
  var seen = new Set();
  previous.forEach(function (change) {
    seen.add(feedKey(change));
  });
  var paths = new Set();
  next.forEach(function (change) {
    if (!seen.has(feedKey(change))) {
      paths.add(change.path);
    }
  });
  return paths.size;
}

// The Reader keeps its open content and offers the newer version instead of
// replacing what the user is reading (design D5).
function offerNewerVersion(entry) {
  var slot = state.readerBody;
  if (!slot || state.readerOffered === entry.latest_version) {
    return;
  }
  state.readerOffered = entry.latest_version;
  if (state.readerUpdateBanner && state.readerUpdateBanner.parentNode === slot) {
    slot.removeChild(state.readerUpdateBanner);
  }
  var banner = element("div", "past-version updated");
  banner.appendChild(element("span", null, "This file was updated."));
  banner.appendChild(
    link(
      readerAddress(state.reader.data.path, entry.latest_version, state.reader.from),
      "View v" + entry.latest_version,
      "latest-link"
    )
  );
  var body = slot.querySelector(".file-body");
  if (body) {
    slot.insertBefore(banner, body);
  } else {
    slot.appendChild(banner);
  }
  state.readerUpdateBanner = banner;
  markShownVersion(slot, state.reader.data);
}

// Once a live update makes HEAD stale, the bar marks the version actually on
// screen instead of HEAD, while the banner offers the newer one (design D6).
function markShownVersion(slot, data) {
  if (!slot || !data || data.version === null || data.version === undefined) {
    return;
  }
  var versions = slot.querySelector(".versions");
  if (!versions) {
    return;
  }
  var head = null;
  var target = null;
  var chips = versions.querySelectorAll(".chip");
  for (var i = 0; i < chips.length; i++) {
    if (chips[i].textContent === "HEAD") {
      head = chips[i];
    }
    if (chips[i].textContent === "v" + data.version) {
      target = chips[i];
    }
  }
  if (!head || !target || !head.classList.contains("selected")) {
    return;
  }
  head.classList.remove("selected");
  head.removeAttribute("aria-current");
  target.classList.add("selected");
  target.setAttribute("aria-current", "true");
}

// One timer for the page's lifetime keeps every relative label current, so a
// row the reader is watching ages on its own without a change or a reload
// (design D3, D5).
setInterval(refreshTimes, 30000);

translateLegacyAddress();
render();
