// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

/// Supported OmniSIM transport backends matching `protocol/schema/envelope.json`.
enum TransportKind {
  ble('ble', 'BLE'),
  vowlan('vowlan', 'VoWLAN'),
  relay('relay', 'Relay'),
  sip('sip', 'SIP');

  const TransportKind(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static TransportKind fromWire(String value) {
    return TransportKind.values.firstWhere(
      (t) => t.wireValue == value,
      orElse: () => TransportKind.ble,
    );
  }
}

/// Active SIM slot descriptor.
class SimSlot {
  const SimSlot({
    required this.index,
    required this.label,
    required this.carrier,
    this.number = '',
  });

  final int index;
  final String label;
  final String carrier;
  final String number;
}

/// Call history record displayed in the Recents tab.
class CallRecord {
  const CallRecord({
    required this.id,
    required this.name,
    required this.number,
    required this.timestampLabel,
    required this.durationLabel,
    required this.simSlot,
    required this.transport,
    this.isMissed = false,
    this.isIncoming = true,
  });

  final String id;
  final String name;
  final String number;
  final String timestampLabel;
  final String durationLabel;
  final int simSlot;
  final TransportKind transport;
  final bool isMissed;
  final bool isIncoming;
}

/// Extracts a 4-to-8-digit OTP / verification code from SMS text.
///
/// Supports English (`code`, `otp`, `pin`, `verification`), Chinese (`验证码`,
/// `校验码`, `动态码`), and Persian (`کد`, `کد تایید`, `رمز`), including Persian
/// (`۰-۹`) and Arabic-Indic (`٠-٩`) digits.
String? extractOtpCode(String body) {
  if (body.isEmpty) return null;

  final normalized = _normalizeDigits(body);

  // Keyword-adjacent code (preferred to avoid matching dates/amounts/phones).
  final keywordPatterns = <RegExp>[
    // English: "code is 482910", "OTP: 123456", "PIN - 9876"
    RegExp(
      r'(?:verification\s*code|security\s*code|passcode|one[- ]time\s*(?:code|password)|otp|code|pin)\s*(?:is|[:：=\-#])?\s*([0-9]{4,8})\b',
      caseSensitive: false,
    ),
    // English reversed: "482910 is your verification code"
    RegExp(
      r'\b([0-9]{4,8})\s+is\s+(?:your\s+)?(?:verification\s*code|security\s*code|passcode|one[- ]time\s*(?:code|password)|otp|code|pin)\b',
      caseSensitive: false,
    ),
    // Chinese: "您的验证码为123456", "验证码：884210", "校验码 5512"
    RegExp(
      r'(?:验证码|校验码|动态码|动态密码|确认码)[^0-9]{0,12}([0-9]{4,8})(?![0-9])',
    ),
    // Persian: "کد تایید: ۱۲۳۴۵۶", "کد ورود 654321", "رمز یکبار مصرف: 4321"
    RegExp(
      r'(?:کد\s*تایید|کد\s*ورود|رمز\s*یکبار\s*مصرف|کد|رمز)[^0-9]{0,12}([0-9]{4,8})(?![0-9])',
    ),
  ];

  for (final pattern in keywordPatterns) {
    final match = pattern.firstMatch(normalized);
    if (match != null) {
      final candidate = match.group(1);
      if (candidate != null && candidate.length >= 4 && candidate.length <= 8) {
        return candidate;
      }
    }
  }

  return null;
}

String _normalizeDigits(String input) {
  final buffer = StringBuffer();
  for (final rune in input.runes) {
    // Persian digits ۰-۹ (U+06F0..U+06F9)
    if (rune >= 0x06F0 && rune <= 0x06F9) {
      buffer.writeCharCode(0x30 + (rune - 0x06F0));
    } else if (rune >= 0x0660 && rune <= 0x0669) {
      // Arabic-Indic digits ٠-٩ (U+0660..U+0669)
      buffer.writeCharCode(0x30 + (rune - 0x0660));
    } else {
      buffer.writeCharCode(rune);
    }
  }
  return buffer.toString();
}

/// SMS message item displayed in the Messages tab.
class SmsMessage {
  const SmsMessage({
    required this.id,
    required this.sender,
    required this.body,
    required this.timestampLabel,
    required this.simSlot,
    required this.transport,
    this.otpCode,
    this.dedupCount = 1,
    this.dedupNodes = const <String>[],
  });

