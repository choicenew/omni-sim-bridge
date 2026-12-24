# syntax=docker/dockerfile:1
# OmniSIM Bridge Source-Available Noncommercial License
# Copyright (c) 2026 choicenew. All rights reserved.
# Noncommercial use only. Commercial rights reserved exclusively to choicenew.
# See LICENSE in the repository root for full terms.

FROM rust:1-slim-bookworm AS builder
WORKDIR /src

# Preserve relative path layout required by Cargo path dependencies.
COPY shared-core/ ./shared-core/
COPY adapters/debian/omnisim-daemon/ ./adapters/debian/omnisim-daemon/

WORKDIR /src/adapters/debian/omnisim-daemon
RUN cargo build --release --locked || cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 1000 --home-dir /data --shell /usr/sbin/nologin omnisim \
    && mkdir -p /data \
    && chown -R omnisim:omnisim /data

COPY --from=builder /src/adapters/debian/omnisim-daemon/target/release/omnisim-daemon /usr/local/bin/omnisim-daemon

ENV OMNISIM_MODE=vowlan \
    OMNISIM_SIP_ENABLED=true \
    OMNISIM_SIP_LISTEN=0.0.0.0:5060 \
    OMNISIM_API_LISTEN=0.0.0.0:8787 \
    OMNISIM_NETWORK_MODE=auto \
    OMNISIM_STATE_FILE=/data/state.json \
    OMNISIM_LPAC_BIN=lpac

USER omnisim
VOLUME ["/data"]
EXPOSE 8787/tcp 5060/udp

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8787/healthz || exit 1

ENTRYPOINT ["/bin/sh", "-c", "exec /usr/local/bin/omnisim-daemon --mode \"$OMNISIM_MODE\" --sip-enabled \"$OMNISIM_SIP_ENABLED\" --sip-listen \"$OMNISIM_SIP_LISTEN\" --api-listen \"$OMNISIM_API_LISTEN\" --network-mode \"$OMNISIM_NETWORK_MODE\" --state-file \"$OMNISIM_STATE_FILE\" --lpac-bin \"$OMNISIM_LPAC_BIN\""]
