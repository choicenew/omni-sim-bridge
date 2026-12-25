// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:omnisim_bridge/main.dart';

Future<void> _scrollAndTap(WidgetTester tester, Finder finder) async {
  if (finder.evaluate().isEmpty) {
    await tester.scrollUntilVisible(
      finder,
      250,
      scrollable: find.byType(Scrollable).first,
    );
  }
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
  await tester.tap(finder);
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('every core button, switch, chip, dialog & tab in OmniSIM Bridge responds',
      (tester) async {
    tester.view.physicalSize = const Size(430, 900);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(const OmniSimApp());
    await tester.pumpAndSettle();

    // 1. Keypad: SIM selector, transport chips, all dialpad digits, backspace, Call.
    await tester.tap(find.text('SIM 2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('VoWLAN'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('SIM 1'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('BLE'));
    await tester.pumpAndSettle();

    for (final digit in ['1', '2', '3', '4', '5', '6', '7', '8', '9', '*', '0', '#']) {
      await tester.tap(find.text(digit));
    }
    await tester.pumpAndSettle();
    expect(find.text('123456789*0#'), findsOneWidget);

    await tester.tap(find.byIcon(Icons.backspace_outlined));
    await tester.pumpAndSettle();
    expect(find.text('123456789*0'), findsOneWidget);

    await tester.tap(find.text('Call'));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);

    // 2. Messages: Copy OTP, Reply OK, Quick Reply modal (Cancel + Send).
    await tester.tap(find.text('Messages'));
    await tester.pumpAndSettle();
    await _scrollAndTap(tester, find.text('Copy OTP: 482910'));
    await _scrollAndTap(tester, find.text('Reply OK').first);

    await _scrollAndTap(tester, find.text('Quick Reply').first);
    expect(find.byType(AlertDialog), findsOneWidget);
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    expect(find.byType(AlertDialog), findsNothing);

    await _scrollAndTap(tester, find.text('Quick Reply').first);
    await tester.enterText(find.byType(TextField).last, 'On my way!');
    await tester.tap(find.text('Send'));
    await tester.pumpAndSettle();
    expect(find.byType(AlertDialog), findsNothing);

    // 3. Recents & Contacts tabs render and allow actions without exceptions.
    await tester.tap(find.text('Recents'));
    await tester.pumpAndSettle();
    expect(find.byType(ListTile), findsWidgets);

    await tester.tap(find.text('Contacts'));
    await tester.pumpAndSettle();
    expect(find.byType(ListTile), findsWidgets);

    // 4. Link tab: exercise every top-level switch & expandable section.
    await tester.tap(find.text('Link'));
    await tester.pumpAndSettle();

    // Bridge Connection switch off -> on.
    final bridgeSwitch = find.widgetWithText(SwitchListTile, 'Bridge Connection');
    expect(tester.widget<SwitchListTile>(bridgeSwitch).value, isTrue);
    await _scrollAndTap(tester, bridgeSwitch);
    expect(tester.widget<SwitchListTile>(bridgeSwitch).value, isFalse);
    await _scrollAndTap(tester, bridgeSwitch);
    expect(tester.widget<SwitchListTile>(bridgeSwitch).value, isTrue);

    // Strict Transport Pinning switch.
    final pinningSwitch = find.widgetWithText(SwitchListTile, 'Strict Transport Pinning');
    final initialPin = tester.widget<SwitchListTile>(pinningSwitch).value;
    await _scrollAndTap(tester, pinningSwitch);
    expect(tester.widget<SwitchListTile>(pinningSwitch).value, !initialPin);

    // Expand Local SIP and toggle Enable Local SIP.
    await _scrollAndTap(tester, find.text('Local SIP & Multi-Device Ring'));
    final localSipSwitch = find.widgetWithText(SwitchListTile, 'Enable Local SIP (Optional)');
    final initialLocalSip = tester.widget<SwitchListTile>(localSipSwitch).value;
    await _scrollAndTap(tester, localSipSwitch);
    expect(tester.widget<SwitchListTile>(localSipSwitch).value, !initialLocalSip);

    // Expand VPN Controller and toggle Enable VPN Controller.
    await _scrollAndTap(tester, find.text('VPN Controller (Clash / V2Ray / WebUI)'));
    final vpnSwitch = find.widgetWithText(SwitchListTile, 'Enable VPN Controller');
    final initialVpn = tester.widget<SwitchListTile>(vpnSwitch).value;
    await _scrollAndTap(tester, vpnSwitch);
    expect(tester.widget<SwitchListTile>(vpnSwitch).value, !initialVpn);

    // Notification Forwarding & Spam Shield switches.
    final notifySwitch = find.widgetWithText(SwitchListTile, 'Notification Forwarding');
    final initialNotify = tester.widget<SwitchListTile>(notifySwitch).value;
    await _scrollAndTap(tester, notifySwitch);
    expect(tester.widget<SwitchListTile>(notifySwitch).value, !initialNotify);

    final spamSwitch = find.widgetWithText(SwitchListTile, 'Spam Shield (YourCallYourRule)');
    final initialSpam = tester.widget<SwitchListTile>(spamSwitch).value;
    await _scrollAndTap(tester, spamSwitch);
    expect(tester.widget<SwitchListTile>(spamSwitch).value, !initialSpam);

    // Expand Keep-Alive & toggle Block Inactive SIM Outbound + first checkbox.
    await _scrollAndTap(tester, find.text('Keep-Alive & Diagnostics (PhoneLink Parity)'));
    final guardSwitch = find.widgetWithText(SwitchListTile, 'Block Inactive SIM Outbound');
    final initialGuard = tester.widget<SwitchListTile>(guardSwitch).value;
    await _scrollAndTap(tester, guardSwitch);
    expect(tester.widget<SwitchListTile>(guardSwitch).value, !initialGuard);

    final batteryCb = find.widgetWithText(CheckboxListTile, 'Battery Unrestricted');
    final initialCb = tester.widget<CheckboxListTile>(batteryCb).value ?? false;
    await _scrollAndTap(tester, batteryCb);
    expect(tester.widget<CheckboxListTile>(batteryCb).value, !initialCb);

    expect(tester.takeException(), isNull);
  });
}
