// MIT License — Copyright (c) 2026 OmniSIM Contributors

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:omnisim_bridge/main.dart';

void main() {
  testWidgets('OmniSIM Bridge renders and switches tabs', (WidgetTester tester) async {
    await tester.pumpWidget(const OmniSimApp());

    // Initial Keypad tab renders
    expect(find.text('OmniSIM Bridge'), findsOneWidget);
    expect(find.text('SIM 1'), findsOneWidget);
    expect(find.text('SIM 2'), findsOneWidget);
    expect(find.text('Call'), findsOneWidget);

    // Switch to Messages tab
    await tester.tap(find.text('Messages'));
    await tester.pumpAndSettle();
    expect(find.text('Copy OTP: 482910'), findsOneWidget);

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
}