  final String id;
  final String sender;
  final String body;
  final String timestampLabel;
  final int simSlot;
  final TransportKind transport;
  final String? otpCode;
  final int dedupCount;
  final List<String> dedupNodes;

  /// Explicit OTP code if provided, otherwise dynamically extracted from [body].
  String? get resolvedOtpCode => otpCode ?? extractOtpCode(body);

  /// True when the same message envelope was deduplicated across multiple nodes.
  bool get isDeduplicated => dedupCount > 1;
}

/// Contact entry displayed in the Contacts tab.
class ContactItem {
  const ContactItem({
    required this.id,
    required this.name,
    required this.number,
    this.preferredSim = 0,
  });

  final String id;
  final String name;
  final String number;
  final int preferredSim;
}

/// VoWLAN / Tailscale direct pairing and registration status.
class VoWifiStatus {
  const VoWifiStatus({
    required this.available,
    required this.registered,
    required this.tailscaleEnabled,
    required this.ipv4,
    required this.port,
    required this.pairingCode,
    this.carrierLabel = '',
  });

  final bool available;
  final bool registered;
  final bool tailscaleEnabled;
  final String ipv4;
  final int port;
  final String pairingCode;
  final String carrierLabel;

  VoWifiStatus copyWith({
    bool? available,
    bool? registered,
    bool? tailscaleEnabled,
    String? ipv4,
    int? port,
    String? pairingCode,
    String? carrierLabel,
  }) {
    return VoWifiStatus(
      available: available ?? this.available,
      registered: registered ?? this.registered,
      tailscaleEnabled: tailscaleEnabled ?? this.tailscaleEnabled,
      ipv4: ipv4 ?? this.ipv4,
      port: port ?? this.port,
      pairingCode: pairingCode ?? this.pairingCode,
      carrierLabel: carrierLabel ?? this.carrierLabel,
    );
  }
}

/// eSIM / programmable SIM profile managed via `lpac` (SimAdmin-Enhance concept).
class EsimProfileItem {
  const EsimProfileItem({
    required this.iccid,
    required this.nickname,
    required this.provider,
    required this.enabled,
  });

  final String iccid;
  final String nickname;
  final String provider;
  final bool enabled;

  EsimProfileItem copyWith({
    String? iccid,
    String? nickname,
    String? provider,
    bool? enabled,
  }) {
    return EsimProfileItem(
      iccid: iccid ?? this.iccid,
      nickname: nickname ?? this.nickname,
      provider: provider ?? this.provider,
      enabled: enabled ?? this.enabled,
    );
  }
}

/// Relay / multi-node mesh endpoint descriptor (Madoka concept).
class MeshNodeItem {
  const MeshNodeItem({
    required this.id,
    required this.label,
    required this.url,
    required this.latencyMs,
    required this.active,
  });

  final String id;
  final String label;
  final String url;
  final int latencyMs;
  final bool active;

  MeshNodeItem copyWith({
    String? id,
    String? label,
    String? url,
    int? latencyMs,
    bool? active,
  }) {
    return MeshNodeItem(
      id: id ?? this.id,
      label: label ?? this.label,
      url: url ?? this.url,
      latencyMs: latencyMs ?? this.latencyMs,
      active: active ?? this.active,
    );
  }
}

/// SIP trunk summary configuration for PBX / Debian / OpenWrt bridge nodes.
class SipTrunkConfig {
  const SipTrunkConfig({
    required this.server,
    required this.user,
    required this.enabled,
  });

  final String server;
  final String user;
  final bool enabled;

  SipTrunkConfig copyWith({
    String? server,
    String? user,
    bool? enabled,
  }) {
    return SipTrunkConfig(
      server: server ?? this.server,
      user: user ?? this.user,
      enabled: enabled ?? this.enabled,
    );
  }
}

/// App-level network routing mode matching `omnisim-sip-server`.
enum NetworkMode {
  auto('auto', 'Auto'),
  wifiOnly('wifi_only', 'Wi-Fi'),
  cellularOnly('cellular_only', 'Cellular'),
  hotspotLan('hotspot_lan', 'Hotspot');

