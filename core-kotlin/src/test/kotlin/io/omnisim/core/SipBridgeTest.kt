/*
 * OmniSIM Bridge Source-Available Noncommercial License
 *
 * Copyright (c) 2026 OmniSIM Bridge Contributors
 */
package io.omnisim.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class SipBridgeTest {
    private val bridge = SipBridge(domain = "omnisim.local", localUser = "sim0")

    @Test
    fun generatesSdpOfferAndAnswerWithPcmuAndOpus() {
        val offer = bridge.generateSdpOffer(sessionIp = "10.0.0.5", rtpPort = 40000)
        assertTrue(offer.contains("m=audio 40000 RTP/AVP 0 111"))
        assertTrue(offer.contains("a=rtpmap:0 PCMU/8000"))
        assertTrue(offer.contains("a=rtpmap:111 opus/48000/2"))
        assertTrue(offer.contains("c=IN IP4 10.0.0.5"))

        val answer = bridge.generateSdpAnswer(
            sessionIp = "10.0.0.6",
            rtpPort = 40002,
            selectedCodec = AudioCodec.OPUS_16K
        )
        assertTrue(answer.contains("m=audio 40002 RTP/AVP 111"))
        assertTrue(answer.contains("a=rtpmap:111 opus/48000/2"))
    }

    @Test
    fun formatsAndParsesInvite200OkByeCancelRegisterInfoMessage() {
        val registerEnv = Envelope(
            id = "e-reg",
            type = "sip.register",
            ts = 10L,
            transport = TransportKind.SIP,
            payload = mapOf("expires" to "1800")
        )
        val regMsg = assertNotNull(bridge.toSip(registerEnv))
        val regParsed = SipMessage.parse(regMsg.format())
        assertEquals("REGISTER", regParsed.method)
        assertEquals("1800", regParsed.headers["Expires"])
        assertEquals("sip.register", assertNotNull(bridge.fromSip(regParsed, 11L)).type)

        val dialEnv = Envelope(
            id = "e-dial",
            type = "call.dial",
            ts = 20L,
            transport = TransportKind.SIP,
            callId = "call-100",
            generation = 1,
            simSlot = 1,
            payload = mapOf("number" to "+15550100", "ip" to "192.168.1.2", "rtpPort" to "5004")
        )
        val inviteMsg = assertNotNull(bridge.toSip(dialEnv))
        val inviteParsed = SipMessage.parse(inviteMsg.format())
        assertEquals("INVITE", inviteParsed.method)
        assertTrue(inviteParsed.body.contains("m=audio 5004 RTP/AVP 0 111"))
        val incomingEnv = assertNotNull(bridge.fromSip(inviteParsed, 21L))
        assertEquals("call.incoming", incomingEnv.type)
        assertEquals("call-100", incomingEnv.callId)
        assertEquals(1, incomingEnv.simSlot)

        val okEnv = Envelope(
            id = "e-ok",
            type = "call.accept",
            ts = 30L,
            transport = TransportKind.SIP,
            callId = "call-100",
            generation = 1,
            simSlot = 1,
            payload = mapOf("ip" to "192.168.1.3", "rtpPort" to "5006")
        )
        val okMsg = assertNotNull(bridge.toSip(okEnv))
        assertEquals(200, okMsg.statusCode)
        val okParsed = SipMessage.parse(okMsg.format())
        assertEquals(200, okParsed.statusCode)
        assertEquals("OK", okParsed.reasonPhrase)
        assertEquals("call.accepted", assertNotNull(bridge.fromSip(okParsed, 31L)).type)

        val dtmfEnv = Envelope(
            id = "e-dtmf",
            type = "call.dtmf",
            ts = 40L,
            transport = TransportKind.SIP,
            callId = "call-100",
            generation = 1,
            payload = mapOf("digit" to "5")
        )
        val infoMsg = assertNotNull(bridge.toSip(dtmfEnv))
        val infoParsed = SipMessage.parse(infoMsg.format())
        assertEquals("INFO", infoParsed.method)
        val infoFromSip = assertNotNull(bridge.fromSip(infoParsed, 41L))
        assertEquals("call.dtmf", infoFromSip.type)
        assertEquals("5", infoFromSip.payload["digit"])

        val cancelEnv = Envelope(
            id = "e-cancel",
            type = "call.cancel",
            ts = 50L,
            transport = TransportKind.SIP,
            callId = "call-100"
        )
        val cancelMsg = assertNotNull(bridge.toSip(cancelEnv))
        assertEquals("CANCEL", SipMessage.parse(cancelMsg.format()).method)

        val byeEnv = Envelope(
            id = "e-bye",
            type = "call.hangup",
            ts = 60L,
            transport = TransportKind.SIP,
            callId = "call-100"
        )
        val byeMsg = assertNotNull(bridge.toSip(byeEnv))
        assertEquals("call.hangup", assertNotNull(bridge.fromSip(SipMessage.parse(byeMsg.format()), 61L)).type)

        val smsEnv = Envelope(
            id = "e-sms",
            type = "sms.send",
            ts = 70L,
            transport = TransportKind.SIP,
            payload = mapOf("number" to "+15550199", "body" to "hi there")
        )
        val msgSip = assertNotNull(bridge.toSip(smsEnv))
        val msgParsed = SipMessage.parse(msgSip.format())
        val smsIncoming = assertNotNull(bridge.fromSip(msgParsed, 71L))
        assertEquals("sms.incoming", smsIncoming.type)
        assertEquals("hi there", smsIncoming.payload["body"])
    }
}
