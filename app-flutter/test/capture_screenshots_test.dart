// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:omnisim_bridge/main.dart';

Future<void> _loadRealFonts() async {
  const fontDir = '/opt/flutter/bin/cache/artifacts/material_fonts';
  final robotoFiles = [
    '$fontDir/Roboto-Regular.ttf',
    '$fontDir/Roboto-Medium.ttf',
    '$fontDir/Roboto-Bold.ttf',
  ];
  final robotoLoader = FontLoader('Roboto');
  var loadedRoboto = false;
  for (final path in robotoFiles) {
    final f = File(path);
    if (f.existsSync()) {
      final bytes = f.readAsBytesSync();
      robotoLoader.addFont(Future.value(ByteData.sublistView(bytes)));
      loadedRoboto = true;
    }
  }
  if (loadedRoboto) {
    await robotoLoader.load();
  }

  final cjkFile = File('/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc');
  if (cjkFile.existsSync()) {
    final cjkLoader = FontLoader('NotoSansCJK');
    cjkLoader.addFont(Future.value(ByteData.sublistView(cjkFile.readAsBytesSync())));
    await cjkLoader.load();
  }

  final iconFile = File('$fontDir/MaterialIcons-Regular.otf');
  if (iconFile.existsSync()) {
    final iconLoader = FontLoader('MaterialIcons');
    final bytes = iconFile.readAsBytesSync();
    iconLoader.addFont(Future.value(ByteData.sublistView(bytes)));
    await iconLoader.load();
  }
}

Future<void> _savePng(WidgetTester tester, GlobalKey key, String path) async {
  await tester.pumpAndSettle();
  await tester.runAsync(() async {
    final boundary =
        key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
    final image = await boundary.toImage(pixelRatio: 2.0);
    final byteData = await image.toByteData(format: ui.ImageByteFormat.png);
    final file = File(path);
    file.parent.createSync(recursive: true);
    file.writeAsBytesSync(byteData!.buffer.asUint8List());
    image.dispose();
  });
}

