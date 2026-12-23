// OmniSIM Bridge Source-Available Noncommercial License.
// Copyright (c) 2026 choicenew. All rights reserved.

package app.tether.omnisim

/** Logical role of a device inside an OmniSIM Bridge pairing group. */
enum class DeviceRole(val wireValue: String) {
    SIM_HOLDER("sim_holder"),
    PRIMARY("primary"),
    CLIENT("client");

    fun asWire(): String = wireValue

    companion object {
        fun fromWire(value: String): DeviceRole =
            when (value.trim()) {
                "sim_holder" -> SIM_HOLDER
                "primary" -> PRIMARY
                "client" -> CLIENT
                else -> throw PairingException(PairingError.InvalidRole(value.trim()))
            }
    }
}

/** Errors produced when parsing or validating a pairing URI / bundle. */
sealed class PairingError(val message: String) {
    data object InvalidScheme : PairingError("pairing URI must start with omnisim://pair?")
    data class MissingField(val field: String) : PairingError("missing required pairing field: $field")
    data object InvalidPort : PairingError("pairing port must be between 1 and 65535")
    data object InvalidCode : PairingError("pairing code must be exactly 6 ASCII digits")
    data class InvalidRole(val role: String) : PairingError("invalid device role: $role")
}

/** Exception thrown when [PairingBundle.fromUri] or [DeviceRole.fromWire] fails validation. */
class PairingException(val error: PairingError) : IllegalArgumentException(error.message)

/**
 * Pairing bundle exchanged via QR code or copy-paste link (`omnisim://pair?...`).
 *
 * Matches `shared-core/crates/omnisim-core/src/pairing.rs` with zero external dependencies.
 */
data class PairingBundle(
    val host: String,
    val port: Int,
    val code: String,
    val role: DeviceRole,
    val deviceId: String,
    val pubkeyB64: String,
    val token: String,
    val expiresAtMs: Long,
    val sipListen: String? = null,
) {
    /** Returns true when the pairing bundle has expired at [nowMs]. */
    fun isExpired(nowMs: Long): Boolean = nowMs >= expiresAtMs

    /** Serializes this bundle into an `omnisim://pair?...` URI with percent-encoding. */
    fun toUri(): String {
        val parts = mutableListOf(
            "host=${percentEncode(host)}",
            "port=$port",
            "code=${percentEncode(code)}",
            "role=${role.asWire()}",
            "device_id=${percentEncode(deviceId)}",
            "pubkey_b64=${percentEncode(pubkeyB64)}",
            "token=${percentEncode(token)}",
            "expires_at_ms=$expiresAtMs",
        )
        if (!sipListen.isNullOrBlank()) {
            parts.add("sip_listen=${percentEncode(sipListen)}")
        }
        return PAIRING_PREFIX + parts.joinToString("&")
    }

    companion object {
        private const val PAIRING_PREFIX = "omnisim://pair?"
        private const val HEX = "0123456789ABCDEF"

        /** Parses and validates an `omnisim://pair?...` URI into a [PairingBundle]. */
        fun fromUri(uri: String): PairingBundle {
            val trimmed = uri.trim()
            if (!trimmed.startsWith(PAIRING_PREFIX)) {
                throw PairingException(PairingError.InvalidScheme)
            }
            val query = trimmed.removePrefix(PAIRING_PREFIX)

            val map = HashMap<String, String>()
            for (pair in query.split('&')) {
                if (pair.isEmpty()) continue
                val sep = pair.indexOf('=')
                if (sep >= 0) {
                    val key = percentDecode(pair.substring(0, sep))
                    val value = percentDecode(pair.substring(sep + 1))
                    map[key] = value
                }
            }

            fun getReq(key: String): String {
                val value = map[key]
                if (value.isNullOrEmpty()) {
                    throw PairingException(PairingError.MissingField(key))
                }
                return value
            }

            val host = getReq("host")
            val port = getReq("port").toIntOrNull()
                ?: throw PairingException(PairingError.InvalidPort)
            if (port !in 1..65535) {
                throw PairingException(PairingError.InvalidPort)
            }

            val code = getReq("code")
            if (!isValidCode(code)) {
                throw PairingException(PairingError.InvalidCode)
            }

            val role = DeviceRole.fromWire(getReq("role"))
            val deviceId = getReq("device_id")
            val pubkeyB64 = getReq("pubkey_b64")
            val token = getReq("token")
            val expiresAtMs = getReq("expires_at_ms").toLongOrNull()
                ?: throw PairingException(PairingError.MissingField("expires_at_ms"))
            if (expiresAtMs < 0L) {
                throw PairingException(PairingError.MissingField("expires_at_ms"))
            }

            val sipListen = map["sip_listen"]?.takeIf { it.isNotEmpty() }

            return PairingBundle(
                host = host,
                port = port,
                code = code,
                role = role,
                deviceId = deviceId,
                pubkeyB64 = pubkeyB64,
                token = token,
                expiresAtMs = expiresAtMs,
                sipListen = sipListen,
            )
        }

        private fun isValidCode(code: String): Boolean =
            code.length == 6 && code.all { it in '0'..'9' }

        private fun percentEncode(input: String): String {
            val bytes = input.toByteArray(Charsets.UTF_8)
            val sb = StringBuilder(bytes.size)
            for (raw in bytes) {
                val b = raw.toInt() and 0xFF
                val isUnreserved = (b in 'a'.code..'z'.code) ||
                    (b in 'A'.code..'Z'.code) ||
                    (b in '0'.code..'9'.code) ||
                    b == '-'.code || b == '.'.code || b == '_'.code || b == '~'.code
                if (isUnreserved) {
                    sb.append(b.toChar())
                } else {
                    sb.append('%')
                    sb.append(HEX[b ushr 4])
                    sb.append(HEX[b and 0x0F])
                }
            }
            return sb.toString()
        }

        private fun hexVal(c: Char): Int =
            when (c) {
                in '0'..'9' -> c - '0'
                in 'a'..'f' -> 10 + (c - 'a')
                in 'A'..'F' -> 10 + (c - 'A')
                else -> -1
            }

        private fun percentDecode(input: String): String {
            val out = java.io.ByteArrayOutputStream(input.length)
            var i = 0
            while (i < input.length) {
                val c = input[i]
                if (c == '%' && i + 2 < input.length) {
                    val hi = hexVal(input[i + 1])
                    val lo = hexVal(input[i + 2])
                    if (hi >= 0 && lo >= 0) {
                        out.write((hi shl 4) or lo)
                        i += 3
                        continue
                    }
                } else if (c == '+') {
                    out.write(' '.code)
                    i += 1
                    continue
                }
                out.write(c.toString().toByteArray(Charsets.UTF_8))
                i += 1
            }
            return out.toString(Charsets.UTF_8.name())
        }
    }
}

/** Permission rule: only a `PRIMARY` device may push Wi-Fi credentials to a `SIM_HOLDER`. */
fun canSyncWifi(sender: DeviceRole, target: DeviceRole): Boolean =
    sender == DeviceRole.PRIMARY && target == DeviceRole.SIM_HOLDER

/**
 * Permission rule: remote hotspot password updates are allowed only on a `SIM_HOLDER`
 * that advertises hotspot capability.
 */
fun canUpdateHotspotPassword(target: DeviceRole, hasHotspotCap: Boolean): Boolean =
    target == DeviceRole.SIM_HOLDER && hasHotspotCap
