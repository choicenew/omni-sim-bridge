// MIT License — Copyright (c) 2026 OmniSIM Contributors

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'models/omnisim_models.dart';
import 'services/omnisim_platform.dart';

void main() {
  runApp(const OmniSimApp());
}

class OmniSimApp extends StatelessWidget {
  const OmniSimApp({super.key, this.platform});

  final OmniSimPlatform? platform;

  @override
  Widget build(BuildContext context) {
    final scheme = ColorScheme.fromSeed(
      seedColor: const Color(0xFF4F8CFF),
      brightness: Brightness.dark,
    );
    return MaterialApp(
      title: 'OmniSIM Bridge',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        colorScheme: scheme,
        scaffoldBackgroundColor: const Color(0xFF0E1116),
      ),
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

  @override
  void initState() {
    super.initState();
    _platform = widget.platform ?? MockOmniSimPlatform();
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
        onDestinationSelected: (index) => setState(() => _selectedIndex = index),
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
                onSelected: (_) => _switchTransport(t),
              );
            }).toList(),
          ),
          const SizedBox(height: 20),
          // Number display
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
            decoration: BoxDecoration(
              color: const Color(0xFF171C26),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    _dialBuffer.isEmpty ? 'Enter number' : _dialBuffer,
                    textAlign: TextAlign.center,
                    style: TextStyle(
                      fontSize: 26,
                      letterSpacing: 1.5,
                      color: _dialBuffer.isEmpty ? Colors.white38 : Colors.white,
                    ),
                  ),
                ),
                IconButton(
                  onPressed: _backspace,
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
                return FilledButton.tonal(
                  onPressed: () => _appendDigit(k),
                  child: Text(k, style: const TextStyle(fontSize: 22)),
                );
              },
            ),
          ),
          const SizedBox(height: 8),
          SizedBox(
            width: double.infinity,
            height: 52,
            child: FilledButton.icon(
              onPressed: () => _placeCall(_dialBuffer),
              icon: const Icon(Icons.call),
              label: const Text('Call'),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMessagesTab() {
    return ListView.builder(
      padding: const EdgeInsets.all(12),
      itemCount: _state.messages.length,
      itemBuilder: (_, i) {
        final msg = _state.messages[i];
        return Card(
          color: const Color(0xFF171C26),
          margin: const EdgeInsets.only(bottom: 10),
          child: ListTile(
            title: Row(
              children: [
                Expanded(child: Text(msg.sender)),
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
                  children: [
                    if (msg.otpCode != null)
                      ActionChip(
                        avatar: const Icon(Icons.copy, size: 16),
                        label: Text('Copy OTP: ${msg.otpCode}'),
                        onPressed: () {
                          Clipboard.setData(ClipboardData(text: msg.otpCode!));
                          ScaffoldMessenger.of(context).showSnackBar(
                            SnackBar(content: Text('Copied OTP ${msg.otpCode}')),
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
      },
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
      ],
    );
  }
}
