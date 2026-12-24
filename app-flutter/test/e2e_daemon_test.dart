// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:omnisim_bridge/models/omnisim_models.dart';
import 'package:omnisim_bridge/services/http_omnisim_platform.dart';

/// Cross-process end-to-end test:
/// - Secondary / SIM Holder (`sim_holder`): real compiled Rust `omnisim-daemon` binary
/// - Primary / Client (`primary`): real Flutter `HttpOmniSimPlatform`
/// Runs over real loopback TCP HTTP + UDP SIP sockets when the release binary exists.
void main() {
  final daemonBin = File(
    '${Directory.current.path}/../adapters/debian/omnisim-daemon/target/release/omnisim-daemon',
  );

  test(
    'primary Flutter client talks end-to-end to real Rust omnisim-daemon binary',
    () async {
      final tempDir = await Directory.systemTemp.createTemp('omnisim-e2e-');
      final stateFile = '${tempDir.path}/state.json';

      // Pick free ephemeral TCP and UDP ports.
      final probeTcp = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
      final apiPort = probeTcp.port;
      await probeTcp.close();

      final probeUdp = await RawDatagramSocket.bind(InternetAddress.loopbackIPv4, 0);
      final sipPort = probeUdp.port;
      probeUdp.close();

      final proc = await Process.start(daemonBin.path, [
        '--api-listen',
        '127.0.0.1:$apiPort',
        '--sip-listen',
        '127.0.0.1:$sipPort',
        '--state-file',
        stateFile,
      ]);

      final client = HttpOmniSimPlatform(baseUrl: 'http://127.0.0.1:$apiPort');

      try {
        // Wait until live HTTP API is ready.
        var ready = false;
        for (var i = 0; i < 40; i++) {
          try {
            final h = await client.fetchHealth();
            if (h['status'] == 'ok') {
              ready = true;
              break;
            }
          } catch (_) {
            await Future<void>.delayed(const Duration(milliseconds: 100));
          }
        }
        expect(ready, isTrue, reason: 'omnisim-daemon did not become healthy');

        // 1. Pair primary client with SIM holder via omnisim://pair URI.
        const pairUri =
            'omnisim://pair?host=192.168.1.20&port=8443&code=654321'
            '&role=primary&device_id=flutter-primary&pubkey_b64=QUJD'
            '&token=secret-tok&expires_at_ms=9999999999999';
        final pairRes = await client.importPairingUri(pairUri);
        expect(pairRes['paired'], isTrue);

        // 2. Switch network mode & hotspot upstream.
        await client.setNetworkMode(NetworkMode.wifiOnly);
        await client.setHotspotUpstream(HotspotUpstream.wifiBridge);

        final state = await client.fetchState();
        expect(state['network_mode'], equals('wifi'));
        expect(state['hotspot_upstream'], equals('wifi_bridge'));
        // Secret token must never leak in /v1/state.
        expect(jsonEncode(state).contains('secret-tok'), isFalse);

        // 3. Real notification ingest (simulating Android holder) -> Flutter fetch -> quick reply.
        final http = HttpClient();
        final req = await http.postUrl(
          Uri.parse('http://127.0.0.1:$apiPort/v1/notifications/ingest'),
        );
        req.headers.contentType = ContentType.json;
        final payloadBytes = utf8.encode(
          jsonEncode({
            'id': 'notif-e2e-1',
            'package_name': 'com.tencent.mm',
            'app_label': 'WeChat',
            'title': 'Bob',
            'text': 'OTP 778899',
            'source_device_id': 'sim-holder-1',
            'can_reply': true,
            'reply_key': 'rk-e2e-1',
          }),
        );
        req.contentLength = payloadBytes.length;
        req.add(payloadBytes);
        final resp = await req.close();
        expect(resp.statusCode, equals(200));
        await resp.drain<void>();
        http.close();

        final notifs = await client.fetchNotifications();
        expect(notifs.any((n) => n.id == 'notif-e2e-1'), isTrue);

        final replyRes = await client.replyToNotification(
          'notif-e2e-1',
          'Got it!',
          'flutter-primary',
        );
        expect(replyRes['routed'], isTrue);
        expect(replyRes['source_device_id'], equals('sim-holder-1'));

        // 4. Real UDP SIP REGISTER against live daemon SIP port.
        final udp = await RawDatagramSocket.bind(InternetAddress.loopbackIPv4, 0);
        final registerMsg =
            'REGISTER sip:sim0@home.local SIP/2.0\r\n'
            'Via: SIP/2.0/UDP 127.0.0.1:${udp.port}\r\n'
            'From: <sip:flutter@home.local>\r\n'
            'To: <sip:sim0@home.local>\r\n'
            'Call-ID: e2e-reg-1\r\n'
            'CSeq: 1 REGISTER\r\n'
            'Contact: <sip:flutter@127.0.0.1:${udp.port}>\r\n'
            'Expires: 120\r\n\r\n';
        Datagram? packet;
        final done = udp.listen((e) {
          if (e == RawSocketEvent.read) {
            packet = udp.receive();
          }
        });
        udp.send(utf8.encode(registerMsg), InternetAddress.loopbackIPv4, sipPort);
        for (var i = 0; i < 40 && packet == null; i++) {
          await Future<void>.delayed(const Duration(milliseconds: 50));
        }
        await done.cancel();
        expect(packet, isNotNull);
        expect(utf8.decode(packet!.data).startsWith('SIP/2.0 200 OK'), isTrue);
        udp.close();
      } finally {
        client.dispose();
        proc.kill();
        await proc.exitCode;
        await tempDir.delete(recursive: true);
      }
    },
    skip: !daemonBin.existsSync()
        ? 'omnisim-daemon release binary not built yet'
        : false,
  );
}
