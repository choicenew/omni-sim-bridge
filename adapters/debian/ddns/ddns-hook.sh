#!/usr/bin/env sh
# OmniSIM Bridge DDNS update hook template (env-var driven)
# Supported providers: cloudflare | alidns | dnspod
#
# Required common env vars:
#   DDNS_PROVIDER   - cloudflare | alidns | dnspod
#   DDNS_DOMAIN     - base domain (e.g. example.com)
#   DDNS_RECORD     - subdomain/record name (e.g. sim0.example.com)
#   DDNS_IP         - optional IPv4/IPv6 override (auto-detected if unset)
#
# Provider env vars:
#   cloudflare: CF_API_TOKEN, CF_ZONE_ID, CF_RECORD_ID
#   alidns:     ALIYUN_ACCESS_KEY_ID, ALIYUN_ACCESS_KEY_SECRET, ALIYUN_RECORD_ID
#   dnspod:     DNSPOD_TOKEN (format "ID,Token"), DNSPOD_RECORD_ID

set -eu

DDNS_PROVIDER="${DDNS_PROVIDER:-}"
DDNS_DOMAIN="${DDNS_DOMAIN:-}"
DDNS_RECORD="${DDNS_RECORD:-}"
DDNS_IP="${DDNS_IP:-}"

log() {
    printf '[omnisim-ddns] %s\n' "$*" >&2
}

if [ -z "$DDNS_PROVIDER" ] || [ -z "$DDNS_DOMAIN" ] || [ -z "$DDNS_RECORD" ]; then
    log "missing required env vars: DDNS_PROVIDER, DDNS_DOMAIN, DDNS_RECORD"
    exit 2
fi

if [ -z "$DDNS_IP" ]; then
    DDNS_IP="$(curl -fsS --max-time 5 https://api.ipify.org 2>/dev/null || true)"
fi

if [ -z "$DDNS_IP" ]; then
    log "unable to determine public IP; set DDNS_IP explicitly"
    exit 1
fi

update_cloudflare() {
    : "${CF_API_TOKEN:?CF_API_TOKEN is required}"
    : "${CF_ZONE_ID:?CF_ZONE_ID is required}"
    : "${CF_RECORD_ID:?CF_RECORD_ID is required}"

    curl -fsS -X PATCH \
        "https://api.cloudflare.com/client/v4/zones/${CF_ZONE_ID}/dns_records/${CF_RECORD_ID}" \
        -H "Authorization: Bearer ${CF_API_TOKEN}" \
        -H "Content-Type: application/json" \
        --data "{\"type\":\"A\",\"name\":\"${DDNS_RECORD}\",\"content\":\"${DDNS_IP}\",\"ttl\":120,\"proxied\":false}" \
        >/dev/null
    log "cloudflare updated ${DDNS_RECORD} -> ${DDNS_IP}"
}

update_alidns() {
    : "${ALIYUN_ACCESS_KEY_ID:?ALIYUN_ACCESS_KEY_ID is required}"
    : "${ALIYUN_ACCESS_KEY_SECRET:?ALIYUN_ACCESS_KEY_SECRET is required}"
    : "${ALIYUN_RECORD_ID:?ALIYUN_RECORD_ID is required}"

    # Integrate with aliyun-cli or signed POP API request on target host.
    log "alidns template ready for record_id=${ALIYUN_RECORD_ID} ${DDNS_RECORD} -> ${DDNS_IP}"
    log "hint: aliyun alidns UpdateDomainRecord --RecordId ${ALIYUN_RECORD_ID} --RR ${DDNS_RECORD%%.*} --Type A --Value ${DDNS_IP}"
}

update_dnspod() {
    : "${DNSPOD_TOKEN:?DNSPOD_TOKEN (id,token) is required}"
    : "${DNSPOD_RECORD_ID:?DNSPOD_RECORD_ID is required}"

    curl -fsS -X POST "https://dnsapi.cn/Record.Modify" \
        -d "login_token=${DNSPOD_TOKEN}" \
        -d "format=json" \
        -d "domain=${DDNS_DOMAIN}" \
        -d "record_id=${DNSPOD_RECORD_ID}" \
        -d "sub_domain=${DDNS_RECORD%%.*}" \
        -d "record_type=A" \
        -d "record_line=默认" \
        -d "value=${DDNS_IP}" \
        >/dev/null
    log "dnspod updated ${DDNS_RECORD} -> ${DDNS_IP}"
}

case "$DDNS_PROVIDER" in
    cloudflare) update_cloudflare ;;
    alidns)     update_alidns ;;
    dnspod)     update_dnspod ;;
    *)
        log "unsupported DDNS_PROVIDER: ${DDNS_PROVIDER}"
        exit 2
        ;;
esac
