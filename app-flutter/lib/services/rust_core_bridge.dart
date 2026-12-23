// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import '../models/omnisim_models.dart';

/// Pure Dart mirror of `omnisim_backoff_ms(attempt)` from `shared-core/crates/omnisim-ffi`.
/// Uses exponential backoff starting at 1000 ms, capped at 16000 ms.
int omnisimBackoffMs(int attempt) {
  if (attempt <= 0) return 1000;
  final shifted = attempt >= 4 ? 16 : (1 << attempt);
  final ms = 1000 * shifted;
  return ms > 16000 ? 16000 : ms;
}

/// Pinned call transport entry matching `PinnedCall` in `omnisim-core`.
class CallPinEntry {
  const CallPinEntry({
    required this.callId,
    required this.generation,
    required this.transport,
    required this.simSlot,
  });

  final String callId;
  final int generation;
  final TransportKind transport;
  final int simSlot;
}

/// Pure Dart mirror of `omnisim_router_*` C-ABI from `shared-core/crates/omnisim-ffi`.
/// Enforces strict single-transport pinning per active `(callId, generation)`.
class CallPinRegistry {
  final Map<String, CallPinEntry> _active = <String, CallPinEntry>{};

  int get activeCount => _active.length;

  /// Pins a call to `(generation, transport, simSlot)`.
  /// Returns `0` on success (or idempotent match), `-1` on conflict.
  int pin({
    required String callId,
    required int generation,
    required TransportKind transport,
    int simSlot = 0,
  }) {
    if (callId.isEmpty) return -1;
    final existing = _active[callId];
    if (existing != null) {
      return (existing.generation == generation &&
              existing.transport == transport)
          ? 0
          : -1;
    }
    _active[callId] = CallPinEntry(
      callId: callId,
      generation: generation,
      transport: transport,
      simSlot: simSlot,
    );
    return 0;
  }

  /// Validates an envelope's `(callId, generation, transport)` against active pins.
  /// Returns `1` if valid (or unpinned), `0` if rejected.
  int validate({
    required String callId,
    required int generation,
    required TransportKind transport,
  }) {
    final existing = _active[callId];
    if (existing == null) return 1;
    return (existing.generation == generation &&
            existing.transport == transport)
        ? 1
        : 0;
  }

  /// Releases a pinned call. Returns `1` if removed, `0` if not present.
  int release(String callId) {
    return _active.remove(callId) != null ? 1 : 0;
  }
}
