// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'models/omnisim_models.dart';
import 'services/http_omnisim_platform.dart';
import 'services/omnisim_platform.dart';

void main() {
  runApp(const OmniSimApp());
}

class OmniSimApp extends StatelessWidget {
  const OmniSimApp({
    super.key,
    this.platform,
    this.fontFamily,
    this.fontFamilyFallback,
  });

  final OmniSimPlatform? platform;
  final String? fontFamily;
  final List<String>? fontFamilyFallback;

  @override
  Widget build(BuildContext context) {
    const seedColor = Color(0xFF5C9BFF);
    const darkScaffold = Color(0xFF0B0F17);
    const darkSurface = Color(0xFF131A26);
    const darkBorder = Color(0xFF222E42);

    final darkScheme = ColorScheme.fromSeed(
      seedColor: seedColor,
      brightness: Brightness.dark,
      surface: darkSurface,
    );
    final baseDarkTextTheme = ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: darkScheme,
    ).textTheme;
    final darkTextTheme = (fontFamily != null || fontFamilyFallback != null)
        ? baseDarkTextTheme.apply(
            fontFamily: fontFamily,
            fontFamilyFallback: fontFamilyFallback,
          )
        : baseDarkTextTheme;

    final darkTheme = ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      colorScheme: darkScheme,
      fontFamily: fontFamily,
      fontFamilyFallback: fontFamilyFallback,
      textTheme: darkTextTheme,
      scaffoldBackgroundColor: darkScaffold,
      appBarTheme: AppBarTheme(
        backgroundColor: darkScaffold,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        titleTextStyle: TextStyle(
          fontFamily: fontFamily,
          fontFamilyFallback: fontFamilyFallback,
          fontSize: 20,
          fontWeight: FontWeight.w700,
          letterSpacing: -0.3,
          color: Colors.white,
        ),
      ),
      cardTheme: CardThemeData(
        color: darkSurface,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: darkBorder, width: 1),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: const Color(0xFF0E141F),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(12),
          borderSide: const BorderSide(color: Color(0xFF263349)),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(12),
          borderSide: const BorderSide(color: Color(0xFF263349)),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(12),
          borderSide: const BorderSide(color: seedColor, width: 1.5),
        ),
      ),
      navigationBarTheme: const NavigationBarThemeData(
        backgroundColor: Color(0xFF0E131D),
        indicatorColor: Color(0xFF223552),
        surfaceTintColor: Colors.transparent,
        height: 68,
      ),
      snackBarTheme: SnackBarThemeData(
        behavior: SnackBarBehavior.floating,
        backgroundColor: const Color(0xFF1B2434),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
        ),
      ),
    );

    return MaterialApp(
      title: 'OmniSIM Bridge',
      debugShowCheckedModeBanner: false,
      themeMode: ThemeMode.dark,
      theme: darkTheme,
      darkTheme: darkTheme,
      home: OmniSimHomeScreen(platform: platform),
    );
  }
}

class OmniSimHomeScreen extends StatefulWidget {
  const OmniSimHomeScreen({super.key, this.platform});

  final OmniSimPlatform? platform;

  @override
  State<OmniSimHomeScreen> createState() => _OmniSimHomeScreenState();
}

class _OmniSimHomeScreenState extends State<OmniSimHomeScreen> {
  late final OmniSimPlatform _platform;
  int _selectedIndex = 0;
  String _dialBuffer = '';
  String _contactQuery = '';
  OmniSimBridgeState _state = OmniSimBridgeState.demo();
  late final TextEditingController _ipv4Controller;
  late final TextEditingController _portController;
  late final TextEditingController _pairingCodeController;
  late final TextEditingController _pairingLinkController;
  late final TextEditingController _daemonUrlController;
  bool _daemonSyncing = false;
  String _daemonStatus = 'Not synced';
  bool _spamShieldEnabled = true;
  bool _hapticsEnabled = true;

  void _hapticSelection() {
    if (_hapticsEnabled) HapticFeedback.selectionClick();
  }

  void _hapticLight() {
    if (_hapticsEnabled) HapticFeedback.lightImpact();
  }

  @override
  void initState() {
    super.initState();
    _platform = widget.platform ?? MockOmniSimPlatform();
    _ipv4Controller = TextEditingController(text: _state.voWifiStatus.ipv4);
    _portController = TextEditingController(
      text: _state.voWifiStatus.port > 0 ? '${_state.voWifiStatus.port}' : '',
    );
    _pairingCodeController =
        TextEditingController(text: _state.voWifiStatus.pairingCode);
    _pairingLinkController = TextEditingController();
    _daemonUrlController = TextEditingController(text: 'http://127.0.0.1:8787');
  }

  @override
  void dispose() {
    _ipv4Controller.dispose();
    _portController.dispose();
    _pairingCodeController.dispose();
    _pairingLinkController.dispose();
    _daemonUrlController.dispose();
    super.dispose();
  }

  void _appendDigit(String digit) {
    setState(() => _dialBuffer += digit);
  }

  void _backspace() {
    if (_dialBuffer.isEmpty) return;
    setState(() => _dialBuffer = _dialBuffer.substring(0, _dialBuffer.length - 1));
  }