  const NetworkMode(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static NetworkMode fromWire(String value) {
    return NetworkMode.values.firstWhere(
      (m) => m.wireValue == value,
      orElse: () => NetworkMode.auto,
    );
  }
}

/// Home device registered on the optional local SIP registrar for parallel ring.
class LocalSipDevice {
  const LocalSipDevice({
    required this.deviceId,
    required this.label,
    required this.endpoint,
    required this.ringing,
    required this.online,
  });

  final String deviceId;
  final String label;
  final String endpoint;
  final bool ringing;
  final bool online;

  LocalSipDevice copyWith({
    String? deviceId,
    String? label,
    String? endpoint,
    bool? ringing,
    bool? online,
  }) {
    return LocalSipDevice(
      deviceId: deviceId ?? this.deviceId,
      label: label ?? this.label,
      endpoint: endpoint ?? this.endpoint,
      ringing: ringing ?? this.ringing,
      online: online ?? this.online,
    );
  }
}

/// Upstream interface used when sharing the device hotspot.
enum HotspotUpstream {
  cellular('cellular', 'Cellular'),
  wifiBridge('wifi_bridge', 'Wi-Fi Bridge'),
  auto('auto', 'Auto');

  const HotspotUpstream(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static HotspotUpstream fromWire(String value) {
    return HotspotUpstream.values.firstWhere(
      (u) => u.wireValue == value,
      orElse: () => HotspotUpstream.auto,
    );
  }
}

/// Supported device VPN controller backends (WebUI / REST API).
enum VpnBackendKind {
  clashMihomo('clash_mihomo', 'Clash / mihomo'),
  v2rayXray('v2ray_xray', 'V2Ray / Xray'),
  customWebUi('custom_webui', 'Custom WebUI');

  const VpnBackendKind(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static VpnBackendKind fromWire(String value) {
    return VpnBackendKind.values.firstWhere(
      (b) => b.wireValue == value,
      orElse: () => VpnBackendKind.clashMihomo,
    );
  }
}

/// Device role within an OmniSIM pairing topology (matches `omnisim-core::pairing`).
enum DeviceRole {
  simHolder('sim_holder', 'SIM Holder'),
  primary('primary', 'Primary'),
  client('client', 'Client');

  const DeviceRole(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static DeviceRole? tryFromWire(String value) {
    for (final role in DeviceRole.values) {
      if (role.wireValue == value) return role;
    }
    return null;
  }

  static DeviceRole fromWire(String value) {
    return tryFromWire(value) ?? DeviceRole.client;
  }
}

/// Where the active SIP registrar / server runs.
enum SipServerMode {
  localSimHolder('local_sim_holder', 'Local SimHolder'),
  externalPbx('external_pbx', 'External PBX'),
  relayFallback('relay_fallback', 'Cloud Relay');

  const SipServerMode(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static SipServerMode fromWire(String value) {
    return SipServerMode.values.firstWhere(
      (m) => m.wireValue == value,
      orElse: () => SipServerMode.localSimHolder,
    );
  }
}

/// Parsed representation of an `omnisim://pair?...` link matching `omnisim-core`.
class PairingBundle {
  const PairingBundle({
    required this.host,
    required this.port,
    required this.code,
    required this.role,
    required this.deviceId,
    required this.pubkeyB64,
    required this.token,
    required this.expiresAtMs,
    this.sipListen,
  });

