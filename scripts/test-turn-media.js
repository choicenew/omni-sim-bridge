// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.
//
// Zero-dependency STUN Binding probe verifying a coturn / STUN relay responds.
// Usage: node scripts/test-turn-media.js [host] [port]

import dgram from "node:dgram";
import crypto from "node:crypto";

const host = process.argv[2] || "127.0.0.1";
const port = Number(process.argv[3] || 3478);

// RFC 5389 STUN Binding Request (20 bytes)
function buildBindingRequest(txId) {
  const buf = Buffer.alloc(20);
  buf.writeUInt16BE(0x0001, 0); // Binding Request
  buf.writeUInt16BE(0x0000, 2); // Message Length
  buf.writeUInt32BE(0x2112a442, 4); // Magic Cookie
  txId.copy(buf, 8);
  return buf;
}

const txId = crypto.randomBytes(12);
const socket = dgram.createSocket("udp4");
const timer = setTimeout(() => {
  socket.close();
  console.error(`TIMEOUT: no STUN Binding Response from ${host}:${port}`);
  process.exit(1);
}, 3000);

socket.on("message", (msg) => {
  clearTimeout(timer);
  socket.close();
  if (msg.length >= 20 && msg.readUInt16BE(0) === 0x0101 && msg.subarray(8, 20).equals(txId)) {
    console.log(`OK: STUN Binding Response received from ${host}:${port} (${msg.length} bytes)`);
    process.exit(0);
  }
  console.error(`ERROR: unexpected packet from ${host}:${port} (${msg.length} bytes)`);
  process.exit(1);
});

socket.on("error", (err) => {
  clearTimeout(timer);
  socket.close();
  console.error(`ERROR: ${err.message}`);
  process.exit(1);
});

socket.send(buildBindingRequest(txId), port, host);
