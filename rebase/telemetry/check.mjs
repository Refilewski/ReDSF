// Tries worker.mjs without Cloudflare and Discord: node rebase/telemetry/check.mjs
import assert from "node:assert/strict"; import worker from "./worker.mjs";

const sent = []; let discord = 200; globalThis.fetch = async (to, o) => { sent.push({ to, form: o.body }); return new Response("secret answer", { status: discord }); };
const limit = ok => ({ limit: async () => ({ success: ok }) }); const env = { WEBHOOK: "https://discord.invalid/hook", EACH: limit(true), ALL: limit(true) };
const ask = async (body, e = env, method = "POST") => { const r = await worker.fetch(new Request("https://x.invalid/", { method, body: method === "POST" ? (typeof body === "string" ? body : JSON.stringify(body)) : undefined, headers: { "cf-connecting-ip": "203.0.113.9" } }), e); return [r.status, await r.text()]; };
const numbers = { kind: "numbers", version: "0.1.3", system: "windows x86_64", card: "Card @everyone `x`", look: "Modern, High", size: "1920x1080", minutes: 12, fps: 99.6 }, crash = { kind: "crash", version: "0.1.3", system: "linux aarch64", log: "1.0  start\n2.0  PANIC: at src/main.rs\n  a\n" };

assert.deepEqual(await ask(numbers), [200, "Thank you"]); let m = JSON.parse(sent[0].form.get("payload_json"));
assert.equal(m.content, "**Drive** ReDSF 0.1.3, windows x86 64\nCard everyone x\nModern, High, 1920x1080, 100 fps, 12 min"); assert.deepEqual(m.allowed_mentions, { parse: [] }); assert.equal(sent[0].to, env.WEBHOOK);
assert.equal((await ask(crash))[0], 200); m = JSON.parse(sent[1].form.get("payload_json")); assert.match(m.content, /PANIC: at src\/main\.rs/); assert.equal(await sent[1].form.get("files[0]").text(), crash.log);
for (const s of sent) assert(!JSON.stringify([...s.form]).includes("203.0.113.9"));
const n = sent.length;
for (const bad of [" ", "no json", "null", "[]", { ...numbers, version: "x" }, { ...numbers, fps: "9" }, { ...numbers, size: "@here" }, { ...crash, log: "" }, { ...crash, kind: "else" }]) assert.equal((await ask(bad))[0], 400, JSON.stringify(bad));
assert.equal((await ask({ ...crash, log: "x".repeat(500_000) }))[0], 413); assert.equal((await ask(null, env, "GET"))[0], 405);
assert.equal((await ask(numbers, { ...env, EACH: limit(false) }))[0], 429); assert.equal((await ask(numbers, { ...env, ALL: limit(false) }))[0], 429); assert.equal(sent.length, n);
discord = 404; const r = await ask(numbers); assert.equal(r[0], 502); assert(!r[1].includes("secret"));
console.log("OK");