  final String host;
  final int port;
  final String code;
  final DeviceRole role;
  final String deviceId;
  final String pubkeyB64;
  final String token;
  final int expiresAtMs;
  final String? sipListen;
}

/// Serializes [bundle] into an `omnisim://pair?...` URI.
String buildPairingUri(PairingBundle bundle) {
  final params = <String, String>{
    'host': bundle.host,
    'port': '${bundle.port}',
    'code': bundle.code,
    'role': bundle.role.wireValue,
    'device_id': bundle.deviceId,
    'pubkey_b64': bundle.pubkeyB64,
    'token': bundle.token,
    'expires_at_ms': '${bundle.expiresAtMs}',
    if (bundle.sipListen != null && bundle.sipListen!.isNotEmpty)
      'sip_listen': bundle.sipListen!,
  };
  return Uri(scheme: 'omnisim', host: 'pair', queryParameters: params).toString();
}

/// Parses an `omnisim://pair?...` URI into a [PairingBundle].
///
/// Throws a [FormatException] when the scheme, host, required fields, port,
/// 6-digit code, or role are invalid.
PairingBundle parsePairingUri(String rawUri) {
  final uri = Uri.tryParse(rawUri.trim());
  if (uri == null || uri.scheme != 'omnisim' || uri.host != 'pair') {
    throw const FormatException('Invalid pairing URI scheme or host');
  }

  final q = uri.queryParameters;
  String requireField(String key) {
    final value = q[key];
    if (value == null || value.isEmpty) {
      throw FormatException('Missing required pairing field: $key');
    }
    return value;
  }

  final host = requireField('host');
  final portRaw = requireField('port');
  final port = int.tryParse(portRaw);
  if (port == null || port < 1 || port > 65535) {
    throw const FormatException('Invalid pairing port');
  }

  final code = requireField('code');
  if (!RegExp(r'^\d{6}$').hasMatch(code)) {
    throw const FormatException('Pairing code must be exactly 6 ASCII digits');
  }

  final roleRaw = requireField('role');
  final role = DeviceRole.tryFromWire(roleRaw);
  if (role == null) {
    throw FormatException('Invalid device role: $roleRaw');
  }

  final deviceId = requireField('device_id');
  final pubkeyB64 = requireField('pubkey_b64');
  final token = requireField('token');
  final expiresRaw = requireField('expires_at_ms');
  final expiresAtMs = int.tryParse(expiresRaw);
  if (expiresAtMs == null || expiresAtMs < 0) {
    throw const FormatException('Invalid expires_at_ms value');
  }

  final sipListen = q['sip_listen'];
  return PairingBundle(
    host: host,
    port: port,
    code: code,
    role: role,
    deviceId: deviceId,
    pubkeyB64: pubkeyB64,
    token: token,
    expiresAtMs: expiresAtMs,
    sipListen: (sipListen != null && sipListen.isNotEmpty) ? sipListen : null,
  );
}

/// Cross-device forwarded app notification aggregated from linked peers.
class AggregatedNotification {
  const AggregatedNotification({
    required this.id,
    required this.packageName,
    required this.appLabel,
    required this.title,
    required this.text,
    required this.sourceDeviceId,
    required this.canReply,
    required this.tsMs,
    this.replyKey,
  });

  final String id;
  final String packageName;
  final String appLabel;
  final String title;
  final String text;
  final String sourceDeviceId;
  final bool canReply;
  final String? replyKey;
  final int tsMs;

  AggregatedNotification copyWith({
    String? id,
    String? packageName,
    String? appLabel,
    String? title,
    String? text,
    String? sourceDeviceId,
    bool? canReply,
    String? replyKey,
    int? tsMs,
  }) {
    return AggregatedNotification(
      id: id ?? this.id,
      packageName: packageName ?? this.packageName,
      appLabel: appLabel ?? this.appLabel,
      title: title ?? this.title,
      text: text ?? this.text,
      sourceDeviceId: sourceDeviceId ?? this.sourceDeviceId,
      canReply: canReply ?? this.canReply,
      replyKey: replyKey ?? this.replyKey,
      tsMs: tsMs ?? this.tsMs,
    );
  }
}

/// Per-slot SIM radio & registration state (matches `omnisim-core::sim_guard`).
class SimSlotState {
  const SimSlotState({
    required this.slot,
    required this.label,
    this.phoneNumber,
    this.iccid,
    required this.active,
    required this.registered,
    this.imsRegistered = false,
    this.wifiCalling = false,
    this.signalDbm,
    this.rat = 'LTE',
  });

