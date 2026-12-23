// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:omnisim_bridge/models/omnisim_models.dart';
import 'package:omnisim_bridge/services/http_omnisim_platform.dart';

void main() {
  test('HttpOmniSimPlatform calls real daemon routes and parses JSON responses', () async {
    final recorded = <String>[];
    final bodies = <String, Map<String, Object?>>{};

    final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    server.listen((HttpRequest req) async {
      final key = '${req.method} ${req.uri.path}';
      recorded.add(key);

      final rawBody = await utf8.decoder.bind(req).join();
      if (rawBody.isNotEmpty) {
        final decoded = jsonDecode(rawBody);
        if (decoded is Map<Object?, Object?>) {
          bodies[key] = decoded.map((k, v) => MapEntry(k.toString(), v));
        }
      }

      req.response.headers.contentType = ContentType.json;
      switch (key) {
        case 'GET /healthz':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{
            'status': 'ok',
            'service': 'omnisim-daemon',
            'sip_enabled': true,
          }));
        case 'GET /v1/state':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{
            'sip_enabled': true,
            'sip_listen': '192.168.43.1:5060',
            'network_mode': 'hotspot',
            'hotspot_upstream': 'wifi_bridge',
          }));
        case 'POST /v1/pair/import':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{
            'status': 'paired',
            'device_id': 'pixel-9-holder',
          }));
        case 'GET /v1/notifications':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{
            'notifications': <Map<String, Object?>>[
              <String, Object?>{
                'id': 'n100',
                'package_name': 'com.tencent.mm',
                'app_label': 'WeChat',
                'title': 'Alice',
                'text': 'Ping',
                'source_device_id': 'pixel-9-holder',
                'can_reply': true,
                'reply_key': '0|com.tencent.mm|100|null|1000',
                'ts_ms': 1798000000000,
              },
            ],
          }));
        case 'POST /v1/notifications/reply':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{
            'status': 'routed',
            'source_device_id': 'pixel-9-holder',
          }));
        case 'POST /v1/network/mode':
        case 'POST /v1/sip/config':
        case 'POST /v1/hotspot/config':
        case 'POST /v1/vpn/config':
          req.response.statusCode = 200;
          req.response.write(jsonEncode(<String, Object?>{'status': 'ok'}));
        case 'POST /v1/calls/dial':
          req.response.statusCode = 404;
          req.response.write(jsonEncode(<String, Object?>{'error': 'not found'}));
        default:
          req.response.statusCode = 404;
          req.response.write(jsonEncode(<String, Object?>{'error': 'unknown route'}));
      }
      await req.response.close();
    });

    final client = HttpOmniSimPlatform(baseUrl: 'http://127.0.0.1:${server.port}');
    try {
      final health = await client.fetchHealth();
      expect(health['status'], 'ok');

      final state = await client.fetchState();
      expect(state['sip_listen'], '192.168.43.1:5060');

      const pairUri =
          'omnisim://pair?host=100.64.12.8&port=5060&code=123456&role=sim_holder&device_id=pixel-9-holder&pubkey_b64=abc&token=tok&expires_at_ms=1900000000000';
      final pairResp = await client.importPairingUri(pairUri);
      expect(pairResp['device_id'], 'pixel-9-holder');
      expect(bodies['POST /v1/pair/import']?['uri'], pairUri);

      final notifications = await client.fetchNotifications();
      expect(notifications, hasLength(1));
      expect(notifications.first.appLabel, 'WeChat');
      expect(notifications.first.canReply, isTrue);
      expect(notifications.first.sourceDeviceId, 'pixel-9-holder');

      final replyResp = await client.replyToNotification('n100', 'Pong', 'laptop-client');
      expect(replyResp['source_device_id'], 'pixel-9-holder');
      expect(bodies['POST /v1/notifications/reply']?['notification_id'], 'n100');
      expect(bodies['POST /v1/notifications/reply']?['text'], 'Pong');
      expect(bodies['POST /v1/notifications/reply']?['replier_device_id'], 'laptop-client');

      await client.setNetworkMode(NetworkMode.hotspotLan);
      expect(bodies['POST /v1/network/mode']?['mode'], 'hotspot');

      await client.setSipConfig(enabled: false, listen: '127.0.0.1:5060');
      expect(bodies['POST /v1/sip/config']?['enabled'], isFalse);
      expect(bodies['POST /v1/sip/config']?['listen'], '127.0.0.1:5060');

      await client.setHotspotUpstream(HotspotUpstream.wifiBridge, ssid: 'OmniSIM-AP');
      expect(bodies['POST /v1/hotspot/config']?['upstream'], 'wifi_bridge');
      expect(bodies['POST /v1/hotspot/config']?['ssid'], 'OmniSIM-AP');

      await client.setVpnConfig(
        enabled: true,
        backend: VpnBackendKind.v2rayXray,
        controllerUrl: 'http://127.0.0.1:2017',
      );
      expect(bodies['POST /v1/vpn/config']?['enabled'], isTrue);
      expect(bodies['POST /v1/vpn/config']?['backend'], 'v2ray_xray');
      expect(bodies['POST /v1/vpn/config']?['controller_url'], 'http://127.0.0.1:2017');

      final caps = await client.getCapabilities();
      expect(caps.supportsSip, isTrue);
      expect(caps.supportsVoWlan, isTrue);

      // Graceful 404 fallback on control-only daemon build.
      await client.dial(number: '1001', simSlot: 0, transport: TransportKind.vowlan);

      expect(recorded, containsAll(<String>[
        'GET /healthz',
        'GET /v1/state',
        'POST /v1/pair/import',
        'GET /v1/notifications',
        'POST /v1/notifications/reply',
        'POST /v1/network/mode',
        'POST /v1/sip/config',
        'POST /v1/hotspot/config',
        'POST /v1/vpn/config',
        'POST /v1/calls/dial',
      ]));
    } finally {
      client.dispose();
      await server.close(force: true);
    }
  });
}