void main() {
  final fontDirExists =
      Directory('/opt/flutter/bin/cache/artifacts/material_fonts').existsSync();

  testWidgets(
    'capture real UI screenshots of OmniSIM Bridge tabs, dialogs, and cards',
    (WidgetTester tester) async {
      await tester.runAsync(_loadRealFonts);

      tester.view.physicalSize = const Size(430, 900);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final key = GlobalKey();
      await tester.pumpWidget(
        RepaintBoundary(
          key: key,
          child: const OmniSimApp(
            fontFamily: 'Roboto',
            fontFamilyFallback: ['NotoSansCJK'],
          ),
        ),
      );
      await tester.pumpAndSettle();

      final outDir = '${Directory.current.path}/../docs/screenshots';

      // 1. Keypad (default SIM 1)
      await _savePng(tester, key, '$outDir/keypad.png');

      // 2. Keypad (SIM 2 + VoWLAN + dialed number)
      await tester.tap(find.text('SIM 2'));
      await tester.tap(find.text('VoWLAN'));
      for (final digit in ['4', '1', '5', '5', '5', '5', '0', '1', '9', '9']) {
        await tester.tap(find.widgetWithText(FilledButton, digit));
      }
      await _savePng(tester, key, '$outDir/keypad_sim2.png');

      // 3. Messages (with OTP chips + Cross-Device Notifications)
      await tester.tap(find.text('Messages'));
      await _savePng(tester, key, '$outDir/messages.png');

      // 4. Messages Quick Reply modal dialog
      final quickReplyBtn = find.text('Quick Reply').first;
      await tester.ensureVisible(quickReplyBtn);
      await tester.pumpAndSettle();
      await tester.tap(quickReplyBtn);
      await _savePng(tester, key, '$outDir/messages_quick_reply.png');
      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();

      // 5. Recents
      await tester.tap(find.text('Recents'));
      await _savePng(tester, key, '$outDir/recents.png');

      // 6. Contacts
      await tester.tap(find.text('Contacts'));
      await _savePng(tester, key, '$outDir/contacts.png');

      // 7. Link (overview, collapsed cards)
      await tester.tap(find.text('Link'));
      await _savePng(tester, key, '$outDir/link.png');

      Future<void> scrollToAndExpand(Finder tileFinder) async {
        await tester.scrollUntilVisible(
          tileFinder,
          250,
          scrollable: find.byType(Scrollable).first,
        );
        await tester.pumpAndSettle();
        await tester.tap(tileFinder);
        await tester.pumpAndSettle();
        await tester.runAsync(() async {
          await Scrollable.ensureVisible(
            tester.element(tileFinder),
            alignment: 0.0,
            duration: Duration.zero,
          );
        });
        await tester.pumpAndSettle();
      }

      // 8. Link — Local SIP & Multi-Device Ring expanded
      final sipTile = find.text('Local SIP & Multi-Device Ring');
      await scrollToAndExpand(sipTile);
      await _savePng(tester, key, '$outDir/link_sip.png');
      await tester.tap(sipTile);
      await tester.pumpAndSettle();

      // 9. Link — VPN Controller expanded & enabled
      final vpnTile = find.text('VPN Controller (Clash / V2Ray / WebUI)');
      await scrollToAndExpand(vpnTile);
      final vpnSwitch = find.text('Enable VPN Controller');
      await tester.ensureVisible(vpnSwitch);
      await tester.pumpAndSettle();
      await tester.tap(vpnSwitch);
      await tester.pumpAndSettle();
      await tester.runAsync(() async {
        await Scrollable.ensureVisible(
          tester.element(vpnTile),
          alignment: 0.0,
          duration: Duration.zero,
        );
      });
      await tester.pumpAndSettle();
      await _savePng(tester, key, '$outDir/link_vpn.png');
      await tester.tap(vpnTile);
      await tester.pumpAndSettle();

      // 10. Link — VoWLAN / Tailscale Pairing expanded
      final pairingTile = find.text('VoWLAN / Tailscale Pairing');
      await scrollToAndExpand(pairingTile);
      await _savePng(tester, key, '$outDir/link_pairing.png');
      await tester.tap(pairingTile);
      await tester.pumpAndSettle();

      // 11. Link — Multi-node Mesh / Relay expanded
      final meshTile = find.text('Multi-node Mesh / Relay');
      await scrollToAndExpand(meshTile);
      await _savePng(tester, key, '$outDir/link_mesh.png');
      await tester.tap(meshTile);
      await tester.pumpAndSettle();

      // 12. Link — eSIM / Debian / OpenWrt (lpac) expanded
      final esimTile = find.text('eSIM / Debian / OpenWrt (lpac)');
      await scrollToAndExpand(esimTile);
      await _savePng(tester, key, '$outDir/link_esim.png');

      // 13. Link — Add eSIM Profile modal dialog
      final addProfileBtn = find.text('Add Profile');
      await tester.ensureVisible(addProfileBtn);
      await tester.pumpAndSettle();
      await tester.tap(addProfileBtn);
      await _savePng(tester, key, '$outDir/link_esim_add.png');
      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();
      await tester.tap(esimTile);
      await tester.pumpAndSettle();

      // 14. Link — SIP Trunk Summary expanded
      final sipTrunkTile = find.text('SIP Trunk Summary');
      await scrollToAndExpand(sipTrunkTile);
      await _savePng(tester, key, '$outDir/link_sip_trunk.png');
      await tester.tap(sipTrunkTile);
      await tester.pumpAndSettle();

      // 15. Link — Keep-Alive & Diagnostics (PhoneLink Parity) expanded
      final keepAliveTile = find.text('Keep-Alive & Diagnostics (PhoneLink Parity)');
      await scrollToAndExpand(keepAliveTile);
      await _savePng(tester, key, '$outDir/link_keepalive.png');

      for (final name in [
        'keypad.png',
        'keypad_sim2.png',
        'messages.png',
        'messages_quick_reply.png',
        'recents.png',
        'contacts.png',
        'link.png',
        'link_sip.png',
        'link_vpn.png',
        'link_pairing.png',
        'link_mesh.png',
        'link_esim.png',
        'link_esim_add.png',
        'link_sip_trunk.png',
        'link_keepalive.png',
      ]) {
        final f = File('$outDir/$name');
        expect(f.existsSync(), isTrue);
        expect(f.lengthSync(), greaterThan(5000));
      }
    },
    skip: !fontDirExists || Platform.environment['CAPTURE_SCREENSHOTS'] != '1',
  );
}
