// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:omnisim_bridge/main.dart';
import 'package:omnisim_bridge/models/omnisim_models.dart';
import 'package:omnisim_bridge/services/omnisim_platform.dart';
import 'package:omnisim_bridge/services/rust_core_bridge.dart';

class _SpyOmniSimPlatform extends MockOmniSimPlatform {
  final List<String> dialedNumbers = <String>[];
  final List<TransportKind> switchedTransports = <TransportKind>[];
  final List<String> sentSms = <String>[];

  @override
  Future<void> dial({
    required String number,
    required int simSlot,
    required TransportKind transport,
  }) async {
    dialedNumbers.add('$number@$simSlot:${transport.wireValue}');
    await super.dial(number: number, simSlot: simSlot, transport: transport);
  }

  @override
  Future<void> setTransport({required TransportKind transport}) async {
    switchedTransports.add(transport);
    await super.setTransport(transport: transport);
  }

  @override
  Future<void> sendSms({
    required String to,
    required String body,
    required int simSlot,
    required TransportKind transport,
  }) async {
    sentSms.add('$to:$body');
    await super.sendSms(
      to: to,
      body: body,
      simSlot: simSlot,
      transport: transport,
    );
  }
}

void main() {
  testWidgets('OmniSIM Bridge renders, dials via platform, and switches tabs',
      (WidgetTester tester) async {
    final spy = _SpyOmniSimPlatform();
    await tester.pumpWidget(OmniSimApp(platform: spy));

    // Initial Keypad tab renders
    expect(find.text('OmniSIM Bridge'), findsOneWidget);
    expect(find.text('SIM 1'), findsOneWidget);
    expect(find.text('SIM 2'), findsOneWidget);
    expect(find.text('Call'), findsOneWidget);

    // Switch transport to VoWLAN and dial "123"
    await tester.tap(find.text('VoWLAN'));
    await tester.pumpAndSettle();
    expect(spy.switchedTransports, contains(TransportKind.vowlan));

    await tester.tap(find.text('1'));
    await tester.tap(find.text('2'));
    await tester.tap(find.text('3'));
    await tester.tap(find.text('Call'));
    await tester.pumpAndSettle();
    expect(spy.dialedNumbers, contains('123@0:vowlan'));

    // Switch to Messages tab and verify OTP chips + multi-node dedup badge
    await tester.tap(find.text('Messages'));
    await tester.pumpAndSettle();
    expect(find.text('Copy OTP: 482910'), findsOneWidget);
    expect(find.text('Copy OTP: 739204'), findsOneWidget);
    expect(find.text('Deduped ×2'), findsOneWidget);
    await tester.tap(find.text('Reply OK').first);
    await tester.pumpAndSettle();
    expect(spy.sentSms, contains('Bank Auth:OK'));

    // Switch to Recents tab
    await tester.tap(find.text('Recents'));
    await tester.pumpAndSettle();
    expect(find.text('Missed'), findsOneWidget);

    // Switch to Contacts tab
    await tester.tap(find.text('Contacts'));
    await tester.pumpAndSettle();
    expect(find.text('Alice Chen'), findsOneWidget);

    // Switch to Link tab and verify new reference capability cards
    await tester.tap(find.text('Link'));
    await tester.pumpAndSettle();
    ScaffoldMessenger.of(tester.element(find.text('Strict Transport Pinning')))
        .clearSnackBars();
    await tester.pumpAndSettle();
    expect(find.text('Strict Transport Pinning'), findsOneWidget);
    expect(find.text('Network Routing Control'), findsOneWidget);

    // Switch NetworkMode: Wi-Fi -> Cellular -> Hotspot
    await tester.tap(find.text('Wi-Fi'));
    await tester.pumpAndSettle();
    expect(find.text('Wi-Fi'), findsNWidgets(2)); // header badge + segment
    await tester.tap(find.text('Cellular'));
    await tester.pumpAndSettle();
    expect(find.text('Cellular'), findsNWidgets(2));
    await tester.tap(find.text('Hotspot'));
    await tester.pumpAndSettle();
    expect(find.text('Hotspot'), findsNWidgets(2));

    // Expand Local SIP & Multi-Device Ring card and verify home devices + optional toggle
    await tester.ensureVisible(find.text('Local SIP & Multi-Device Ring'));
    await tester.tap(find.text('Local SIP & Multi-Device Ring'));
    await tester.pumpAndSettle();
    expect(find.text('Living Room Desk'), findsOneWidget);
    expect(find.text('Kitchen Tablet'), findsOneWidget);
    expect(find.text('Study Laptop'), findsOneWidget);
    expect(find.text('Ring Ready'), findsNWidgets(2));
    expect(find.text('Wi-Fi SIP Sync'), findsOneWidget);
    expect(find.text('Hotspot LAN Mode'), findsOneWidget);
    expect(find.text('Hotspot Upstream: Auto'), findsOneWidget);

    // Switch HotspotUpstream to Wi-Fi Bridge, then Cellular
    await tester.ensureVisible(find.byKey(const ValueKey<String>('upstream-wifi_bridge')));
    await tester.tap(find.byKey(const ValueKey<String>('upstream-wifi_bridge')));
    await tester.pumpAndSettle();
    expect(find.text('Hotspot Upstream: Wi-Fi Bridge'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey<String>('upstream-cellular')));
    await tester.pumpAndSettle();
    expect(find.text('Hotspot Upstream: Cellular'), findsOneWidget);

    // Toggle optional Local SIP off, then back on
    await tester.scrollUntilVisible(find.text('Enable Local SIP (Optional)'), -200);
    await tester.ensureVisible(find.text('Enable Local SIP (Optional)'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Enable Local SIP (Optional)'));
    await tester.pumpAndSettle();
    expect(find.text('SIP disabled (optional)'), findsOneWidget);
    expect(find.text('SIP Off'), findsNWidgets(3));
    await tester.tap(find.text('Enable Local SIP (Optional)'));
    await tester.pumpAndSettle();
    expect(find.text('Ring Ready'), findsNWidgets(2));

    // Collapse Local SIP card to keep subsequent scrolling tight
    await tester.scrollUntilVisible(find.text('Local SIP & Multi-Device Ring'), -200);
    await tester.ensureVisible(find.text('Local SIP & Multi-Device Ring'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Local SIP & Multi-Device Ring'));
    await tester.pumpAndSettle();

    // Expand VPN Controller card, enable it, and switch backend to V2Ray / Xray
    await tester.scrollUntilVisible(find.text('VPN Controller (Clash / V2Ray / WebUI)'), 200);
    await tester.ensureVisible(find.text('VPN Controller (Clash / V2Ray / WebUI)'));
    await tester.tap(find.text('VPN Controller (Clash / V2Ray / WebUI)'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Enable VPN Controller'));
    await tester.tap(find.text('Enable VPN Controller'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.byKey(const ValueKey<String>('vpn-v2ray_xray')));
    await tester.tap(find.byKey(const ValueKey<String>('vpn-v2ray_xray')));
    await tester.pumpAndSettle();
    expect(find.textContaining('http://127.0.0.1:2017'), findsWidgets);

    // Toggle Notification Forwarding off, verify subtitle updates
    await tester.scrollUntilVisible(find.text('Notification Forwarding'), 200);
    await tester.ensureVisible(find.text('Notification Forwarding'));
    expect(
      find.text('Active via native Android NotificationListenerService'),
      findsOneWidget,
    );
    await tester.tap(find.text('Notification Forwarding'));
    await tester.pumpAndSettle();
    expect(
      find.text('Paused (Android NotificationListenerService)'),
      findsOneWidget,
    );

    await tester.scrollUntilVisible(find.text('SIP Trunk Summary'), 200);
    expect(find.text('VoWLAN / Tailscale Pairing'), findsOneWidget);
    expect(find.text('Multi-node Mesh / Relay'), findsOneWidget);
    expect(find.text('eSIM / Debian / OpenWrt (lpac)'), findsOneWidget);
    expect(find.text('SIP Trunk Summary'), findsOneWidget);

    // Expand Multi-node Mesh / Relay card and verify node switching
    await tester.scrollUntilVisible(find.text('Multi-node Mesh / Relay'), -200);
    await tester.ensureVisible(find.text('Multi-node Mesh / Relay'));
    await tester.tap(find.text('Multi-node Mesh / Relay'));
    await tester.pumpAndSettle();
    expect(find.text('Home Debian (EC20)'), findsOneWidget);
    expect(find.text('Edge OpenWrt (Tokyo)'), findsOneWidget);
    await tester.tap(find.text('Edge OpenWrt (Tokyo)'));
    await tester.pumpAndSettle();
    expect(find.text('https://relay-jp.omnisim.example/v1'), findsWidgets);

    // Expand eSIM / Debian / OpenWrt (lpac) card, verify Add Profile & toggle
    await tester.scrollUntilVisible(find.text('eSIM / Debian / OpenWrt (lpac)'), 200);
    await tester.ensureVisible(find.text('eSIM / Debian / OpenWrt (lpac)'));
    await tester.tap(find.text('eSIM / Debian / OpenWrt (lpac)'));
    await tester.pumpAndSettle();
    expect(find.text('lpac: online'), findsOneWidget);
    expect(find.text('Add Profile'), findsOneWidget);
    expect(find.textContaining('Travel US'), findsOneWidget);
    await tester.tap(find.textContaining('Travel US'));
    await tester.pumpAndSettle();
    expect(find.textContaining('0/2 active'), findsOneWidget);

    // Expand SIP Trunk Summary card
    await tester.scrollUntilVisible(find.text('SIP Trunk Summary'), 200);
    await tester.ensureVisible(find.text('SIP Trunk Summary'));
    await tester.tap(find.text('SIP Trunk Summary'));
    await tester.pumpAndSettle();
    expect(find.text('Enable SIP Trunk'), findsOneWidget);
  });

  test('extractOtpCode supports English, Chinese, and Persian messages', () {
    // English
    expect(
      extractOtpCode('Your one-time verification code is 482910. Expires in 5 minutes.'),
      '482910',
    );
    expect(extractOtpCode('OTP: 123456 for login'), '123456');
    expect(extractOtpCode('7742 is your verification code.'), '7742');

    // Chinese
    expect(extractOtpCode('您的验证码为739204，5分钟内有效。'), '739204');
    expect(extractOtpCode('【OmniSIM】验证码：884210，请勿泄露'), '884210');
    expect(extractOtpCode('校验码 5512 用于绑定设备'), '5512');

    // Persian (ASCII & Persian digits)
    expect(extractOtpCode('کد تایید شما: 654321'), '654321');
    expect(extractOtpCode('کد ورود شما ۱۲۳۴۵۶ است'), '123456');
    expect(extractOtpCode('رمز یکبار مصرف: ۴۳۲۱'), '4321');

    // Non-OTP
    expect(extractOtpCode('Are we still on for the call at 3 PM?'), isNull);
    expect(extractOtpCode(''), isNull);
  });

  test('New OmniSIM models support immutable updates and defaults', () {
    const voWifi = VoWifiStatus(
      available: true,
      registered: false,
      tailscaleEnabled: true,
      ipv4: '100.64.0.10',
      port: 5060,
      pairingCode: '123456',
    );
    final voWifiUpdated = voWifi.copyWith(registered: true, port: 5061);
    expect(voWifiUpdated.registered, isTrue);
    expect(voWifiUpdated.port, 5061);
    expect(voWifiUpdated.ipv4, '100.64.0.10');

    const esim = EsimProfileItem(
      iccid: '89014103211118510720',
      nickname: 'Primary',
      provider: 'lpac',
      enabled: false,
    );
    expect(esim.copyWith(enabled: true).enabled, isTrue);

    const node = MeshNodeItem(
      id: 'n1',
      label: 'Relay A',
      url: 'https://a.example',
      latencyMs: 42,
      active: false,
    );
    expect(node.copyWith(active: true, latencyMs: 25).latencyMs, 25);

    const trunk = SipTrunkConfig(
      server: 'sip.local:5061',
      user: '1001',
      enabled: true,
    );
    expect(trunk.copyWith(enabled: false).enabled, isFalse);

    const msg = SmsMessage(
      id: 'm-fa',
      sender: 'Bank',
      body: 'کد تایید: ۹۸۷۶۵۴',
      timestampLabel: 'Now',
      simSlot: 0,
      transport: TransportKind.relay,
      dedupCount: 3,
      dedupNodes: <String>['n1', 'n2', 'n3'],
    );
    expect(msg.resolvedOtpCode, '987654');
    expect(msg.isDeduplicated, isTrue);

    expect(NetworkMode.fromWire('wifi_only'), NetworkMode.wifiOnly);
    expect(NetworkMode.fromWire('cellular_only'), NetworkMode.cellularOnly);
    expect(NetworkMode.fromWire('hotspot_lan'), NetworkMode.hotspotLan);
    expect(NetworkMode.fromWire('unknown'), NetworkMode.auto);

    const sipDevice = LocalSipDevice(
      deviceId: 'desk-1',
      label: 'Desk',
      endpoint: 'sip:1001@192.168.1.2:5060',
      ringing: false,
      online: true,
    );
    expect(sipDevice.copyWith(ringing: true).ringing, isTrue);

    expect(HotspotUpstream.fromWire('cellular'), HotspotUpstream.cellular);
    expect(HotspotUpstream.fromWire('wifi_bridge'), HotspotUpstream.wifiBridge);
    expect(HotspotUpstream.fromWire('auto'), HotspotUpstream.auto);
    expect(HotspotUpstream.fromWire('unknown'), HotspotUpstream.auto);

    expect(VpnBackendKind.fromWire('clash_mihomo'), VpnBackendKind.clashMihomo);
    expect(VpnBackendKind.fromWire('v2ray_xray'), VpnBackendKind.v2rayXray);
    expect(VpnBackendKind.fromWire('custom_webui'), VpnBackendKind.customWebUi);
    expect(VpnBackendKind.fromWire('other'), VpnBackendKind.clashMihomo);
  });

  test('Rust core bridge mirror enforces backoff and call pinning', () {
    expect(omnisimBackoffMs(0), 1000);
    expect(omnisimBackoffMs(1), 2000);
    expect(omnisimBackoffMs(2), 4000);
    expect(omnisimBackoffMs(3), 8000);
    expect(omnisimBackoffMs(4), 16000);
    expect(omnisimBackoffMs(10), 16000);

    final registry = CallPinRegistry();
    expect(
      registry.pin(callId: 'call-1', generation: 1, transport: TransportKind.ble),
      0,
    );
    expect(registry.activeCount, 1);
    // Idempotent pin succeeds
    expect(
      registry.pin(callId: 'call-1', generation: 1, transport: TransportKind.ble),
      0,
    );
    // Conflicting transport fails
    expect(
      registry.pin(callId: 'call-1', generation: 1, transport: TransportKind.sip),
      -1,
    );
    expect(
      registry.validate(callId: 'call-1', generation: 1, transport: TransportKind.ble),
      1,
    );
    expect(
      registry.validate(callId: 'call-1', generation: 1, transport: TransportKind.relay),
      0,
    );
    expect(registry.release('call-1'), 1);
    expect(registry.activeCount, 0);
  });
}
