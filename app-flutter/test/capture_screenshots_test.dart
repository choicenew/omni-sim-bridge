// OmniSIM Bridge Source-Available Noncommercial License
// Copyright (c) 2026 choicenew. All rights reserved.
// See LICENSE in the repository root for full terms.

import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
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
    'capture real UI screenshots of all 5 OmniSIM Bridge tabs',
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
          child: DefaultTextStyle.merge(
            style: const TextStyle(
              fontFamily: 'Roboto',
              fontFamilyFallback: ['NotoSansCJK'],
            ),
            child: const OmniSimApp(),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final outDir = '${Directory.current.path}/../docs/screenshots';

      // 1. Keypad
      await _savePng(tester, key, '$outDir/keypad.png');

      // 2. Messages (with OTP chips + Cross-Device Notifications)
      await tester.tap(find.text('Messages'));
      await _savePng(tester, key, '$outDir/messages.png');

      // 3. Recents
      await tester.tap(find.text('Recents'));
      await _savePng(tester, key, '$outDir/recents.png');

      // 4. Contacts
      await tester.tap(find.text('Contacts'));
      await _savePng(tester, key, '$outDir/contacts.png');

      // 5. Link (Daemon, Pairing, Local SIP, Hotspot Upstream, VPN, eSIM, Keep-Alive)
      await tester.tap(find.text('Link'));
      await _savePng(tester, key, '$outDir/link.png');

      for (final name in [
        'keypad.png',
        'messages.png',
        'recents.png',
        'contacts.png',
        'link.png',
      ]) {
        final f = File('$outDir/$name');
        expect(f.existsSync(), isTrue);
        expect(f.lengthSync(), greaterThan(5000));
      }
    },
    skip: !fontDirExists || Platform.environment['CAPTURE_SCREENSHOTS'] != '1',
  );
}
