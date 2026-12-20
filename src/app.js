"use strict";

// The window only draws what Rust sends (id, name, kind) and asks Rust to start an app by id.
// All text goes in through textContent, never as HTML.
const KIND_LABELS = { program: "Program", url: "Web page", server: "Local server" };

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

// A `server` entry can take several seconds to answer, so the card is locked meanwhile.
async function start(tauri, app, button, status) {
  button.disabled = true;
  setStatus(status, "Starting...", false);
  try {
    await tauri.core.invoke("launch_app", { id: app.id });
    setStatus(status, "Started.", false);
  } catch (error) {
    setStatus(status, String(error), true);
  } finally {
    button.disabled = false;
  }
}

function drawCard(tauri, app) {
  const item = element("li", "card");
  const button = element("button", "card-button");
  button.type = "button";
  button.append(
    element("span", "card-name", app.name),
    element("span", "card-kind", KIND_LABELS[app.kind] ?? app.kind),
  );
  const status = element("p", "card-status");
  status.setAttribute("aria-live", "polite");
  button.addEventListener("click", () => start(tauri, app, button, status));
  item.append(button, status);
  return item;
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
  document.getElementById("cards").append(...apps.map((app) => drawCard(tauri, app)));
}

main();
