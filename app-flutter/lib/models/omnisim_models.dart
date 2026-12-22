// MIT License — Copyright (c) 2026 OmniSIM Contributors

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
  });

  final String id;
  final String sender;
  final String body;
  final String timestampLabel;
  final int simSlot;
  final TransportKind transport;
  final String? otpCode;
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
  });

  final bool isConnected;
  final int activeSim;
  final TransportKind activeTransport;
  final bool pinningEnabled;
  final String relayEndpoint;
  final String sipDomain;
  final List<SimSlot> simSlots;
  final List<CallRecord> recents;
  final List<SmsMessage> messages;
  final List<ContactItem> contacts;

  OmniSimBridgeState copyWith({
    bool? isConnected,
    int? activeSim,
    TransportKind? activeTransport,
    bool? pinningEnabled,
    String? relayEndpoint,
    String? sipDomain,
  }) {
    return OmniSimBridgeState(
      isConnected: isConnected ?? this.isConnected,
      activeSim: activeSim ?? this.activeSim,
      activeTransport: activeTransport ?? this.activeTransport,
      pinningEnabled: pinningEnabled ?? this.pinningEnabled,
      relayEndpoint: relayEndpoint ?? this.relayEndpoint,
      sipDomain: sipDomain ?? this.sipDomain,
      simSlots: simSlots,
      recents: recents,
      messages: messages,
      contacts: contacts,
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
      simSlots: [
        SimSlot(index: 0, label: 'SIM 1', carrier: 'Carrier A', number: '+1 555 010 0001'),
        SimSlot(index: 1, label: 'SIM 2', carrier: 'Carrier B', number: '+1 555 010 0002'),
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
          otpCode: '482910',
        ),
        SmsMessage(
          id: 'm2',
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