  final int slot;
  final String label;
  final String? phoneNumber;
  final String? iccid;
  final bool active;
  final bool registered;
  final bool imsRegistered;
  final bool wifiCalling;
  final int? signalDbm;
  final String rat;

  SimSlotState copyWith({
    int? slot,
    String? label,
    String? phoneNumber,
    String? iccid,
    bool? active,
    bool? registered,
    bool? imsRegistered,
    bool? wifiCalling,
    int? signalDbm,
    String? rat,
  }) {
    return SimSlotState(
      slot: slot ?? this.slot,
      label: label ?? this.label,
      phoneNumber: phoneNumber ?? this.phoneNumber,
      iccid: iccid ?? this.iccid,
      active: active ?? this.active,
      registered: registered ?? this.registered,
      imsRegistered: imsRegistered ?? this.imsRegistered,
      wifiCalling: wifiCalling ?? this.wifiCalling,
      signalDbm: signalDbm ?? this.signalDbm,
      rat: rat ?? this.rat,
    );
  }
}

/// Android OEM ROM family for keep-alive deep-link guidance (PhoneLink parity).
enum OemBrand {
  xiaomi('xiaomi', 'Xiaomi / HyperOS'),
  huawei('huawei', 'Huawei / HarmonyOS'),
  honor('honor', 'Honor / MagicOS'),
  oppo('oppo', 'OPPO / OnePlus / realme'),
  vivo('vivo', 'vivo / iQOO'),
  samsung('samsung', 'Samsung / OneUI'),
  meizu('meizu', 'Meizu / Flyme'),
  aosp('aosp', 'AOSP / Pixel');

  const OemBrand(this.wireValue, this.label);
  final String wireValue;
  final String label;

  static OemBrand detect(String manufacturer, {String brand = ''}) {
    final m = '$manufacturer $brand'.toLowerCase();
    if (m.contains('xiaomi') || m.contains('redmi') || m.contains('poco')) {
      return OemBrand.xiaomi;
    }
    if (m.contains('huawei')) return OemBrand.huawei;
    if (m.contains('honor')) return OemBrand.honor;
    if (m.contains('oppo') || m.contains('oneplus') || m.contains('realme')) {
      return OemBrand.oppo;
    }
    if (m.contains('vivo') || m.contains('iqoo')) return OemBrand.vivo;
    if (m.contains('samsung')) return OemBrand.samsung;
    if (m.contains('meizu')) return OemBrand.meizu;
    return OemBrand.aosp;
  }
}

/// 4-item OEM keep-alive readiness checklist (PhoneLink parity).
class KeepAliveChecklist {
  const KeepAliveChecklist({
    this.batteryUnrestricted = true,
    this.autoStart = false,
    this.lockScreenOverlay = true,
    this.fullScreenCallNotification = true,
  });

  final bool batteryUnrestricted;
  final bool autoStart;
  final bool lockScreenOverlay;
  final bool fullScreenCallNotification;

  int get completedCount =>
      (batteryUnrestricted ? 1 : 0) +
      (autoStart ? 1 : 0) +
      (lockScreenOverlay ? 1 : 0) +
      (fullScreenCallNotification ? 1 : 0);

