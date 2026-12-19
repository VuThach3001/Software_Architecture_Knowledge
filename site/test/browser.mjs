// Opens a page in headless Chrome (or Edge) through the DevTools protocol and
// waits until a CSS selector matches, then checks the text of another one.
// Usage: node browser.mjs <chrome> <url> <selector> <element> <expected text> [<click>]
// With <click>, it first waits for that element and clicks it (a start
// button, say). Exits 1 with the page's errors and text when it does not
// appear in 20 s.
import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const [chrome, url, selector, element, expected, click] = process.argv.slice(2);
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "kb-chrome-"));
const port = 9300 + Math.floor(Math.random() * 500);
const browser = spawn(chrome, ["--headless=new", "--disable-gpu", "--no-sandbox", "--no-first-run", `--user-data-dir=${profile}`, `--remote-debugging-port=${port}`, "about:blank"], { stdio: "ignore" });
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function target() {
  for (let attempt = 0; attempt < 50; attempt++) {
    try {
      const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      const page = pages.find((entry) => entry.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch {
      // not listening yet
    }
    await sleep(200);
  }
  throw new Error("the browser did not start");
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
    for (let waited = 0; waited < 20000; waited += 250) {
      if (await evaluate(`!!document.querySelector(${JSON.stringify(click)})`)) break;
      await sleep(250);
    }
    await evaluate(`document.querySelector(${JSON.stringify(click)})?.click()`);
  }
  for (let waited = 0; waited < 20000; waited += 250) {
    if (await evaluate(`!!document.querySelector(${JSON.stringify(selector)})`)) break;
    await sleep(250);
  }
  const found = await evaluate(`!!document.querySelector(${JSON.stringify(selector)})`);
  const text = (await evaluate(`document.querySelector(${JSON.stringify(element)})?.textContent || ""`)) || "";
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
