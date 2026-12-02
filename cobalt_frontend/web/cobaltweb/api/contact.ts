export const config = {
  runtime: "edge",
};

interface RateEntry {
  count: number;
  resetAt: number;
}

const WINDOW_MS = 60_000;
const MAX_REQUESTS = 5;
const ipBuckets = new Map<string, RateEntry>();

function getClientIp(req: Request): string {
  const fwd = req.headers.get("x-forwarded-for");
  if (fwd) return fwd.split(",")[0].trim();
  return req.headers.get("x-real-ip") ?? "anonymous";
}

function checkRateLimit(ip: string): {
  allowed: boolean;
  remaining: number;
  resetAt: number;
} {
  const now = Date.now();
  const entry = ipBuckets.get(ip);

  if (!entry || now >= entry.resetAt) {
    const fresh: RateEntry = { count: 1, resetAt: now + WINDOW_MS };
    ipBuckets.set(ip, fresh);
    return { allowed: true, remaining: MAX_REQUESTS - 1, resetAt: fresh.resetAt };
  }

  if (entry.count >= MAX_REQUESTS) {
    return { allowed: false, remaining: 0, resetAt: entry.resetAt };
  }

  entry.count += 1;
  return {
    allowed: true,
    remaining: Math.max(0, MAX_REQUESTS - entry.count),
    resetAt: entry.resetAt,
  };
}

export default async function handler(req: Request): Promise<Response> {
  if (req.method !== "POST") {
    return Response.json(
      { error: "Method not allowed" },
      { status: 405, headers: { Allow: "POST" } }
    );
  }

  const ip = getClientIp(req);
  const rate = checkRateLimit(ip);
  const rateHeaders = {
    "X-RateLimit-Limit": String(MAX_REQUESTS),
    "X-RateLimit-Remaining": String(rate.remaining),
    "X-RateLimit-Reset": String(Math.ceil(rate.resetAt / 1000)),
  };

  if (!rate.allowed) {
    const retryAfter = Math.max(
      1,
      Math.ceil((rate.resetAt - Date.now()) / 1000)
    );
    return Response.json(
      { error: "Too many requests. Please try again shortly." },
      {
        status: 429,
        headers: {
          ...rateHeaders,
          "Retry-After": String(retryAfter),
        },
      }
    );
  }

  let payload: { name?: string; email?: string; message?: string };
  try {
    payload = (await req.json()) as {
      name?: string;
      email?: string;
      message?: string;
    };
  } catch {
    return Response.json(
      { error: "Invalid JSON payload" },
      { status: 400, headers: rateHeaders }
    );
  }

  const name = payload.name?.trim() ?? "";
  const email = payload.email?.trim() ?? "";
  const message = payload.message?.trim() ?? "";

  if (!name || !email || !message) {
    return Response.json(
      { error: "Name, email, and message are required." },
      { status: 400, headers: rateHeaders }
    );
  }

  if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
    return Response.json(
      { error: "Please provide a valid email address." },
      { status: 400, headers: rateHeaders }
    );
  }

  // Optional webhook forwarding (e.g. Discord / Slack / Resend) via Vercel Env Var
  const runtimeProcess = (
    globalThis as { process?: { env?: Record<string, string | undefined> } }
  ).process;
  const webhookUrl = runtimeProcess?.env?.CONTACT_WEBHOOK_URL;

  if (webhookUrl) {
    try {
      await fetch(webhookUrl, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          content: `**New CobaltWeb Inquiry**\n**From:** ${name} (${email})\n**Message:** ${message}`,
        }),
      });
    } catch {
      // Non-fatal: still return accepted so mailto fallback isn't forced
    }
  }

  return Response.json(
    {
      ok: true,
      deliveredViaWebhook: Boolean(webhookUrl),
      message: "Inquiry validated at the edge.",
    },
    { status: 200, headers: rateHeaders }
  );
}
