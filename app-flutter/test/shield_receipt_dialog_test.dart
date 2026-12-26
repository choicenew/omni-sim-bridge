// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:omnisim_bridge/widgets/shield_receipt_dialog.dart';

void main() {
  testWidgets('ShieldReceiptDialog renders cleanly without overflow and copies summary',
      (tester) async {
    tester.view.physicalSize = const Size(360, 640);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(() {
      tester.view.resetPhysicalSize();
      tester.view.resetDevicePixelRatio();
    });

    String? copiedText;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(SystemChannels.platform, (call) async {
      if (call.method == 'Clipboard.setData') {
        final args = call.arguments as Map<dynamic, dynamic>;
        copiedText = args['text'] as String?;
      }
      return null;
    });
    addTearDown(() {
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
          .setMockMethodCallHandler(SystemChannels.platform, null);
    });

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: Builder(
            builder: (context) => Center(
              child: ElevatedButton(
                onPressed: () => showShieldReceiptDialog(
                  context,
                  blockedSpamCalls: 14,
                  otpCodesRescued: 5,
                  activeSims: 2,
                  transportMode: 'BLE',
                  carModeActive: true,
                  onnxGuardActive: true,
                  timestamp: DateTime.utc(2026, 12, 26, 1, 20),
                  deviceLabel: 'Pixel-Bridge',
                ),
                child: const Text('Open Receipt'),
              ),
            ),
          ),
        ),
      ),
    );

    await tester.tap(find.text('Open Receipt'));
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(find.text('CALL & SPAM SHIELD RECEIPT'), findsOneWidget);
    expect(find.text('14'), findsOneWidget);
    expect(find.text('5'), findsOneWidget);
    expect(find.text('2'), findsOneWidget);
    expect(find.text('BLE'), findsOneWidget);
    expect(find.text('ACTIVE'), findsNWidgets(2));
    expect(find.text('Xenova/multilingual-e5-small'), findsOneWidget);
    expect(find.text('Copy Summary'), findsOneWidget);
    expect(find.text('Close'), findsOneWidget);

    await tester.tap(find.text('Copy Summary'));
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(copiedText, isNotNull);
    expect(copiedText, contains('OMNISIM BRIDGE // SHIELD RECEIPT'));
    expect(copiedText, contains('BLOCKED SPAM : 14'));
    expect(copiedText, contains('OTP RESCUED  : 5'));
    expect(copiedText, contains('ACTIVE SIMS  : 2'));
    expect(copiedText, contains('TRANSPORT    : BLE'));
    expect(copiedText, contains('CAR MODE     : ACTIVE'));
    expect(copiedText, contains('ONNX GUARD   : ACTIVE'));
    expect(copiedText, contains('Xenova/multilingual-e5-small'));
    expect(find.text('Copied'), findsOneWidget);

    await tester.tap(find.text('Close'));
    await tester.pumpAndSettle();

    expect(find.text('CALL & SPAM SHIELD RECEIPT'), findsNothing);
  });
}
