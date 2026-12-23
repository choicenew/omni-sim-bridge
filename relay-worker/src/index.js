/**
 * OmniSIM Relay Worker (Cloudflare Workers)
 * Lightweight stateless signaling & PushKit/APNs wake endpoint.
 * source-available noncommercial, zero external runtime dependencies.
 * Deploy with your own Cloudflare account, KV/Durable Objects, and APNs credentials.
 */

const VALID_TRANSPORTS = new Set(["ble", "vowlan", "relay", "sip"]);
const PUSH_PREFIX = "push:";
const PIN_PREFIX = "pin:";

// In-memory fallback used when no KV binding is configured.
const memoryStore = new Map();

/**
 * Clears the in-memory fallback store (useful for tests).
 */
export function resetMemoryStore() {
  memoryStore.clear();
}

function getKv(env) {
  return env?.RELAY_KV ?? env?.OMNISIM_KV ?? null;
}

async function storeGet(env, key) {
  const kv = getKv(env);
  if (kv) {
    const raw = await kv.get(key);
    return raw ? JSON.parse(raw) : null;
  }
  const raw = memoryStore.get(key);
  return raw ? JSON.parse(raw) : null;
}

async function storePut(env, key, value) {
  const kv = getKv(env);
  const serialized = JSON.stringify(value);
  if (kv) {
    await kv.put(key, serialized);
    return "kv";
  }
  memoryStore.set(key, serialized);
  return "memory";
}

async function storeDelete(env, key) {
  const kv = getKv(env);
  if (kv) {
    const existing = await kv.get(key);
    if (!existing) return false;
    await kv.delete(key);
    return true;
  }
  return memoryStore.delete(key);
}

function isNonEmptyString(value) {
  return typeof value === "string" && value.trim().length > 0;
}

