// Opens a page in headless Chrome (or Edge) through the DevTools protocol and
// waits until a CSS selector matches, then checks the text of another one.
// Usage: node browser.mjs <chrome> <url> <selector> <element> <expected text> [<click>]
// With <click>, it first waits for that element and clicks it (a start
// button, say). Exits 1 with the page's errors and text when the selector
// and the text are not both there within 20 s.
// Every wait polls for its condition: a cold browser on a CI runner can take
// more than 10 s to start, so it gets 60 s; it picks a free DevTools port
// itself and writes it to DevToolsActivePort in its profile.
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const [chrome, url, selector, element, expected, click] = process.argv.slice(2);
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "kb-chrome-"));
const browser = spawn(chrome, ["--headless=new", "--disable-gpu", "--no-sandbox", "--no-first-run", `--user-data-dir=${profile}`, "--remote-debugging-port=0", "about:blank"], { stdio: "ignore" });
let exited = null;
browser.on("exit", (status, signal) => (exited = signal || `exit code ${status}`));
browser.on("error", (error) => (exited = error.message));
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function target() {
  const started = Date.now();
  while (Date.now() - started < 60000) {
    if (exited) throw new Error(`the browser stopped before it opened its DevTools port (${exited})`);
    try {
      const port = fs.readFileSync(path.join(profile, "DevToolsActivePort"), "utf8").split("\n")[0].trim();
      const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      const page = pages.find((entry) => entry.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch {
      // no port file yet, or not listening yet
    }
    await sleep(250);
  }
  throw new Error(`the browser did not open its DevTools port in ${(Date.now() - started) / 1000} s`);
}

let code = 1;
try {
  const socket = new WebSocket(await target());
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  let id = 0;
  const waiting = new Map();
  const errors = [];
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id && waiting.has(message.id)) {
      waiting.get(message.id)(message);
      waiting.delete(message.id);
    } else if (message.method === "Runtime.exceptionThrown") {
      errors.push(message.params.exceptionDetails.exception?.description || message.params.exceptionDetails.text);
    } else if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error") {
      errors.push(message.params.args.map((arg) => arg.value ?? arg.description).join(" "));
    } else if (message.method === "Log.entryAdded" && message.params.entry.level === "error") {
      errors.push(`${message.params.entry.text} ${message.params.entry.url || ""}`);
    }
  };
  const send = (method, params = {}) =>
    new Promise((resolve) => {
      waiting.set(++id, resolve);
      socket.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expression) => (await send("Runtime.evaluate", { expression, returnByValue: true })).result?.result?.value;

  await send("Runtime.enable");
  await send("Log.enable");
  await send("Page.navigate", { url });
  if (click) {
    for (const started = Date.now(); Date.now() - started < 20000; await sleep(250)) {
      if (await evaluate(`!!document.querySelector(${JSON.stringify(click)})`)) break;
    }
    await evaluate(`document.querySelector(${JSON.stringify(click)})?.click()`);
  }
  // Until the selector matches and the element shows the text: the page
  // fills both once its scheduler (wasm) and data have loaded.
  let found = false;
  let text = "";
  for (const started = Date.now(); Date.now() - started < 20000; await sleep(250)) {
    found = await evaluate(`!!document.querySelector(${JSON.stringify(selector)})`);
    text = (await evaluate(`document.querySelector(${JSON.stringify(element)})?.textContent || ""`)) || "";
    if (found && text.includes(expected)) break;
  }
  if (found && text.includes(expected)) {
    console.log(`browser: ${url} shows ${selector}; ${element}: ${text.trim()}`);
    code = 0;
  } else {
    console.log(`browser: ${url}: ${found ? "" : `no ${selector}; `}${element} is "${text.trim()}", expected "${expected}"`);
    for (const error of errors) console.log(`page error: ${error}`);
    console.log((await evaluate("document.body.innerText"))?.slice(0, 1500));
  }
  socket.close();
} catch (error) {
  console.log(`browser: ${error.message}`);
} finally {
  browser.kill();
  await sleep(300);
  try {
    fs.rmSync(profile, { recursive: true, force: true, maxRetries: 3 });
  } catch {
    // the browser may still hold its profile (Windows); it is a temporary folder
  }
  process.exit(code);
}