  KeepAliveChecklist copyWith({
    bool? batteryUnrestricted,
    bool? autoStart,
    bool? lockScreenOverlay,
    bool? fullScreenCallNotification,
  }) {
    return KeepAliveChecklist(
      batteryUnrestricted: batteryUnrestricted ?? this.batteryUnrestricted,
      autoStart: autoStart ?? this.autoStart,
      lockScreenOverlay: lockScreenOverlay ?? this.lockScreenOverlay,
      fullScreenCallNotification:
          fullScreenCallNotification ?? this.fullScreenCallNotification,
    );
  }
}

/// Top-level immutable UI state for the OmniSIM Bridge client.
class OmniSimBridgeState {
  const OmniSimBridgeState({
    required this.isConnected,
    required this.activeSim,
    required this.activeTransport,
    required this.pinningEnabled,
    required this.relayEndpoint,
    required this.sipDomain,
    required this.simSlots,
    required this.recents,
    required this.messages,
    required this.contacts,
    this.voWifiStatus = const VoWifiStatus(
      available: false,
      registered: false,
      tailscaleEnabled: false,
      ipv4: '',
      port: 0,
      pairingCode: '',
    ),
    this.lpacAvailable = false,
    this.esimProfiles = const <EsimProfileItem>[],
    this.meshNodes = const <MeshNodeItem>[],
    this.sipTrunk = const SipTrunkConfig(
      server: '',
      user: '',
      enabled: false,
    ),
    this.sipEnabled = true,
    this.wifiSipSync = true,
    this.hotspotActive = false,
    this.hotspotUpstream = HotspotUpstream.auto,
    this.networkMode = NetworkMode.auto,
    this.localSipDevices = const <LocalSipDevice>[],
    this.vpnEnabled = false,
    this.vpnBackend = VpnBackendKind.clashMihomo,
    this.vpnControllerUrl = 'http://127.0.0.1:9090',
    this.notificationsEnabled = true,
    this.notifications = const <AggregatedNotification>[],
    this.deviceRole = DeviceRole.primary,
    this.sipServerMode = SipServerMode.localSimHolder,
    this.localSipListenAddr = '0.0.0.0:5060',
    this.blockInactiveSimOutbound = true,
    this.oemBrand = OemBrand.xiaomi,
    this.keepAliveChecklist = const KeepAliveChecklist(),
  });

  final bool isConnected;
  final int activeSim;
  final TransportKind activeTransport;
  final bool pinningEnabled;
  final String relayEndpoint;
  final String sipDomain;
  final List<SimSlotState> simSlots;
  final List<CallRecord> recents;
  final List<SmsMessage> messages;
  final List<ContactItem> contacts;
  final VoWifiStatus voWifiStatus;
  final bool lpacAvailable;
  final List<EsimProfileItem> esimProfiles;
  final List<MeshNodeItem> meshNodes;
  final SipTrunkConfig sipTrunk;
  final bool sipEnabled;
  final bool wifiSipSync;
  final bool hotspotActive;
  final HotspotUpstream hotspotUpstream;
  final NetworkMode networkMode;
  final List<LocalSipDevice> localSipDevices;
  final bool vpnEnabled;
  final VpnBackendKind vpnBackend;
  final String vpnControllerUrl;
  final bool notificationsEnabled;
  final List<AggregatedNotification> notifications;
  final DeviceRole deviceRole;
  final SipServerMode sipServerMode;
  final String localSipListenAddr;
  final bool blockInactiveSimOutbound;
  final OemBrand oemBrand;
  final KeepAliveChecklist keepAliveChecklist;

  /// Returns the [SimSlotState] matching [slot], or `null` if unknown.
  SimSlotState? simSlotState(int slot) {
    for (final s in simSlots) {
      if (s.slot == slot) return s;
    }
    return null;
  }

