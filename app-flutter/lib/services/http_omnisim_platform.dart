// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'dart:async';
import 'dart:convert';
import 'dart:io';

import '../models/omnisim_models.dart';
import 'omnisim_platform.dart';

/// Exception raised when the `omnisim-daemon` HTTP API returns an error status
/// or cannot be reached.
class OmniSimHttpException implements Exception {
  const OmniSimHttpException(this.message, {this.statusCode});

  final String message;
  final int? statusCode;

  @override
  String toString() =>
      statusCode != null ? 'OmniSimHttpException($statusCode): $message' : 'OmniSimHttpException: $message';
}

/// Platform implementation communicating with a live `omnisim-daemon` HTTP/1.1
/// control API using pure `dart:io` (zero external dependencies).
class HttpOmniSimPlatform implements OmniSimPlatform {
  HttpOmniSimPlatform({
    this.baseUrl = 'http://127.0.0.1:8787',
    HttpClient? httpClient,
    this.timeout = const Duration(seconds: 5),
  }) : _client = httpClient ?? HttpClient();

  final String baseUrl;
  final HttpClient _client;
  final Duration timeout;
  final StreamController<OmniSimPlatformEvent> _controller =
      StreamController<OmniSimPlatformEvent>.broadcast();

  TransportKind _activeTransport = TransportKind.vowlan;

  @override
  Stream<OmniSimPlatformEvent> get events => _controller.stream;

  Uri _uri(String path) {
    final normalizedBase = baseUrl.endsWith('/')
        ? baseUrl.substring(0, baseUrl.length - 1)
        : baseUrl;
    final normalizedPath = path.startsWith('/') ? path : '/$path';
    return Uri.parse('$normalizedBase$normalizedPath');
  }

  Future<Map<String, Object?>> _requestJson(
    String method,
    String path, {
    Map<String, Object?>? body,
  }) async {
    final uri = _uri(path);
    try {
      final request = await _client.openUrl(method, uri).timeout(timeout);
      request.headers.set(HttpHeaders.acceptHeader, 'application/json');
      if (body != null) {
        final encoded = utf8.encode(jsonEncode(body));
        request.headers.contentType = ContentType.json;
        request.contentLength = encoded.length;
        request.add(encoded);
      }
      final response = await request.close().timeout(timeout);
      final raw = await utf8.decoder.bind(response).join().timeout(timeout);

      Map<String, Object?> parsed;
      if (raw.trim().isEmpty) {
        parsed = <String, Object?>{};
      } else {
        final decoded = jsonDecode(raw);
        if (decoded is Map<Object?, Object?>) {
          parsed = decoded.map((k, v) => MapEntry(k.toString(), v));
        } else {
          parsed = <String, Object?>{'data': decoded};
        }
      }

      if (response.statusCode < 200 || response.statusCode >= 300) {
        final errMsg = parsed['error']?.toString() ??
            (raw.isEmpty ? 'HTTP ${response.statusCode}' : raw);
        throw OmniSimHttpException(errMsg, statusCode: response.statusCode);
      }
      return parsed;
    } on OmniSimHttpException {
      rethrow;
    } catch (e) {
      throw OmniSimHttpException('Request $method $path failed: $e');
    }
  }

  /// Calls `GET /healthz`.
  Future<Map<String, Object?>> fetchHealth() {
    return _requestJson('GET', '/healthz');
  }

  /// Calls `GET /v1/state` (redacted daemon state).
  Future<Map<String, Object?>> fetchState() {
    return _requestJson('GET', '/v1/state');
  }

  /// Calls `POST /v1/pair/import` with an `omnisim://pair?...` URI.
  Future<Map<String, Object?>> importPairingUri(String uri) {
    return _requestJson(
      'POST',
      '/v1/pair/import',
      body: <String, Object?>{'uri': uri},
    );
  }

  /// Calls `GET /v1/notifications` and maps entries to [AggregatedNotification].
  Future<List<AggregatedNotification>> fetchNotifications() async {
    final json = await _requestJson('GET', '/v1/notifications');
    final rawList = json['notifications'] ?? json['data'];
    if (rawList is! List) {
      return const <AggregatedNotification>[];
    }
    final items = <AggregatedNotification>[];
    for (final entry in rawList) {
      if (entry is Map) {
        final m = entry.map((k, v) => MapEntry(k.toString(), v));
        items.add(
          AggregatedNotification(
            id: m['id']?.toString() ?? '',
            packageName: m['package_name']?.toString() ?? '',
            appLabel: m['app_label']?.toString() ?? '',
            title: m['title']?.toString() ?? '',
            text: m['text']?.toString() ?? '',
            sourceDeviceId: m['source_device_id']?.toString() ?? '',
            canReply: m['can_reply'] == true,
            replyKey: m['reply_key']?.toString(),
            tsMs: (m['ts_ms'] is num) ? (m['ts_ms'] as num).toInt() : 0,
          ),
        );
      }
    }
    return items;
  }

  /// Calls `POST /v1/notifications/reply`.
  Future<Map<String, Object?>> replyToNotification(
    String id,
    String text,
    String replierDeviceId,
  ) {
    return _requestJson(
      'POST',
      '/v1/notifications/reply',
      body: <String, Object?>{
        'notification_id': id,
        'text': text,
        'replier_device_id': replierDeviceId,
      },
    );
  }

