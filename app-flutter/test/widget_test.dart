// MIT License — Copyright (c) 2026 OmniSIM Contributors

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

    // Switch to Messages tab and send quick reply
    await tester.tap(find.text('Messages'));
    await tester.pumpAndSettle();
    expect(find.text('Copy OTP: 482910'), findsOneWidget);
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

    // Switch to Link tab
    await tester.tap(find.text('Link'));
    await tester.pumpAndSettle();
    expect(find.text('Strict Transport Pinning'), findsOneWidget);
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
