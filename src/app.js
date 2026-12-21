"use strict";

// The window only draws what Rust sends (id, name, category, kind) and asks Rust to start or
// stop an app by id. All text goes in through textContent, never as HTML.
const KIND_LABELS = { program: "Program", url: "Web page", server: "Local server" };
const BADGE_COLORS = 6; // matches --badge-0 .. --badge-5 in style.css
const POLL_MS = 2000;

// Every card, in the order drawn, and every group of cards under one heading.
const entries = [];
const groups = [];

function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function showProblem(message) {
  document.getElementById("problem-message").textContent = message;
  document.getElementById("problem").hidden = false;
}

function setStatus(status, text, isError) {
  status.textContent = text;
  status.classList.toggle("error", isError);
}

// The same id always gets the same badge color.
function badgeNumber(id) {
  let sum = 0;
  for (const char of id) sum += char.codePointAt(0);
  return sum % BADGE_COLORS;
}

function initial(name) {
  return (Array.from(name.trim())[0] ?? "?").toUpperCase();
}

// Which servers run is asked of Rust (it started them); a failed ask keeps what is shown.
async function refreshRunning(tauri) {
  let ids;
  try {
    ids = await tauri.core.invoke("running_apps");
  } catch {
    return;
  }
  for (const entry of entries) {
    if (entry.app.kind !== "server") continue;
    const running = ids.includes(entry.app.id);
    entry.state.textContent = running ? "Running (click to open again)" : "";
    entry.stop.hidden = !running;
  }
}

// A `server` entry can take several seconds to answer, so the card is locked meanwhile.
async function start(tauri, entry) {
  const { app, button, status } = entry;
  button.disabled = true;
  setStatus(status, "Starting...", false);
  try {
    await tauri.core.invoke("launch_app", { id: app.id });
    setStatus(status, app.kind === "server" ? "" : "Started.", false);
  } catch (error) {
    setStatus(status, String(error), true);
  } finally {
    button.disabled = false;
  }
  await refreshRunning(tauri);
}

async function stop(tauri, entry) {
  entry.stop.disabled = true;
  try {
    await tauri.core.invoke("stop_app", { id: entry.app.id });
    setStatus(entry.status, "Stopped.", false);
  } catch (error) {
    setStatus(entry.status, String(error), true);
  } finally {
    entry.stop.disabled = false;
  }
  await refreshRunning(tauri);
}

function drawCard(tauri, app) {
  const item = element("li", "card");
  const button = element("button", "card-button");
  button.type = "button";
  const badge = element("span", `card-badge badge-${badgeNumber(app.id)}`, initial(app.name));
  badge.setAttribute("aria-hidden", "true");
  const state = element("span", "card-state");
  const text = element("span", "card-text");
  text.append(
    element("span", "card-name", app.name),
    element("span", "card-kind", KIND_LABELS[app.kind] ?? app.kind),
    state,
  );
  button.append(badge, text);
  const status = element("p", "card-status");
  status.setAttribute("aria-live", "polite");
  const stopButton = element("button", "stop-button", "Stop");
  stopButton.type = "button";
  stopButton.hidden = true;
  item.append(button, status, stopButton);

  const entry = { app, item, button, status, state, stop: stopButton };
  entry.haystack = `${app.name} ${app.category ?? ""}`.toLowerCase();
  button.addEventListener("click", () => start(tauri, entry));
  stopButton.addEventListener("click", () => stop(tauri, entry));
  entries.push(entry);
  return entry;
}

// Cards are drawn once and only hidden or shown afterwards, so status lines survive a search.
function drawGroups(tauri, apps) {
  const byCategory = new Map();
  for (const app of apps) {
    const key = app.category ?? null;
    if (!byCategory.has(key)) byCategory.set(key, []);
    byCategory.get(key).push(app);
  }
  // Apps without a category come last, under "Other" if any other heading exists.
  const keys = [...byCategory.keys()].filter((key) => key !== null);
  const hasHeadings = keys.length > 0;
  if (byCategory.has(null)) keys.push(null);

  const container = document.getElementById("groups");
  for (const key of keys) {
    const section = element("section", "group");
    if (hasHeadings) section.append(element("h2", "group-title", key ?? "Other"));
    const list = element("ul", "cards");
    const members = byCategory.get(key).map((app) => drawCard(tauri, app));
    list.append(...members.map((entry) => entry.item));
    section.append(list);
    container.append(section);
    groups.push({ section, members });
  }
}

function applyFilter() {
  const query = document.getElementById("search").value.trim().toLowerCase();
  let shown = 0;
  for (const group of groups) {
    let visible = 0;
    for (const entry of group.members) {
      const match = query === "" || entry.haystack.includes(query);
      entry.item.hidden = !match;
      if (match) visible += 1;
    }
    group.section.hidden = visible === 0;
    shown += visible;
  }
  document.getElementById("no-match").hidden = shown > 0;
}

async function main() {
  const tauri = window.__TAURI__;
  if (!tauri || !tauri.core) {
    showProblem("This page only works inside the Homepage window.");
    return;
  }
  let apps;
  try {
    apps = await tauri.core.invoke("list_apps");
  } catch (error) {
    showProblem(String(error));
    return;
  }
  if (apps.length === 0) {
    document.getElementById("empty").hidden = false;
    return;
  }
  drawGroups(tauri, apps);
  const search = document.getElementById("search");
  search.hidden = false;
  search.addEventListener("input", applyFilter);
  if (entries.some((entry) => entry.app.kind === "server")) {
    refreshRunning(tauri);
    setInterval(() => refreshRunning(tauri), POLL_MS);
  }
}

main();