  /// Calls `POST /v1/network/mode`.
  Future<Map<String, Object?>> setNetworkMode(NetworkMode mode) {
    final modeValue = switch (mode) {
      NetworkMode.auto => 'auto',
      NetworkMode.wifiOnly => 'wifi',
      NetworkMode.cellularOnly => 'cellular',
      NetworkMode.hotspotLan => 'hotspot',
    };
    return _requestJson(
      'POST',
      '/v1/network/mode',
      body: <String, Object?>{'mode': modeValue},
    );
  }

  /// Calls `POST /v1/sip/config`.
  Future<Map<String, Object?>> setSipConfig({
    required bool enabled,
    required String listen,
  }) {
    return _requestJson(
      'POST',
      '/v1/sip/config',
      body: <String, Object?>{
        'enabled': enabled,
        'listen': listen,
      },
    );
  }

  /// Calls `POST /v1/hotspot/config` with the requested [upstream].
  Future<Map<String, Object?>> setHotspotUpstream(
    HotspotUpstream upstream, {
    String? ssid,
    String? password,
  }) {
    return _requestJson(
      'POST',
      '/v1/hotspot/config',
      body: <String, Object?>{
        'upstream': upstream.wireValue,
        if (ssid != null) 'ssid': ssid,
        if (password != null) 'password': password,
      },
    );
  }

  /// Calls `POST /v1/vpn/config`.
  Future<Map<String, Object?>> setVpnConfig({
    required bool enabled,
    required VpnBackendKind backend,
    required String controllerUrl,
    String? secret,
  }) {
    return _requestJson(
      'POST',
      '/v1/vpn/config',
      body: <String, Object?>{
        'enabled': enabled,
        'backend': backend.wireValue,
        'controller_url': controllerUrl,
        if (secret != null) 'secret': secret,
      },
    );
  }

  @override
  Future<void> dial({
    required String number,
    required int simSlot,
    required TransportKind transport,
  }) async {
    _activeTransport = transport;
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
    try {
      await _requestJson(
        'POST',
        '/v1/calls/dial',
        body: <String, Object?>{
          'number': number,
          'sim_slot': simSlot,
          'transport': transport.wireValue,
        },
      );
    } on OmniSimHttpException catch (e) {
      // Older daemon builds expose control routes only; keep event emitted.
      if (e.statusCode != 404) rethrow;
    }
  }

  @override
  Future<void> answer({required String callId}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.answer',
        payload: <String, Object?>{'callId': callId},
      ),
    );
    try {
      await _requestJson(
        'POST',
        '/v1/calls/answer',
        body: <String, Object?>{'call_id': callId},
      );
    } on OmniSimHttpException catch (e) {
      if (e.statusCode != 404) rethrow;
    }
  }

  @override
  Future<void> hangup({required String callId}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.hangup',
        payload: <String, Object?>{'callId': callId},
      ),
    );
    try {
      await _requestJson(
        'POST',
        '/v1/calls/hangup',
        body: <String, Object?>{'call_id': callId},
      );
    } on OmniSimHttpException catch (e) {
      if (e.statusCode != 404) rethrow;
    }
  }

  @override
  Future<void> setMuted({required String callId, required bool muted}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.mute',
        payload: <String, Object?>{'callId': callId, 'muted': muted},
      ),
    );
    try {
      await _requestJson(
        'POST',
        '/v1/calls/mute',
        body: <String, Object?>{'call_id': callId, 'muted': muted},
      );
    } on OmniSimHttpException catch (e) {
      if (e.statusCode != 404) rethrow;
    }
  }

  @override
  Future<void> sendDtmf({required String callId, required String digits}) async {
    _controller.add(
      OmniSimPlatformEvent(
        type: 'call.dtmf',
        payload: <String, Object?>{'callId': callId, 'digits': digits},
      ),
    );
    try {
      await _requestJson(
        'POST',
        '/v1/calls/dtmf',
        body: <String, Object?>{'call_id': callId, 'digits': digits},
      );
    } on OmniSimHttpException catch (e) {
      if (e.statusCode != 404) rethrow;
    }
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
    try {
      await _requestJson(
        'POST',
        '/v1/sms/send',
        body: <String, Object?>{
          'to': to,
          'body': body,
          'sim_slot': simSlot,
          'transport': transport.wireValue,
        },
      );
    } on OmniSimHttpException catch (e) {
      if (e.statusCode != 404) rethrow;
    }
  }

  @override
  Future<void> setTransport({required TransportKind transport}) async {
    _activeTransport = transport;
    _controller.add(
      OmniSimPlatformEvent(
        type: 'transport.changed',
        payload: <String, Object?>{'transport': transport.wireValue},
      ),
    );
  }

  @override
  Future<OmniSimCapabilities> getCapabilities() async {
    try {
      final health = await fetchHealth();
      return OmniSimCapabilities(
        supportsNativeCallKit: false,
        supportsShizukuAudio: false,
        supportsBle: false,
        supportsVoWlan: true,
        supportsRelay: true,
        supportsSip: health['sip_enabled'] != false,
      );
    } on OmniSimHttpException {
      return OmniSimCapabilities(
        supportsNativeCallKit: false,
        supportsShizukuAudio: false,
        supportsBle: _activeTransport == TransportKind.ble,
        supportsVoWlan: false,
        supportsRelay: false,
        supportsSip: false,
      );
    }
  }

  void dispose() {
    _client.close(force: true);
    _controller.close();
  }
}
