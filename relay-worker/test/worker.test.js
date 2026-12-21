import { describe, it, beforeEach } from "node:test";
import assert from "node:assert/strict";
import worker, { resetMemoryStore } from "../src/index.js";

function createMockKv() {
  const map = new Map();
  return {
    async get(key) {
      return map.has(key) ? map.get(key) : null;
    },
    async put(key, value) {
      map.set(key, value);
    },
    async delete(key) {
      map.delete(key);
    },
  };
}

function makeRequest(path, options = {}) {
  const url = `https://relay.omnisim.test${path}`;
  return new Request(url, {
    ...options,
    headers: {
      "content-type": "application/json",
      ...(options.headers ?? {}),
    },
  });
}

describe("omnisim-relay-worker", () => {
  beforeEach(() => {
    resetMemoryStore();
  });

  it("GET /healthz returns service metadata and transports", async () => {
    const res = await worker.fetch(makeRequest("/healthz"), { RELAY_VERSION: "0.2.0" });
    assert.equal(res.status, 200);
    const data = await res.json();
    assert.equal(data.ok, true);
    assert.equal(data.service, "omnisim-relay-worker");
    assert.equal(data.version, "0.2.0");
    assert.deepEqual(data.transports, ["ble", "vowlan", "relay", "sip"]);
    assert.equal(data.kvBound, false);
  });

  it("POST /v1/push/register stores token in memory fallback", async () => {
    const res = await worker.fetch(
      makeRequest("/v1/push/register", {
        method: "POST",
        body: JSON.stringify({
          deviceId: "dev-ios-1",
          platform: "ios",
          pushToken: "abcdef1234567890",
          bundleId: "com.omnisim.app",
        }),
      }),
      {},
    );
    assert.equal(res.status, 200);
    const data = await res.json();
    assert.equal(data.ok, true);
    assert.equal(data.deviceId, "dev-ios-1");
    assert.equal(data.platform, "ios");
    assert.equal(data.stored, true);
    assert.equal(data.storage, "memory");
  });

  it("POST /v1/push/register stores token in KV when bound", async () => {
    const kv = createMockKv();
    const res = await worker.fetch(
      makeRequest("/v1/push/register", {
        method: "POST",
        body: JSON.stringify({
          deviceId: "dev-kv-1",
          platform: "ios",
          pushToken: "kvtoken1234567890",
        }),
      }),
      { RELAY_KV: kv },
    );
    assert.equal(res.status, 200);
    const data = await res.json();
    assert.equal(data.storage, "kv");
    const raw = await kv.get("push:dev-kv-1");
    assert.ok(raw);
    assert.equal(JSON.parse(raw).pushToken, "kvtoken1234567890");
  });

  it("POST /v1/push/register returns 400 on missing fields", async () => {
    const res = await worker.fetch(
      makeRequest("/v1/push/register", {
        method: "POST",
        body: JSON.stringify({ deviceId: "only-id" }),
      }),
      {},
    );
    assert.equal(res.status, 400);
  });

  it("POST /v1/call/pin pins callId and rejects transport conflicts", async () => {
    const pinRes = await worker.fetch(
      makeRequest("/v1/call/pin", {
        method: "POST",
        body: JSON.stringify({ callId: "call-100", transport: "vowlan" }),
      }),
      {},
    );
    assert.equal(pinRes.status, 200);
    const pinData = await pinRes.json();
    assert.equal(pinData.pinnedTransport, "vowlan");

    const conflictRes = await worker.fetch(
      makeRequest("/v1/call/pin", {
        method: "POST",
        body: JSON.stringify({ callId: "call-100", transport: "ble" }),
      }),
      {},
    );
    assert.equal(conflictRes.status, 409);
    const conflictData = await conflictRes.json();
    assert.equal(conflictData.pinnedTransport, "vowlan");
  });

  it("POST /v1/call/pin returns 400 on invalid transport", async () => {
    const res = await worker.fetch(
      makeRequest("/v1/call/pin", {
        method: "POST",
        body: JSON.stringify({ callId: "call-bad", transport: "carrier-pigeon" }),
      }),
      {},
    );
    assert.equal(res.status, 400);
  });

  it("DELETE /v1/call/pin/:callId unpins existing call and returns 404 when absent", async () => {
    await worker.fetch(
      makeRequest("/v1/call/pin", {
        method: "POST",
        body: JSON.stringify({ callId: "call-del", transport: "sip" }),
      }),
      {},
    );

    const delRes = await worker.fetch(
      makeRequest("/v1/call/pin/call-del", { method: "DELETE" }),
      {},
    );
    assert.equal(delRes.status, 200);
    const delData = await delRes.json();
    assert.equal(delData.unpinned, true);

    const missingRes = await worker.fetch(
      makeRequest("/v1/call/pin/call-del", { method: "DELETE" }),
      {},
    );
    assert.equal(missingRes.status, 404);
  });

  it("POST /v1/envelope validates v1 envelope and enforces callId transport pinning", async () => {
    const okRes = await worker.fetch(
      makeRequest("/v1/envelope", {
        method: "POST",
        body: JSON.stringify({
          v: 1,
          id: "env-1",
          callId: "call-200",
          type: "call.invite",
          transport: "relay",
        }),
      }),
      {},
    );
    assert.equal(okRes.status, 200);
    const okData = await okRes.json();
    assert.equal(okData.accepted, true);
    assert.equal(okData.pinnedTransport, "relay");

    const mismatchRes = await worker.fetch(
      makeRequest("/v1/envelope", {
        method: "POST",
        body: JSON.stringify({
          v: 1,
          id: "env-2",
          callId: "call-200",
          type: "call.ack",
          transport: "sip",
        }),
      }),
      {},
    );
    assert.equal(mismatchRes.status, 409);

    const invalidRes = await worker.fetch(
      makeRequest("/v1/envelope", {
        method: "POST",
        body: JSON.stringify({ v: 2, type: "call.invite", transport: "relay" }),
      }),
      {},
    );
    assert.equal(invalidRes.status, 400);
  });

  it("POST /v1/relay/push prepares PushKit/APNs wake payload without leaking secrets", async () => {
    const secretKey = "SUPER_SECRET_APNS_PRIVATE_KEY";
    const env = {
      APNS_KEY_ID: "KEY123",
      APNS_TEAM_ID: "TEAM456",
      APNS_PRIVATE_KEY: secretKey,
    };

    await worker.fetch(
      makeRequest("/v1/push/register", {
        method: "POST",
        body: JSON.stringify({
          deviceId: "dev-wake-1",
          platform: "ios",
          pushToken: "11223344556677889900",
          bundleId: "com.omnisim.client",
        }),
      }),
      env,
    );

    const res = await worker.fetch(
      makeRequest("/v1/relay/push", {
        method: "POST",
        body: JSON.stringify({
          deviceId: "dev-wake-1",
          callId: "call-wake-1",
          type: "call.incoming",
        }),
      }),
      env,
    );
    assert.equal(res.status, 200);
    const rawText = await res.text();
    assert.ok(!rawText.includes(secretKey), "must not leak private key");
    assert.ok(!rawText.includes("11223344556677889900"), "must not leak full push token");

    const data = JSON.parse(rawText);
    assert.equal(data.ok, true);
    assert.equal(data.apnsConfigured, true);
    assert.equal(data.hasPushToken, true);
    assert.equal(data.tokenPreview, "1122...9900");
    assert.equal(data.wakePayload.headers["apns-push-type"], "voip");
    assert.equal(data.wakePayload.headers["apns-topic"], "com.omnisim.client.voip");
    assert.equal(data.wakePayload.omnisim.callId, "call-wake-1");
  });

  it("POST /v1/relay/push returns 404 for unregistered device and 400 on missing deviceId", async () => {
    const missingRes = await worker.fetch(
      makeRequest("/v1/relay/push", {
        method: "POST",
        body: JSON.stringify({ deviceId: "unknown" }),
      }),
      {},
    );
    assert.equal(missingRes.status, 404);

    const badRes = await worker.fetch(
      makeRequest("/v1/relay/push", {
        method: "POST",
        body: JSON.stringify({}),
      }),
      {},
    );
    assert.equal(badRes.status, 400);
  });

  it("returns 404 for unknown routes", async () => {
    const res = await worker.fetch(makeRequest("/does-not-exist"), {});
    assert.equal(res.status, 404);
  });
});