  OmniSimBridgeState copyWith({
    bool? isConnected,
    int? activeSim,
    TransportKind? activeTransport,
    bool? pinningEnabled,
    String? relayEndpoint,
    String? sipDomain,
    List<SimSlotState>? simSlots,
    VoWifiStatus? voWifiStatus,
    bool? lpacAvailable,
    List<EsimProfileItem>? esimProfiles,
    List<MeshNodeItem>? meshNodes,
    SipTrunkConfig? sipTrunk,
    bool? sipEnabled,
    bool? wifiSipSync,
    bool? hotspotActive,
    HotspotUpstream? hotspotUpstream,
    NetworkMode? networkMode,
    List<LocalSipDevice>? localSipDevices,
    bool? vpnEnabled,
    VpnBackendKind? vpnBackend,
    String? vpnControllerUrl,
    bool? notificationsEnabled,
    List<AggregatedNotification>? notifications,
    DeviceRole? deviceRole,
    SipServerMode? sipServerMode,
    String? localSipListenAddr,
    bool? blockInactiveSimOutbound,
    OemBrand? oemBrand,
    KeepAliveChecklist? keepAliveChecklist,
  }) {
    return OmniSimBridgeState(
      isConnected: isConnected ?? this.isConnected,
      activeSim: activeSim ?? this.activeSim,
      activeTransport: activeTransport ?? this.activeTransport,
      pinningEnabled: pinningEnabled ?? this.pinningEnabled,
      relayEndpoint: relayEndpoint ?? this.relayEndpoint,
      sipDomain: sipDomain ?? this.sipDomain,
      simSlots: simSlots ?? this.simSlots,
      recents: recents,
      messages: messages,
      contacts: contacts,
      voWifiStatus: voWifiStatus ?? this.voWifiStatus,
      lpacAvailable: lpacAvailable ?? this.lpacAvailable,
      esimProfiles: esimProfiles ?? this.esimProfiles,
      meshNodes: meshNodes ?? this.meshNodes,
      sipTrunk: sipTrunk ?? this.sipTrunk,
      sipEnabled: sipEnabled ?? this.sipEnabled,
      wifiSipSync: wifiSipSync ?? this.wifiSipSync,
      hotspotActive: hotspotActive ?? this.hotspotActive,
      hotspotUpstream: hotspotUpstream ?? this.hotspotUpstream,
      networkMode: networkMode ?? this.networkMode,
      localSipDevices: localSipDevices ?? this.localSipDevices,
      vpnEnabled: vpnEnabled ?? this.vpnEnabled,
      vpnBackend: vpnBackend ?? this.vpnBackend,
      vpnControllerUrl: vpnControllerUrl ?? this.vpnControllerUrl,
      notificationsEnabled: notificationsEnabled ?? this.notificationsEnabled,
      notifications: notifications ?? this.notifications,
      deviceRole: deviceRole ?? this.deviceRole,
      sipServerMode: sipServerMode ?? this.sipServerMode,
      localSipListenAddr: localSipListenAddr ?? this.localSipListenAddr,
      blockInactiveSimOutbound:
          blockInactiveSimOutbound ?? this.blockInactiveSimOutbound,
      oemBrand: oemBrand ?? this.oemBrand,
      keepAliveChecklist: keepAliveChecklist ?? this.keepAliveChecklist,
    );
  }

