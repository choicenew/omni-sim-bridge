/**
 * OmniSIM Relay Worker (Cloudflare Workers)
 * Lightweight stateless signaling & PushKit/APNs wake endpoint.
 * Deploy with your own Cloudflare account, KV/Durable Objects, and APNs credentials.
 */
export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    if (url.pathname === "/healthz") {
      return Response.json({
        ok: true,
        service: "omnisim-relay-worker",
        version: env?.RELAY_VERSION ?? "0.1.0",
        transports: ["ble", "vowlan", "relay", "sip"],
      });
    }

    if (url.pathname === "/v1/push/register" && request.method === "POST") {
      const body = await request.json().catch(() => null);
      if (!body || !body.deviceId || !body.platform) {
        return Response.json({ error: "deviceId and platform are required" }, { status: 400 });
      }
      return Response.json({ ok: true, deviceId: body.deviceId, platform: body.platform });
    }

    if (url.pathname === "/v1/envelope" && request.method === "POST") {
      const envelope = await request.json().catch(() => null);
      if (!envelope || envelope.v !== 1 || !envelope.type || !envelope.transport) {
        return Response.json({ error: "invalid OmniSIM v1 envelope" }, { status: 400 });
      }
      return Response.json({ accepted: true, id: envelope.id ?? null, transport: envelope.transport });
    }

    return Response.json({ error: "not found" }, { status: 404 });
  },
};
