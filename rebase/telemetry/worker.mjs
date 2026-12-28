// The server between ReDSF and Discord (Cloudflare Workers). It takes what engine/src/telemetry.rs sends, checks it, and writes one message into a closed channel.
// It keeps nothing. The address of a sender is only used to count how often it asks (Cloudflare's rate limiting) and never goes to Discord.
// Bindings: WEBHOOK (secret: the address of Discord's webhook), EACH and ALL (rate limits: one sender, everybody together).
const MOST = 400_000; // bytes; the program sends at most about 180 000 of a log, and signs may take more in JSON
const VERSION = /^\d+\.\d+\.\d+[\w.-]{0,20}$/, SIZE = /^\d{2,5}x\d{2,5}$/;

const say = (status, text) => new Response(text, { status });
/** One short line without anything that Discord would read as a sign of its own */
const line = (s, most = 120) => typeof s === "string" ? s.replace(/[\p{C}`*_~|<>@\\\[\]#]/gu, " ").replace(/\s+/g, " ").trim().slice(0, most) : "";
const number = (n, most) => Number.isFinite(n) && n >= 0 && n <= most ? Math.round(n) : null;

/** The body of the request, or null when it is longer than allowed, whatever its header says */
async function read(request) {
  if (Number(request.headers.get("content-length")) > MOST || !request.body) return null;
  const parts = []; let size = 0;
  for await (const p of request.body) { size += p.length; if (size > MOST) return null; parts.push(p); }
  return new Blob(parts).text();
}

/** What is written on Discord: the text and, for a crash, the log. null: not from ReDSF */
export function message(m) {
  if (!m || typeof m !== "object" || typeof m.version !== "string" || !VERSION.test(m.version)) return null;
  const from = `ReDSF ${m.version}, ${line(m.system)}`;
  if (m.kind === "numbers") {
    const minutes = number(m.minutes, 100_000), fps = number(m.fps, 10_000);
    if (minutes === null || fps === null || typeof m.size !== "string" || !SIZE.test(m.size)) return null;
    return { text: `**Drive** ${from}\n${line(m.card, 200)}\n${line(m.look)}, ${m.size}, ${fps} fps, ${minutes} min` };
  }
  if (m.kind === "crash") {
    if (typeof m.log !== "string" || !m.log.trim()) return null;
    const why = m.log.split("\n").findLast(l => /PANIC: |CRASH: |HANG: |ended with a mistake: /.test(l)) ?? "";
    return { text: `**Crash** ${from}\n${line(why, 400)}`, log: m.log };
  }
  return null;
}

export default {
  async fetch(request, env) {
    if (request.method !== "POST") return say(405, "Only for ReDSF");
    const who = request.headers.get("cf-connecting-ip") ?? "";
    if (!(await env.EACH.limit({ key: who })).success || !(await env.ALL.limit({ key: "all" })).success) return say(429, "Too often");
    const text = await read(request); if (text === null) return say(413, "Too long");
    let m; try { m = message(JSON.parse(text)); } catch { m = null; }
    if (!m) return say(400, "Not understood");
    const form = new FormData(); form.append("payload_json", JSON.stringify({ content: m.text, allowed_mentions: { parse: [] } }));
    if (m.log) form.append("files[0]", new Blob([m.log], { type: "text/plain" }), "crash.txt");
    const r = await fetch(env.WEBHOOK, { method: "POST", body: form });
    return r.ok ? say(200, "Thank you") : say(502, "Discord did not take it"); // never its answer: it may name the webhook
  },
};