  static OmniSimBridgeState demo() {
    return const OmniSimBridgeState(
      isConnected: true,
      activeSim: 0,
      activeTransport: TransportKind.ble,
      pinningEnabled: true,
      relayEndpoint: 'https://relay.omnisim.example/v1',
      sipDomain: 'pbx.local',
      hotspotUpstream: HotspotUpstream.auto,
      vpnEnabled: false,
      vpnBackend: VpnBackendKind.clashMihomo,
      vpnControllerUrl: 'http://127.0.0.1:9090',
      notificationsEnabled: true,
      notifications: [
        AggregatedNotification(
          id: 'n1',
          packageName: 'com.tencent.mm',
          appLabel: 'WeChat',
          title: 'Lin Wei',
          text: 'Did you land yet?',
          sourceDeviceId: 'pixel-9-holder',
          canReply: true,
          replyKey: '0|com.tencent.mm|1001|null|10234',
          tsMs: 1798000100000,
        ),
        AggregatedNotification(
          id: 'n2',
          packageName: 'org.telegram.messenger',
          appLabel: 'Telegram',
          title: 'Ops Group',
          text: 'Gateway node restarted cleanly.',
          sourceDeviceId: 'redmi-sim-node',
          canReply: true,
          replyKey: '0|org.telegram.messenger|2042|null|10251',
          tsMs: 1798000050000,
        ),
      ],
      deviceRole: DeviceRole.primary,
      sipServerMode: SipServerMode.localSimHolder,
      localSipListenAddr: '0.0.0.0:5060',
      sipEnabled: true,
      wifiSipSync: true,
      hotspotActive: false,
      networkMode: NetworkMode.auto,
      localSipDevices: [
        LocalSipDevice(
          deviceId: 'desk-phone-01',
          label: 'Living Room Desk',
          endpoint: 'sip:1001@192.168.1.42:5060',
          ringing: false,
          online: true,
        ),
        LocalSipDevice(
          deviceId: 'tablet-kitchen',
          label: 'Kitchen Tablet',
          endpoint: 'sip:1002@192.168.1.57:5060',
          ringing: false,
          online: true,
        ),
        LocalSipDevice(
          deviceId: 'laptop-study',
          label: 'Study Laptop',
          endpoint: 'sip:1003@100.64.12.19:5060',
          ringing: false,
          online: false,
        ),
      ],
      voWifiStatus: VoWifiStatus(
        available: true,
        registered: true,
        tailscaleEnabled: true,
        ipv4: '100.64.12.8',
        port: 5060,
        pairingCode: '482910',
        carrierLabel: 'Carrier A · VoWiFi',
      ),
      lpacAvailable: true,
      esimProfiles: [
        EsimProfileItem(
          iccid: '89014103211118510720',
          nickname: 'Travel US',
          provider: 'OpenEUICC · EC20',
          enabled: true,
        ),
        EsimProfileItem(
          iccid: '89860089162044510991',
          nickname: 'Backup CN',
          provider: 'lpac · OpenWrt',
          enabled: false,
        ),
      ],
      meshNodes: [
        MeshNodeItem(
          id: 'node-us',
          label: 'Home Debian (EC20)',
          url: 'https://relay-us.omnisim.example/v1',
          latencyMs: 38,
          active: true,
        ),
        MeshNodeItem(
          id: 'node-jp',
          label: 'Edge OpenWrt (Tokyo)',
          url: 'https://relay-jp.omnisim.example/v1',
          latencyMs: 112,
          active: false,
        ),
      ],
      sipTrunk: SipTrunkConfig(
        server: 'sip.pbx.local:5061',
        user: '1001',
        enabled: true,
      ),
      simSlots: [
        SimSlotState(
          slot: 0,
          label: 'SIM 1',
          phoneNumber: '+1 555 010 0001',
          iccid: '89014103211118510720',
          active: true,
          registered: true,
          imsRegistered: true,
          wifiCalling: true,
          signalDbm: -85,
          rat: '5G',
        ),
        SimSlotState(
          slot: 1,
          label: 'SIM 2',
          phoneNumber: '+1 555 010 0002',
          iccid: '89860089162044510991',
          active: false,
          registered: false,
          imsRegistered: false,
          wifiCalling: false,
          signalDbm: null,
          rat: 'No Service',
        ),
      ],
      recents: [
        CallRecord(
          id: 'c1',
          name: 'Alice Chen',
          number: '+1 555 201 8842',
          timestampLabel: '10:42 AM',
          durationLabel: '03:18',
          simSlot: 0,
          transport: TransportKind.ble,
          isIncoming: true,
        ),
        CallRecord(
          id: 'c2',
          name: 'Unknown',
          number: '+1 555 909 1120',
          timestampLabel: 'Yesterday',
          durationLabel: '00:00',
          simSlot: 1,
          transport: TransportKind.relay,
          isMissed: true,
          isIncoming: true,
        ),
      ],
      messages: [
        SmsMessage(
          id: 'm1',
          sender: 'Bank Auth',
          body: 'Your one-time verification code is 482910. Expires in 5 minutes.',
          timestampLabel: '11:05 AM',
          simSlot: 0,
          transport: TransportKind.ble,
          dedupCount: 2,
          dedupNodes: <String>['node-us', 'node-jp'],
        ),
        SmsMessage(
          id: 'm2',
          sender: 'Cloud Auth',
          body: '您的验证码为 739204，5分钟内有效。',
          timestampLabel: '10:18 AM',
          simSlot: 1,
          transport: TransportKind.relay,
        ),
        SmsMessage(
          id: 'm3',
          sender: 'Alice Chen',
          body: 'Are we still on for the call at 3 PM?',
          timestampLabel: '9:14 AM',
          simSlot: 1,
          transport: TransportKind.vowlan,
        ),
      ],
      contacts: [
        ContactItem(id: 'u1', name: 'Alice Chen', number: '+1 555 201 8842', preferredSim: 0),
        ContactItem(id: 'u2', name: 'Marcus Patel', number: '+1 555 304 5519', preferredSim: 1),
        ContactItem(id: 'u3', name: 'Office PBX', number: '1001', preferredSim: 0),
      ],
    );
  }
}
