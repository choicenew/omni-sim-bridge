// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'dart:async';

import 'package:flutter/services.dart';

import '../models/omnisim_models.dart';

/// Platform capability flags reported by the native host (`io.omnisim/bridge`).
class OmniSimCapabilities {
  const OmniSimCapabilities({
    required this.supportsNativeCallKit,
    required this.supportsShizukuAudio,
    required this.supportsBle,
    required this.supportsVoWlan,
    required this.supportsRelay,
    required this.supportsSip,
  });

  final bool supportsNativeCallKit;
  final bool supportsShizukuAudio;
  final bool supportsBle;
  final bool supportsVoWlan;
  final bool supportsRelay;
  final bool supportsSip;

  Map<String, Object?> toMap() => <String, Object?>{
        'supportsNativeCallKit': supportsNativeCallKit,
        'supportsShizukuAudio': supportsShizukuAudio,
        'supportsBle': supportsBle,
        'supportsVoWlan': supportsVoWlan,
        'supportsRelay': supportsRelay,
        'supportsSip': supportsSip,
      };

  factory OmniSimCapabilities.fromMap(Map<Object?, Object?> map) {
    return OmniSimCapabilities(
      supportsNativeCallKit: map['supportsNativeCallKit'] == true,
      supportsShizukuAudio: map['supportsShizukuAudio'] == true,
      supportsBle: map['supportsBle'] == true,
      supportsVoWlan: map['supportsVoWlan'] == true,
      supportsRelay: map['supportsRelay'] == true,
      supportsSip: map['supportsSip'] == true,
    );
  }
}

/// Event emitted from the native platform bridge to Flutter UI.
class OmniSimPlatformEvent {
  const OmniSimPlatformEvent({
    required this.type,
    this.payload = const <String, Object?>{},
  });

  final String type;
  final Map<String, Object?> payload;
}

/// Abstract platform contract shared by `MockOmniSimPlatform` and
/// `MethodChannelOmniSimPlatform` (`io.omnisim/bridge`).
abstract class OmniSimPlatform {
  Stream<OmniSimPlatformEvent> get events;

  Future<void> dial({
    required String number,
    required int simSlot,
    required TransportKind transport,
  });

  Future<void> answer({required String callId});

  Future<void> hangup({required String callId});

  Future<void> setMuted({required String callId, required bool muted});

  Future<void> sendDtmf({required String callId, required String digits});

  Future<void> sendSms({
    required String to,
    required String body,
    required int simSlot,
    required TransportKind transport,
  });

  Future<void> setTransport({required TransportKind transport});

  Future<OmniSimCapabilities> getCapabilities();
}

/// In-memory default implementation for development and widget testing.
class MockOmniSimPlatform implements OmniSimPlatform {
  MockOmniSimPlatform({
    OmniSimCapabilities? capabilities,
  }) : _capabilities = capabilities ??
            const OmniSimCapabilities(
              supportsNativeCallKit: true,
              supportsShizukuAudio: true,
              supportsBle: true,
              supportsVoWlan: true,
              supportsRelay: true,
              supportsSip: true,
            );

  final OmniSimCapabilities _capabilities;
  final StreamController<OmniSimPlatformEvent> _controller =
      StreamController<OmniSimPlatformEvent>.broadcast();

  TransportKind currentTransport = TransportKind.ble;

  @override
  Stream<OmniSimPlatformEvent> get events => _controller.stream;

  @override
  Future<void> dial({
    required String number,
    required int simSlot,
    required TransportKind transport,
  }) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.dial',
        payload: <String, Object?>{
          'number': number,
          'simSlot': simSlot,
          'transport': transport.wireValue,
        },
      ),
    );
  }

  @override
  Future<void> answer({required String callId}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.answer',
        payload: <String, Object?>{'callId': callId},
      ),
    );
  }

  @override
  Future<void> hangup({required String callId}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.hangup',
        payload: <String, Object?>{'callId': callId},
      ),
    );
  }

  @override
  Future<void> setMuted({required String callId, required bool muted}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.mute',
        payload: <String, Object?>{'callId': callId, 'muted': muted},
      ),
    );
  }

  @override
  Future<void> sendDtmf({required String callId, required String digits}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.dtmf',
        payload: <String, Object?>{'callId': callId, 'digits': digits},
      ),
    );
  }

  @override
  Future<void> sendSms({
    required String to,
    required String body,
    required int simSlot,
    required TransportKind transport,
  }) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'sms.send',
        payload: <String, Object?>{
          'to': to,
          'body': body,
          'simSlot': simSlot,
          'transport': transport.wireValue,
        },
      ),
    );
  }

  @override
  Future<void> setTransport({required TransportKind transport}) async {
    currentTransport = transport;
    _controller.add(
      OmniSimPlatformEvent(
        type: 'transport.changed',
        payload: <String, Object?>{'transport': transport.wireValue},
      ),
    );
  }

  @override
  Future<OmniSimCapabilities> getCapabilities() async => _capabilities;

  void dispose() {
    _controller.close();
  }
}

/// Platform implementation backed by Flutter `MethodChannel('io.omnisim/bridge')`.
class MethodChannelOmniSimPlatform implements OmniSimPlatform {
  MethodChannelOmniSimPlatform({
    MethodChannel? channel,
  }) : _channel = channel ?? const MethodChannel('io.omnisim/bridge');

  final MethodChannel _channel;
  final StreamController<OmniSimPlatformEvent> _controller =
      StreamController<OmniSimPlatformEvent>.broadcast();

  @override
  Stream<OmniSimPlatformEvent> get events => _controller.stream;

  @override
  Future<void> dial({
    required String number,
    required int simSlot,
    required TransportKind transport,
  }) async {
    await _channel.invokeMethod<void>('dial', <String, Object?>{
      'number': number,
      'simSlot': simSlot,
      'transport': transport.wireValue,
    });
  }

  @override
  Future<void> answer({required String callId}) async {
    await _channel.invokeMethod<void>('answer', <String, Object?>{
      'callId': callId,
    });
  }

  @override
  Future<void> hangup({required String callId}) async {
    await _channel.invokeMethod<void>('hangup', <String, Object?>{
      'callId': callId,
    });
  }

  @override
  Future<void> setMuted({required String callId, required bool muted}) async {
    await _channel.invokeMethod<void>('setMuted', <String, Object?>{
      'callId': callId,
      'muted': muted,
    });
  }

  @override
  Future<void> sendDtmf({required String callId, required String digits}) async {
    await _channel.invokeMethod<void>('sendDtmf', <String, Object?>{
      'callId': callId,
      'digits': digits,
    });
  }

  @override
  Future<void> sendSms({
    required String to,
    required String body,
    required int simSlot,
    required TransportKind transport,
  }) async {
    await _channel.invokeMethod<void>('sendSms', <String, Object?>{
      'to': to,
      'body': body,
      'simSlot': simSlot,
      'transport': transport.wireValue,
    });
  }

  @override
  Future<void> setTransport({required TransportKind transport}) async {
    await _channel.invokeMethod<void>('setTransport', <String, Object?>{
      'transport': transport.wireValue,
    });
  }

  @override
  Future<OmniSimCapabilities> getCapabilities() async {
    final result = await _channel.invokeMapMethod<Object?, Object?>('getCapabilities');
    if (result == null) {
      return const OmniSimCapabilities(
        supportsNativeCallKit: false,
        supportsShizukuAudio: false,
        supportsBle: false,
        supportsVoWlan: false,
        supportsRelay: false,
        supportsSip: false,
      );
    }
    return OmniSimCapabilities.fromMap(result);
  }
}