function maskToken(token) {
  if (!isNonEmptyString(token)) return null;
  if (token.length <= 8) return "***";
  return `${token.slice(0, 4)}...${token.slice(-4)}`;
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const { pathname } = url;
    const { method } = request;

    if (pathname === "/healthz" && method === "GET") {
      return Response.json({
        ok: true,
        service: "omnisim-relay-worker",
        version: env?.RELAY_VERSION ?? "0.1.0",
        transports: Array.from(VALID_TRANSPORTS),
        kvBound: Boolean(getKv(env)),
      });
    }

    if (pathname === "/v1/push/register" && method === "POST") {
      const body = await request.json().catch(() => null);
      if (!body || !isNonEmptyString(body.deviceId) || !isNonEmptyString(body.platform)) {
        return Response.json({ error: "deviceId and platform are required" }, { status: 400 });
      }
      const record = {
        deviceId: body.deviceId.trim(),
        platform: body.platform.trim().toLowerCase(),
        pushToken: isNonEmptyString(body.pushToken) ? body.pushToken.trim() : null,
        bundleId: isNonEmptyString(body.bundleId) ? body.bundleId.trim() : null,
        updatedAt: new Date().toISOString(),
      };
      const storage = await storePut(env, `${PUSH_PREFIX}${record.deviceId}`, record);
      return Response.json({
        ok: true,
        deviceId: record.deviceId,
        platform: record.platform,
        stored: Boolean(record.pushToken),
        storage,
      });
    }

    if (pathname === "/v1/call/pin" && method === "POST") {
      const body = await request.json().catch(() => null);
      if (!body || !isNonEmptyString(body.callId) || !VALID_TRANSPORTS.has(body.transport)) {
        return Response.json(
          { error: "callId and valid transport (ble|vowlan|relay|sip) are required" },
          { status: 400 },
        );
      }
      const callId = body.callId.trim();
      const existing = await storeGet(env, `${PIN_PREFIX}${callId}`);
      if (existing && existing.transport !== body.transport) {
        return Response.json(
          {
            error: "callId already pinned to a different transport",
            callId,
            pinnedTransport: existing.transport,
            requestedTransport: body.transport,
          },
          { status: 409 },
        );
      }
      const pin = existing ?? {
        callId,
        transport: body.transport,
        pinnedAt: new Date().toISOString(),
      };
      const storage = await storePut(env, `${PIN_PREFIX}${callId}`, pin);
      return Response.json({
        ok: true,
        callId: pin.callId,
        transport: pin.transport,
        pinnedTransport: pin.transport,
        storage,
      });
    }

    if (pathname.startsWith("/v1/call/pin/") && method === "DELETE") {
      const rawId = pathname.slice("/v1/call/pin/".length);
      let callId;
      try {
        callId = decodeURIComponent(rawId).trim();
      } catch {
        return Response.json({ error: "invalid callId encoding" }, { status: 400 });
      }
      if (!callId) {
        return Response.json({ error: "callId is required" }, { status: 400 });
      }
      const deleted = await storeDelete(env, `${PIN_PREFIX}${callId}`);
      if (!deleted) {
        return Response.json({ error: "call pin not found", callId }, { status: 404 });
      }
      return Response.json({ ok: true, callId, unpinned: true });
    }

    if (pathname === "/v1/envelope" && method === "POST") {
      const envelope = await request.json().catch(() => null);
      if (
        !envelope ||
        envelope.v !== 1 ||
        !isNonEmptyString(envelope.type) ||
        !VALID_TRANSPORTS.has(envelope.transport)
      ) {
        return Response.json({ error: "invalid OmniSIM v1 envelope" }, { status: 400 });
      }

      const callId = isNonEmptyString(envelope.callId) ? envelope.callId.trim() : null;
      if (callId) {
        const existing = await storeGet(env, `${PIN_PREFIX}${callId}`);
        if (existing && existing.transport !== envelope.transport) {
          return Response.json(
            {
              error: "transport mismatch for pinned callId",
              callId,
              pinnedTransport: existing.transport,
              requestedTransport: envelope.transport,
            },
            { status: 409 },
          );
        }
        if (!existing) {
          await storePut(env, `${PIN_PREFIX}${callId}`, {
            callId,
            transport: envelope.transport,
            pinnedAt: new Date().toISOString(),
          });
        }
      }

      return Response.json({
        accepted: true,
        id: envelope.id ?? null,
        callId,
        transport: envelope.transport,
        pinnedTransport: envelope.transport,
      });
    }

    if (pathname === "/v1/relay/push" && method === "POST") {
      const body = await request.json().catch(() => null);
      if (!body || !isNonEmptyString(body.deviceId)) {
        return Response.json({ error: "deviceId is required" }, { status: 400 });
      }
      const deviceId = body.deviceId.trim();
      const record = await storeGet(env, `${PUSH_PREFIX}${deviceId}`);
      if (!record) {
        return Response.json({ error: "device not registered", deviceId }, { status: 404 });
      }

      const wakeType = isNonEmptyString(body.type) ? body.type.trim() : "call.wake";
      const apnsConfigured = Boolean(env?.APNS_KEY_ID && env?.APNS_TEAM_ID);
      const isIos = record.platform === "ios";
      const apnsTopic = record.bundleId
        ? isIos
          ? `${record.bundleId}.voip`
          : record.bundleId
        : null;

      return Response.json({
        ok: true,
        deviceId: record.deviceId,
        platform: record.platform,
        hasPushToken: Boolean(record.pushToken),
        tokenPreview: maskToken(record.pushToken),
        apnsConfigured,
        wakePayload: {
          aps: {
            "content-available": 1,
          },
          omnisim: {
            v: 1,
            type: wakeType,
            callId: isNonEmptyString(body.callId) ? body.callId.trim() : null,
            timestamp: new Date().toISOString(),
          },
          headers: {
            "apns-push-type": isIos ? "voip" : "background",
            "apns-priority": "10",
            ...(apnsTopic ? { "apns-topic": apnsTopic } : {}),
          },
        },
      });
    }

    return Response.json({ error: "not found" }, { status: 404 });
  },
};
