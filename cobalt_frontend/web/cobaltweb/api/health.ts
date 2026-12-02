export const config = {
  runtime: "edge",
};

const UPSTREAM_NODES = [
  { id: "cobalt-ai-rust", region: "local-edge", weight: 70 },
  { id: "kimi-adapter", region: "global-anycast", weight: 15 },
  { id: "qwen-adapter", region: "global-anycast", weight: 15 },
];

export default async function handler(req: Request): Promise<Response> {
  const region = req.headers.get("x-vercel-id")?.split("::")[0] ?? "edge";
  const pick = UPSTREAM_NODES[Math.floor(Math.random() * UPSTREAM_NODES.length)];

  return Response.json(
    {
      status: "healthy",
      runtime: "vercel-edge",
      edgeRegion: region,
      routedUpstream: pick.id,
      timestamp: new Date().toISOString(),
    },
    {
      status: 200,
      headers: {
        "Cache-Control": "no-store",
        "X-Cobalt-Edge-Region": region,
        "X-Cobalt-Load-Balancer": pick.id,
      },
    }
  );
}