  Future<void> _placeCall(String number) async {
    if (number.isEmpty) return;
    final slotState = _state.simSlotState(_state.activeSim);
    if (_state.blockInactiveSimOutbound &&
        (slotState == null || !slotState.active || !slotState.registered)) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            'Blocked: SIM ${_state.activeSim + 1} is inactive — preventing silent fallback charge',
          ),
        ),
      );
      return;
    }
    await _platform.dial(
      number: number,
      simSlot: _state.activeSim,
      transport: _state.activeTransport,
    );
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          'Dialing $number via SIM ${_state.activeSim + 1} (${_state.activeTransport.label})',
        ),
      ),
    );
  }

  Future<void> _triggerLockScreenCallSelfTest() async {
    await _platform.answer(callId: 'self-test-5s');
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text('Incoming call self-test armed (5s)'),
      ),
    );
  }

  Future<void> _switchTransport(TransportKind transport) async {
    setState(() => _state = _state.copyWith(activeTransport: transport));
    await _platform.setTransport(transport: transport);
  }

  Future<void> _sendQuickSms(String to, String body) async {
    await _platform.sendSms(
      to: to,
      body: body,
      simSlot: _state.activeSim,
      transport: _state.activeTransport,
    );
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('SMS queued to $to')),
    );
  }

  Future<void> _syncWithDaemon() async {
    final url = _daemonUrlController.text.trim();
    if (url.isEmpty) {
      setState(() => _daemonStatus = 'Error: Enter a daemon URL');
      return;
    }
    setState(() {
      _daemonSyncing = true;
      _daemonStatus = 'Connecting to $url...';
    });

    final client = HttpOmniSimPlatform(baseUrl: url);
    try {
      final health = await client.fetchHealth();
      final remoteState = await client.fetchState();
      if (!mounted) return;
      final sipEnabled = remoteState['sip_enabled'] is bool
          ? remoteState['sip_enabled']! as bool
          : _state.sipEnabled;
      final sipListen = remoteState['sip_listen'] is String
          ? remoteState['sip_listen']! as String
          : _state.localSipListenAddr;
      final networkModeRaw = remoteState['network_mode']?.toString();
      final networkMode = switch (networkModeRaw) {
        'wifi' || 'wifi_only' => NetworkMode.wifiOnly,
        'cellular' || 'cellular_only' => NetworkMode.cellularOnly,
        'hotspot' || 'hotspot_lan' => NetworkMode.hotspotLan,
        'auto' => NetworkMode.auto,
        _ => _state.networkMode,
      };
      setState(() {
        _daemonStatus = 'Connected · ${health['status'] ?? 'ok'}';
        _state = _state.copyWith(
          isConnected: true,
          sipEnabled: sipEnabled,
          localSipListenAddr: sipListen,
          networkMode: networkMode,
        );
      });
    } on OmniSimHttpException catch (e) {
      if (!mounted) return;
      setState(() => _daemonStatus = 'Error: ${e.message}');
    } finally {
      client.dispose();
      if (mounted) {
        setState(() => _daemonSyncing = false);
      }
    }
  }

  void _applyVoWifiPairing() {
    final ipv4 = _ipv4Controller.text.trim();
    final port = int.tryParse(_portController.text.trim()) ?? 0;
    final code = _pairingCodeController.text.trim();
    final ipv4Regex = RegExp(
      r'^(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)$',
    );
    final codeRegex = RegExp(r'^\d{6}$');

    if (!ipv4Regex.hasMatch(ipv4) || port < 1 || port > 65535 || !codeRegex.hasMatch(code)) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Enter a valid IPv4, port (1-65535), and 6-digit code'),
        ),
      );
      return;
    }

    setState(() {
      _state = _state.copyWith(
        voWifiStatus: _state.voWifiStatus.copyWith(
          available: true,
          registered: true,
          ipv4: ipv4,
          port: port,
          pairingCode: code,
        ),
      );
    });
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('VoWLAN pairing updated: $ipv4:$port')),
    );
  }

  void _importPairingLink() {
    final raw = _pairingLinkController.text.trim();
    try {
      final bundle = parsePairingUri(raw);
      _ipv4Controller.text = bundle.host;
      _portController.text = '${bundle.port}';
      _pairingCodeController.text = bundle.code;
      setState(() {
        _state = _state.copyWith(
          deviceRole: bundle.role,
          voWifiStatus: _state.voWifiStatus.copyWith(
            available: true,
            registered: true,
            ipv4: bundle.host,
            port: bundle.port,
            pairingCode: bundle.code,
          ),
          localSipListenAddr: bundle.sipListen ?? _state.localSipListenAddr,
        );
      });
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            'Imported pairing link: ${bundle.host}:${bundle.port} (${bundle.role.label})',
          ),
        ),
      );
    } on FormatException catch (e) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text('Invalid pairing link: ${e.message}')),
      );
    }
  }

  void _copyPairingLink() {
    final voWifi = _state.voWifiStatus;
    final bundle = PairingBundle(
      host: voWifi.ipv4.isEmpty ? '127.0.0.1' : voWifi.ipv4,
      port: voWifi.port > 0 ? voWifi.port : 5060,
      code: RegExp(r'^\d{6}$').hasMatch(voWifi.pairingCode)
          ? voWifi.pairingCode
          : '000000',
      role: _state.deviceRole,
      deviceId: 'omnisim-client',
      pubkeyB64: 'DEMO_PUBKEY_B64',
      token: 'demo-token',
      expiresAtMs: DateTime.now().millisecondsSinceEpoch + 300000,
      sipListen: _state.sipServerMode == SipServerMode.localSimHolder
          ? _state.localSipListenAddr
          : null,
    );
    final uri = buildPairingUri(bundle);
    _pairingLinkController.text = uri;
    Clipboard.setData(ClipboardData(text: uri));
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('Pairing link copied to clipboard')),
    );
  }

  void _selectMeshNode(String nodeId) {
    MeshNodeItem? chosen;
    final updated = _state.meshNodes.map((node) {
      final isTarget = node.id == nodeId;
      if (isTarget) chosen = node;
      return node.copyWith(active: isTarget);
    }).toList();

    setState(() {
      _state = _state.copyWith(
        meshNodes: updated,
        relayEndpoint: chosen?.url ?? _state.relayEndpoint,
      );
    });
  }

  void _toggleEsimProfile(String iccid, bool enabled) {
    final updated = _state.esimProfiles.map((profile) {
      if (profile.iccid == iccid) {
        return profile.copyWith(enabled: enabled);
      }
      return profile;
    }).toList();
    setState(() => _state = _state.copyWith(esimProfiles: updated));
  }

  void _toggleSipTrunk(bool enabled) {
    setState(
      () => _state = _state.copyWith(
        sipTrunk: _state.sipTrunk.copyWith(enabled: enabled),
      ),
    );
  }

  Future<void> _showAddEsimProfileDialog() async {
    final nicknameCtrl = TextEditingController();
    final providerCtrl = TextEditingController(text: 'lpac · OpenWrt');
    final iccidCtrl = TextEditingController();

    final created = await showDialog<EsimProfileItem>(
      context: context,
      builder: (ctx) {
        return AlertDialog(
          title: const Text('Add eSIM Profile'),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: nicknameCtrl,
                decoration: const InputDecoration(
                  labelText: 'Nickname',
                  hintText: 'Work EU',
                  isDense: true,
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: providerCtrl,
                decoration: const InputDecoration(
                  labelText: 'Provider / Backend',
                  isDense: true,
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: iccidCtrl,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(
                  labelText: 'ICCID',
                  hintText: '89012345678901234567',
                  isDense: true,
                ),
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(ctx).pop(),
              child: const Text('Cancel'),
            ),
            FilledButton(
              onPressed: () {
                final nickname = nicknameCtrl.text.trim();
                final iccid = iccidCtrl.text.trim();
                if (nickname.isEmpty || iccid.isEmpty) return;
                Navigator.of(ctx).pop(
                  EsimProfileItem(
                    iccid: iccid,
                    nickname: nickname,
                    provider: providerCtrl.text.trim().isEmpty
                        ? 'lpac'
                        : providerCtrl.text.trim(),
                    enabled: true,
                  ),
                );
              },
              child: const Text('Add'),
            ),
          ],
        );
      },
    );

    nicknameCtrl.dispose();
    providerCtrl.dispose();
    iccidCtrl.dispose();

    if (created == null || !mounted) return;
    setState(() {
      _state = _state.copyWith(
        esimProfiles: <EsimProfileItem>[..._state.esimProfiles, created],
      );
    });
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Added eSIM profile: ${created.nickname}')),
    );
  }

  @override
  Widget build(BuildContext context) {
    final pages = [
      _buildKeypadTab(),
      _buildMessagesTab(),
      _buildRecentsTab(),
      _buildContactsTab(),
      _buildLinkTab(),
    ];

    return Scaffold(
      appBar: AppBar(
        backgroundColor: const Color(0xFF141821),
        title: const Text('OmniSIM Bridge'),
        actions: [
          Padding(
            padding: const EdgeInsets.only(right: 12),
            child: Chip(
              label: Text(
                _state.isConnected ? _state.activeTransport.label : 'Offline',
                style: const TextStyle(fontSize: 12),
              ),
              avatar: Icon(
                _state.isConnected ? Icons.circle : Icons.circle_outlined,
                size: 10,
                color: _state.isConnected ? Colors.greenAccent : Colors.orangeAccent,
              ),
            ),
          ),
        ],
      ),
      body: SafeArea(child: pages[_selectedIndex]),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _selectedIndex,
        onDestinationSelected: (index) {
          _hapticSelection();
          setState(() => _selectedIndex = index);
        },
        destinations: const [
          NavigationDestination(icon: Icon(Icons.dialpad), label: 'Keypad'),
          NavigationDestination(icon: Icon(Icons.message_outlined), label: 'Messages'),
          NavigationDestination(icon: Icon(Icons.history), label: 'Recents'),
          NavigationDestination(icon: Icon(Icons.contacts_outlined), label: 'Contacts'),
          NavigationDestination(icon: Icon(Icons.link), label: 'Link'),
        ],
      ),
    );
  }

  Widget _buildKeypadTab() {
    const keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '*', '0', '#'];
    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        children: [
          // SIM selector
          SegmentedButton<int>(
            segments: const [
              ButtonSegment(value: 0, label: Text('SIM 1')),
              ButtonSegment(value: 1, label: Text('SIM 2')),
            ],
            selected: {_state.activeSim},
            onSelectionChanged: (sel) {
              _hapticSelection();
              setState(() => _state = _state.copyWith(activeSim: sel.first));
            },
          ),
          const SizedBox(height: 12),
          // Transport selector
          Wrap(
            spacing: 8,
            children: TransportKind.values.map((t) {
              return ChoiceChip(
                label: Text(t.label),
                selected: _state.activeTransport == t,
                onSelected: (_) {
                  _hapticSelection();
                  _switchTransport(t);
                },
              );
            }).toList(),
          ),
          const SizedBox(height: 20),
          // Number display with subtle mechanical border & rolling transition
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
            decoration: BoxDecoration(
              color: const Color(0xFF131A26),
              borderRadius: BorderRadius.circular(16),
              border: Border.all(color: const Color(0xFF222E42)),
            ),
            child: Row(
              children: [
                Expanded(
                  child: AnimatedSwitcher(
                    duration: const Duration(milliseconds: 140),
                    transitionBuilder: (child, anim) => FadeTransition(
                      opacity: anim,
                      child: SlideTransition(
                        position: Tween<Offset>(
                          begin: const Offset(0, 0.12),
                          end: Offset.zero,
                        ).animate(CurvedAnimation(parent: anim, curve: Curves.easeOutCubic)),
                        child: child,
                      ),
                    ),
                    child: Text(
                      _dialBuffer.isEmpty ? 'Enter number' : _dialBuffer,
                      key: ValueKey(_dialBuffer),
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 26,
                        letterSpacing: 1.5,
                        color: _dialBuffer.isEmpty ? Colors.white38 : Colors.white,
                      ),
                    ),
                  ),
                ),
                IconButton(
                  onPressed: () {
                    _hapticLight();
                    _backspace();
                  },
                  icon: const Icon(Icons.backspace_outlined),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),
          // Dial grid
          Expanded(
            child: GridView.builder(
              itemCount: keys.length,
              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: 3,
                mainAxisSpacing: 10,
                crossAxisSpacing: 10,
                childAspectRatio: 1.6,
              ),
              itemBuilder: (_, i) {
                final k = keys[i];
                return _DialKeyButton(
                  label: k,
                  onPressed: () {
                    _hapticSelection();
                    _appendDigit(k);
                  },
                );
              },
            ),
          ),
          const SizedBox(height: 8),
          Builder(
            builder: (_) {
              final slotState = _state.simSlotState(_state.activeSim);
              final isBlocked = _state.blockInactiveSimOutbound &&
                  (slotState == null || !slotState.active || !slotState.registered);
              return Column(
                children: [
                  if (isBlocked)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 6),
                      child: Text(
                        'SIM ${_state.activeSim + 1} inactive (${slotState?.rat ?? 'No Service'}) — outbound guarded',
                        style: const TextStyle(fontSize: 12, color: Colors.orangeAccent),
                      ),
                    ),
                  SizedBox(
                    width: double.infinity,
                    height: 52,
                    child: FilledButton.icon(
                      onPressed: () => _placeCall(_dialBuffer),
                      icon: Icon(isBlocked ? Icons.block : Icons.call),
                      label: const Text('Call'),
                    ),
                  ),
                ],
              );
            },
          ),
        ],
      ),
    );
  }

  Future<void> _showQuickReplyDialog(AggregatedNotification notif) async {
    final replyText = await showDialog<String>(
      context: context,
      builder: (_) => _QuickReplyDialog(notification: notif),
    );
    if (replyText == null || !mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text('Reply sent to ${notif.sourceDeviceId}')),
    );
  }

  Widget _buildMessagesTab() {
    final showNotifications =
        _state.notificationsEnabled && _state.notifications.isNotEmpty;

    return ListView(
      padding: const EdgeInsets.all(12),
      children: [
        ..._state.messages.map((msg) {
          final otp = msg.resolvedOtpCode;
          return Card(
            color: const Color(0xFF171C26),
            margin: const EdgeInsets.only(bottom: 10),
            child: ListTile(
              title: Row(
                children: [
                  Expanded(child: Text(msg.sender)),
                  if (msg.isDeduplicated) ...[
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: Colors.blueAccent.withValues(alpha: 0.2),
                        borderRadius: BorderRadius.circular(6),
                      ),
                      child: Text(
                        'Deduped ×${msg.dedupCount}',
                        style: const TextStyle(fontSize: 11, color: Colors.lightBlueAccent),
                      ),
                    ),
                    const SizedBox(width: 6),
                  ],
                  Text(
                    'SIM ${msg.simSlot + 1} · ${msg.timestampLabel}',
                    style: const TextStyle(fontSize: 12, color: Colors.white54),
                  ),
                ],
              ),
              subtitle: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const SizedBox(height: 4),
                  Text(msg.body),
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      if (otp != null)
                        ActionChip(
                          avatar: const Icon(Icons.copy, size: 16),
                          label: Text('Copy OTP: $otp'),
                          onPressed: () {
                            Clipboard.setData(ClipboardData(text: otp));
                            ScaffoldMessenger.of(context).showSnackBar(
                              SnackBar(content: Text('Copied OTP $otp')),
                            );
                          },
                        ),
                      ActionChip(
                        avatar: const Icon(Icons.reply, size: 16),
                        label: const Text('Reply OK'),
                        onPressed: () => _sendQuickSms(msg.sender, 'OK'),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          );
        }),
        if (showNotifications) ...[
          const SizedBox(height: 6),
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: 4, vertical: 6),
            child: Text(
              'Cross-Device Notifications',
              style: TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.w600,
                color: Colors.white70,
              ),
            ),
          ),
          ..._state.notifications.map((notif) {
            return Card(
              color: const Color(0xFF171C26),
              margin: const EdgeInsets.only(bottom: 10),
              child: ListTile(
                leading: const Icon(Icons.notifications_outlined),
                title: Row(
                  children: [
                    Expanded(child: Text('${notif.appLabel} · ${notif.title}')),
                    Text(
                      notif.sourceDeviceId,
                      style: const TextStyle(fontSize: 11, color: Colors.white54),
                    ),
                  ],
                ),
                subtitle: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const SizedBox(height: 4),
                    Text(notif.text),
                    if (notif.canReply && notif.replyKey != null) ...[
                      const SizedBox(height: 8),
                      ActionChip(
                        key: ValueKey<String>('quick-reply-btn-${notif.id}'),
                        avatar: const Icon(Icons.reply, size: 16),
                        label: const Text('Quick Reply'),
                        onPressed: () => _showQuickReplyDialog(notif),
                      ),
                    ],
                  ],
                ),
              ),
            );
          }),
        ],
      ],
    );
  }

  Widget _buildRecentsTab() {
    return ListView.builder(
      padding: const EdgeInsets.all(12),
      itemCount: _state.recents.length,
      itemBuilder: (_, i) {
        final rec = _state.recents[i];
        return Card(
          color: const Color(0xFF171C26),
          margin: const EdgeInsets.only(bottom: 8),
          child: ListTile(
            leading: Icon(
              rec.isMissed ? Icons.call_missed : Icons.call_received,
              color: rec.isMissed ? Colors.redAccent : Colors.greenAccent,
            ),
            title: Row(
              children: [
                Expanded(child: Text(rec.name)),
                if (rec.isMissed)
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: Colors.redAccent.withValues(alpha: 0.2),
                      borderRadius: BorderRadius.circular(6),
                    ),
                    child: const Text(
                      'Missed',
                      style: TextStyle(fontSize: 11, color: Colors.redAccent),
                    ),
                  ),
              ],
            ),
            subtitle: Text(
              '${rec.number} · SIM ${rec.simSlot + 1} · ${rec.transport.label} · ${rec.timestampLabel}',
            ),
            trailing: IconButton(
              icon: const Icon(Icons.call_outlined),
              onPressed: () => _placeCall(rec.number),
            ),
          ),
        );
      },
    );
  }

  Widget _buildContactsTab() {
    final filtered = _state.contacts.where((c) {
      final q = _contactQuery.trim().toLowerCase();
      if (q.isEmpty) return true;
      return c.name.toLowerCase().contains(q) || c.number.toLowerCase().contains(q);
    }).toList();

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(12),
          child: TextField(
            decoration: const InputDecoration(
              prefixIcon: Icon(Icons.search),
              hintText: 'Search contacts',
              border: OutlineInputBorder(),
            ),
            onChanged: (val) => setState(() => _contactQuery = val),
          ),
        ),
        Expanded(
          child: ListView.builder(
            itemCount: filtered.length,
            itemBuilder: (_, i) {
              final c = filtered[i];
              return ListTile(
                leading: CircleAvatar(child: Text(c.name.characters.first)),
                title: Text(c.name),
                subtitle: Text('${c.number} · SIM ${c.preferredSim + 1}'),
                trailing: IconButton(
                  icon: const Icon(Icons.call),
                  onPressed: () => _placeCall(c.number),
                ),
              );
            },
          ),
        ),
      ],
    );
  }

  Widget _buildLinkTab() {
    final voWifi = _state.voWifiStatus;
    final activeMeshCount = _state.meshNodes.where((n) => n.active).length;
    final enabledEsimCount = _state.esimProfiles.where((e) => e.enabled).length;
    final sipTrunk = _state.sipTrunk;

    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          color: const Color(0xFF171C26),
          child: SwitchListTile(
            title: const Text('Bridge Connection'),
            subtitle: Text(_state.isConnected ? 'Connected' : 'Disconnected'),
            value: _state.isConnected,
            onChanged: (val) => setState(() => _state = _state.copyWith(isConnected: val)),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          child: Padding(
            padding: const EdgeInsets.all(14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(Icons.dns_outlined, size: 20),
                    const SizedBox(width: 8),
                    const Expanded(
                      child: Text(
                        'Daemon Server Connection',
                        style: TextStyle(fontSize: 15, fontWeight: FontWeight.w500),
                      ),
                    ),
                    Text(
                      _daemonStatus,
                      style: TextStyle(
                        fontSize: 11,
                        color: _daemonStatus.startsWith('Connected')
                            ? Colors.greenAccent
                            : _daemonStatus.startsWith('Error')
                                ? Colors.redAccent
                                : Colors.white54,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        key: const ValueKey<String>('daemon-url-input'),
                        controller: _daemonUrlController,
                        decoration: const InputDecoration(
                          labelText: 'Daemon HTTP URL',
                          hintText: 'http://127.0.0.1:8787',
                          border: OutlineInputBorder(),
                          isDense: true,
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    FilledButton.tonalIcon(
                      key: const ValueKey<String>('daemon-sync-btn'),
                      onPressed: _daemonSyncing ? null : _syncWithDaemon,
                      icon: const Icon(Icons.sync, size: 18),
                      label: const Text('Connect / Sync'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          child: SwitchListTile(
            title: const Text('Strict Transport Pinning'),
            subtitle: const Text('Lock each call generation to a single transport'),
            value: _state.pinningEnabled,
            onChanged: (val) => setState(() => _state = _state.copyWith(pinningEnabled: val)),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          child: Padding(
            padding: const EdgeInsets.all(14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(Icons.alt_route, size: 20),
                    const SizedBox(width: 8),
                    const Expanded(
                      child: Text(
                        'Network Routing Control',
                        style: TextStyle(fontSize: 15, fontWeight: FontWeight.w500),
                      ),
                    ),
                    Text(
                      _state.networkMode.label,
                      style: const TextStyle(fontSize: 12, color: Colors.lightBlueAccent),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                SizedBox(
                  width: double.infinity,
                  child: SegmentedButton<NetworkMode>(
                    segments: NetworkMode.values
                        .map(
                          (m) => ButtonSegment<NetworkMode>(
                            value: m,
                            label: Text(m.label, style: const TextStyle(fontSize: 12)),
                          ),
                        )
                        .toList(),
                    selected: <NetworkMode>{_state.networkMode},
                    onSelectionChanged: (sel) {
                      setState(() => _state = _state.copyWith(networkMode: sel.first));
                    },
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.ring_volume_outlined),
            title: const Text('Local SIP & Multi-Device Ring'),
            subtitle: Text(
              _state.sipEnabled
                  ? '${_state.localSipDevices.where((d) => d.online).length}/${_state.localSipDevices.length} home devices ready'
                  : 'SIP disabled (optional)',
            ),
            children: [
              SwitchListTile(
                dense: true,
                title: const Text('Enable Local SIP (Optional)'),
                subtitle: Text(
                  _state.sipEnabled
                      ? 'Parallel ring enabled across LAN/Wi-Fi devices'
                      : 'Local SIP registrar bypassed',
                ),
                value: _state.sipEnabled,
                onChanged: (val) => setState(() => _state = _state.copyWith(sipEnabled: val)),
              ),
              SwitchListTile(
                dense: true,
                title: const Text('Wi-Fi SIP Sync'),
                subtitle: const Text('Auto-sync registrations on trusted Wi-Fi'),
                value: _state.wifiSipSync,
                onChanged: _state.sipEnabled
                    ? (val) => setState(() => _state = _state.copyWith(wifiSipSync: val))
                    : null,
              ),
              SwitchListTile(
                dense: true,
                title: const Text('Hotspot LAN Mode'),
                subtitle: const Text('Serve local SIP registrar over device hotspot'),
                value: _state.hotspotActive,
                onChanged: _state.sipEnabled
                    ? (val) => setState(() => _state = _state.copyWith(hotspotActive: val))
                    : null,
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Hotspot Upstream: ${_state.hotspotUpstream.label}',
                      style: const TextStyle(fontSize: 12, color: Colors.white70),
                    ),
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: HotspotUpstream.values.map((upstream) {
                        return ChoiceChip(
                          key: ValueKey<String>('upstream-${upstream.wireValue}'),
                          label: Text(upstream.label, style: const TextStyle(fontSize: 12)),
                          selected: _state.hotspotUpstream == upstream,
                          visualDensity: VisualDensity.compact,
                          onSelected: (_) => setState(
                            () => _state = _state.copyWith(hotspotUpstream: upstream),
                          ),
                        );
                      }).toList(),
                    ),
                    const SizedBox(height: 10),
                    Text(
                      _state.sipServerMode == SipServerMode.localSimHolder
                          ? 'SIP Server Location: ${_state.sipServerMode.label} (${_state.localSipListenAddr})'
                          : 'SIP Server Location: ${_state.sipServerMode.label}',
                      style: const TextStyle(fontSize: 12, color: Colors.white70),
                    ),
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: SipServerMode.values.map((mode) {
                        return ChoiceChip(
                          key: ValueKey<String>('sip-mode-${mode.wireValue}'),
                          label: Text(mode.label, style: const TextStyle(fontSize: 12)),
                          selected: _state.sipServerMode == mode,
                          visualDensity: VisualDensity.compact,
                          onSelected: (_) => setState(
                            () => _state = _state.copyWith(sipServerMode: mode),
                          ),
                        );
                      }).toList(),
                    ),
                  ],
                ),
              ),
              const Divider(height: 1),
              ..._state.localSipDevices.map((device) {
                final ready = _state.sipEnabled && device.online;
                return ListTile(
                  dense: true,
                  leading: Icon(
                    ready ? Icons.phonelink_ring : Icons.devices_outlined,
                    color: ready ? Colors.greenAccent : Colors.white38,
                  ),
                  title: Text(device.label),
                  subtitle: Text(device.endpoint),
                  trailing: Text(
                    !_state.sipEnabled
                        ? 'SIP Off'
                        : device.ringing
                            ? 'Ringing'
                            : device.online
                                ? 'Ring Ready'
                                : 'Offline',
                    style: TextStyle(
                      fontSize: 11,
                      color: ready ? Colors.greenAccent : Colors.white54,
                    ),
                  ),
                );
              }),
            ],
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.vpn_key_outlined),
            title: const Text('VPN Controller (Clash / V2Ray / WebUI)'),
            subtitle: Text(
              _state.vpnEnabled
                  ? '${_state.vpnBackend.label} · ${_state.vpnControllerUrl}'
                  : 'Disabled · ${_state.vpnBackend.label}',
            ),
            childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
            children: [
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Enable VPN Controller'),
                subtitle: Text('Controller URL: ${_state.vpnControllerUrl}'),
                value: _state.vpnEnabled,
                onChanged: (val) => setState(() => _state = _state.copyWith(vpnEnabled: val)),
              ),
              const SizedBox(height: 4),
              Align(
                alignment: Alignment.centerLeft,
                child: Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  children: VpnBackendKind.values.map((backend) {
                    return ChoiceChip(
                      key: ValueKey<String>('vpn-${backend.wireValue}'),
                      label: Text(backend.label, style: const TextStyle(fontSize: 12)),
                      selected: _state.vpnBackend == backend,
                      visualDensity: VisualDensity.compact,
                      onSelected: (_) {
                        final defaultUrl = switch (backend) {
                          VpnBackendKind.clashMihomo => 'http://127.0.0.1:9090',
                          VpnBackendKind.v2rayXray => 'http://127.0.0.1:2017',
                          VpnBackendKind.customWebUi => 'http://127.0.0.1:8080',
                        };
                        setState(
                          () => _state = _state.copyWith(
                            vpnBackend: backend,
                            vpnControllerUrl: defaultUrl,
                          ),
                        );
                      },
                    );
                  }).toList(),
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          child: SwitchListTile(
            secondary: const Icon(Icons.notifications_active_outlined),
            title: const Text('Notification Forwarding'),
            subtitle: Text(
              _state.notificationsEnabled
                  ? 'Active via native Android NotificationListenerService'
                  : 'Paused (Android NotificationListenerService)',
            ),
            value: _state.notificationsEnabled,
            onChanged: (val) =>
                setState(() => _state = _state.copyWith(notificationsEnabled: val)),
          ),
        ),
        const SizedBox(height: 10),
        Card(
          child: SwitchListTile(
            secondary: Icon(
              Icons.shield_outlined,
              color: _spamShieldEnabled
                  ? const Color(0xFF2DD4A0)
                  : Colors.white54,
            ),
            title: const Text('Spam Shield (YourCallYourRule)'),
            subtitle: Text(
              _spamShieldEnabled
                  ? 'Third-party lookup enabled · fails open on timeout'
                  : 'Paused (local rules & remote lookup off)',
            ),
            value: _spamShieldEnabled,
            onChanged: (val) => setState(() => _spamShieldEnabled = val),
          ),
        ),
        const SizedBox(height: 10),
        Card(
          child: SwitchListTile(
            secondary: Icon(
              Icons.vibration,
              color: _hapticsEnabled
                  ? const Color(0xFF2DD4A0)
                  : Colors.white54,
            ),
            title: const Text('Haptic Feedback'),
            subtitle: Text(
              _hapticsEnabled
                  ? 'Subtle tap feedback on keypad & controls'
                  : 'Off (silent taps)',
            ),
            value: _hapticsEnabled,
            onChanged: (val) {
              setState(() => _hapticsEnabled = val);
              if (val) HapticFeedback.selectionClick();
            },
          ),
        ),
        const SizedBox(height: 10),
        Card(
          color: const Color(0xFF171C26),
          child: ListTile(
            leading: const Icon(Icons.cloud_outlined),
            title: const Text('Relay Endpoint'),
            subtitle: Text(_state.relayEndpoint),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          child: ListTile(
            leading: const Icon(Icons.router_outlined),
            title: const Text('SIP Domain'),
            subtitle: Text(_state.sipDomain),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.wifi_calling_3_outlined),
            title: const Text('VoWLAN / Tailscale Pairing'),
            subtitle: Text(
              voWifi.registered
                  ? '${voWifi.ipv4}:${voWifi.port}${voWifi.tailscaleEnabled ? ' · Tailscale' : ''}'
                  : 'Manual pairing ready',
            ),
            childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
            children: [
              Align(
                alignment: Alignment.centerLeft,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Device Role: ${_state.deviceRole.label}',
                      style: const TextStyle(fontSize: 12, color: Colors.white70),
                    ),
                    const SizedBox(height: 6),
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: DeviceRole.values.map((role) {
                        return ChoiceChip(
                          key: ValueKey<String>('role-${role.wireValue}'),
                          label: Text(role.label, style: const TextStyle(fontSize: 12)),
                          selected: _state.deviceRole == role,
                          visualDensity: VisualDensity.compact,
                          onSelected: (_) => setState(
                            () => _state = _state.copyWith(deviceRole: role),
                          ),
                        );
                      }).toList(),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 10),
              TextField(
                key: const ValueKey<String>('pairing-link-input'),
                controller: _pairingLinkController,
                decoration: const InputDecoration(
                  labelText: 'Paste Pairing Link (omnisim://pair?...)',
                  hintText: 'omnisim://pair?host=...',
                  border: OutlineInputBorder(),
                  isDense: true,
                ),
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  FilledButton.tonalIcon(
                    onPressed: _importPairingLink,
                    icon: const Icon(Icons.download_outlined, size: 18),
                    label: const Text('Import'),
                  ),
                  const SizedBox(width: 8),
                  OutlinedButton.icon(
                    onPressed: _copyPairingLink,
                    icon: const Icon(Icons.copy, size: 16),
                    label: const Text('Copy Link'),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              TextField(
                controller: _ipv4Controller,
                keyboardType: TextInputType.number,
                decoration: const InputDecoration(
                  labelText: 'Peer IPv4 (LAN or Tailscale)',
                  hintText: '100.64.12.8',
                  border: OutlineInputBorder(),
                  isDense: true,
                ),
              ),
              const SizedBox(height: 10),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _portController,
                      keyboardType: TextInputType.number,
                      decoration: const InputDecoration(
                        labelText: 'Port',
                        hintText: '5060',
                        border: OutlineInputBorder(),
                        isDense: true,
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: TextField(
                      controller: _pairingCodeController,
                      keyboardType: TextInputType.number,
                      maxLength: 6,
                      decoration: const InputDecoration(
                        labelText: '6-digit Code',
                        hintText: '482910',
                        counterText: '',
                        border: OutlineInputBorder(),
                        isDense: true,
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 10),
              Row(
                children: [
                  Expanded(
                    child: SwitchListTile(
                      contentPadding: EdgeInsets.zero,
                      dense: true,
                      title: const Text('Tailscale Mesh IP'),
                      value: voWifi.tailscaleEnabled,
                      onChanged: (val) => setState(
                        () => _state = _state.copyWith(
                          voWifiStatus: voWifi.copyWith(tailscaleEnabled: val),
                        ),
                      ),
                    ),
                  ),
                  FilledButton.tonalIcon(
                    onPressed: _applyVoWifiPairing,
                    icon: const Icon(Icons.link, size: 18),
                    label: const Text('Pair'),
                  ),
                ],
              ),
            ],
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.hub_outlined),
            title: const Text('Multi-node Mesh / Relay'),
            subtitle: Text(
              '${_state.meshNodes.length} nodes · $activeMeshCount active (Madoka)',
            ),
            children: _state.meshNodes.map((node) {
              return ListTile(
                dense: true,
                leading: Icon(
                  node.active ? Icons.radio_button_checked : Icons.radio_button_off,
                  color: node.active ? Colors.greenAccent : Colors.white54,
                ),
                title: Text(node.label),
                subtitle: Text(node.url),
                trailing: Text(
                  '${node.latencyMs} ms',
                  style: TextStyle(
                    fontSize: 12,
                    color: node.latencyMs < 80 ? Colors.greenAccent : Colors.amberAccent,
                  ),
                ),
                onTap: () => _selectMeshNode(node.id),
              );
            }).toList(),
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.sim_card_outlined),
            title: const Text('eSIM / Debian / OpenWrt (lpac)'),
            subtitle: Text(
              'lpac ${_state.lpacAvailable ? 'ready' : 'unavailable'} · $enabledEsimCount/${_state.esimProfiles.length} active',
            ),
            childrenPadding: const EdgeInsets.only(bottom: 8),
            children: [
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
                child: Row(
                  children: [
                    Chip(
                      avatar: Icon(
                        _state.lpacAvailable ? Icons.check_circle_outline : Icons.error_outline,
                        size: 16,
                        color: _state.lpacAvailable ? Colors.greenAccent : Colors.orangeAccent,
                      ),
                      label: Text(_state.lpacAvailable ? 'lpac: online' : 'lpac: offline'),
                      visualDensity: VisualDensity.compact,
                    ),
                    const Spacer(),
                    TextButton.icon(
                      onPressed: _showAddEsimProfileDialog,
                      icon: const Icon(Icons.add, size: 18),
                      label: const Text('Add Profile'),
                    ),
                  ],
                ),
              ),
              ..._state.esimProfiles.map((profile) {
                final shortIccid = profile.iccid.length > 8
                    ? '…${profile.iccid.substring(profile.iccid.length - 8)}'
                    : profile.iccid;
                return SwitchListTile(
                  dense: true,
                  title: Text('${profile.nickname} ($shortIccid)'),
                  subtitle: Text(profile.provider),
                  value: profile.enabled,
                  onChanged: (val) => _toggleEsimProfile(profile.iccid, val),
                );
              }),
            ],
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.dns_outlined),
            title: const Text('SIP Trunk Summary'),
            subtitle: Text(
              sipTrunk.enabled
                  ? '${sipTrunk.user}@${sipTrunk.server}'
                  : 'Disabled · ${sipTrunk.server}',
            ),
            children: [
              SwitchListTile(
                dense: true,
                title: const Text('Enable SIP Trunk'),
                subtitle: Text('Server: ${sipTrunk.server} · User: ${sipTrunk.user}'),
                value: sipTrunk.enabled,
                onChanged: _toggleSipTrunk,
              ),
            ],
          ),
        ),
        const SizedBox(height: 8),
        Card(
          color: const Color(0xFF171C26),
          clipBehavior: Clip.antiAlias,
          child: ExpansionTile(
            leading: const Icon(Icons.health_and_safety_outlined),
            title: const Text('Keep-Alive & Diagnostics (PhoneLink Parity)'),
            subtitle: Text(
              '${_state.oemBrand.label} · ${_state.keepAliveChecklist.completedCount}/4 ready',
            ),
            childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 14),
            children: [
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Block Inactive SIM Outbound'),
                subtitle: const Text(
                  'Prevent silent fallback to another SIM slot',
                ),
                value: _state.blockInactiveSimOutbound,
                onChanged: (val) => setState(
                  () => _state = _state.copyWith(blockInactiveSimOutbound: val),
                ),
              ),
              const Divider(height: 8),
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Battery Unrestricted'),
                value: _state.keepAliveChecklist.batteryUnrestricted,
                onChanged: (val) => setState(
                  () => _state = _state.copyWith(
                    keepAliveChecklist: _state.keepAliveChecklist.copyWith(
                      batteryUnrestricted: val ?? false,
                    ),
                  ),
                ),
              ),
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Autostart / Background'),
                value: _state.keepAliveChecklist.autoStart,
                onChanged: (val) => setState(
                  () => _state = _state.copyWith(
                    keepAliveChecklist: _state.keepAliveChecklist.copyWith(
                      autoStart: val ?? false,
                    ),
                  ),
                ),
              ),
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Lock-Screen Overlay'),
                value: _state.keepAliveChecklist.lockScreenOverlay,
                onChanged: (val) => setState(
                  () => _state = _state.copyWith(
                    keepAliveChecklist: _state.keepAliveChecklist.copyWith(
                      lockScreenOverlay: val ?? false,
                    ),
                  ),
                ),
              ),
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                dense: true,
                title: const Text('Full-Screen Call Notification'),
                value: _state.keepAliveChecklist.fullScreenCallNotification,
                onChanged: (val) => setState(
                  () => _state = _state.copyWith(
                    keepAliveChecklist: _state.keepAliveChecklist.copyWith(
                      fullScreenCallNotification: val ?? false,
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 8),
              SizedBox(
                width: double.infinity,
                child: FilledButton.tonalIcon(
                  key: const ValueKey<String>('selftest-lockscreen-call-btn'),
                  onPressed: _triggerLockScreenCallSelfTest,
                  icon: const Icon(Icons.ring_volume, size: 18),
                  label: const Text('Test Lock-Screen Call (5s)'),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _QuickReplyDialog extends StatefulWidget {
  const _QuickReplyDialog({required this.notification});

  final AggregatedNotification notification;

  @override
  State<_QuickReplyDialog> createState() => _QuickReplyDialogState();
}

class _QuickReplyDialogState extends State<_QuickReplyDialog> {
  final TextEditingController _controller = TextEditingController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final notif = widget.notification;
    return AlertDialog(
      title: Text('Reply to ${notif.appLabel} · ${notif.title}'),
      content: TextField(
        key: ValueKey<String>('quick-reply-input-${notif.id}'),
        controller: _controller,
        autofocus: true,
        decoration: InputDecoration(
          labelText: 'Reply via ${notif.sourceDeviceId}',
          hintText: 'Type a quick reply...',
          isDense: true,
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancel'),
        ),
        FilledButton(
          key: ValueKey<String>('quick-reply-send-${notif.id}'),
          onPressed: () {
            final text = _controller.text.trim();
            if (text.isEmpty) return;
            Navigator.of(context).pop(text);
          },
          child: const Text('Send'),
        ),
      ],
    );
  }
}

class _DialKeyButton extends StatefulWidget {
  const _DialKeyButton({
    required this.label,
    required this.onPressed,
  });

  final String label;
  final VoidCallback onPressed;

  @override
  State<_DialKeyButton> createState() => _DialKeyButtonState();
}

class _DialKeyButtonState extends State<_DialKeyButton> {
  bool _pressed = false;

  void _setPressed(bool value) {
    if (_pressed == value) return;
    setState(() => _pressed = value);
  }

  @override
  Widget build(BuildContext context) {
    return Listener(
      onPointerDown: (_) => _setPressed(true),
      onPointerUp: (_) => _setPressed(false),
      onPointerCancel: (_) => _setPressed(false),
      child: AnimatedScale(
        scale: _pressed ? 0.93 : 1.0,
        duration: const Duration(milliseconds: 90),
        curve: Curves.easeOutCubic,
        child: FilledButton.tonal(
          onPressed: widget.onPressed,
          child: Text(widget.label, style: const TextStyle(fontSize: 22)),
        ),
      ),
    );
  }
}
