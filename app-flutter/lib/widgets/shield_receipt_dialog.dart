// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

/// Opens the standalone Call & Spam Shield Receipt dialog.
Future<void> showShieldReceiptDialog(
  BuildContext context, {
  required int blockedSpamCalls,
  required int otpCodesRescued,
  required int activeSims,
  required String transportMode,
  required bool carModeActive,
  String? carModeLabel,
  bool onnxGuardActive = true,
  String onnxModelName = 'Xenova/multilingual-e5-small',
  DateTime? timestamp,
  String? deviceLabel,
}) {
  return showDialog<void>(
    context: context,
    barrierDismissible: true,
    builder: (dialogContext) => ShieldReceiptDialog(
      blockedSpamCalls: blockedSpamCalls,
      otpCodesRescued: otpCodesRescued,
      activeSims: activeSims,
      transportMode: transportMode,
      carModeActive: carModeActive,
      carModeLabel: carModeLabel,
      onnxGuardActive: onnxGuardActive,
      onnxModelName: onnxModelName,
      timestamp: timestamp,
      deviceLabel: deviceLabel,
    ),
  );
}

/// Shareable dark thermal-receipt recap card for OmniSIM Bridge protection stats.
class ShieldReceiptDialog extends StatefulWidget {
  const ShieldReceiptDialog({
    super.key,
    required this.blockedSpamCalls,
    required this.otpCodesRescued,
    required this.activeSims,
    required this.transportMode,
    required this.carModeActive,
    this.carModeLabel,
    this.onnxGuardActive = true,
    this.onnxModelName = 'Xenova/multilingual-e5-small',
    this.timestamp,
    this.deviceLabel,
  });

  final int blockedSpamCalls;
  final int otpCodesRescued;
  final int activeSims;
  final String transportMode;
  final bool carModeActive;
  final String? carModeLabel;
  final bool onnxGuardActive;
  final String onnxModelName;
  final DateTime? timestamp;
  final String? deviceLabel;

  /// Builds a crisp plain-text summary suitable for clipboard sharing.
  String buildSummaryText() {
    final ts = _formatTimestamp(timestamp ?? DateTime.now().toUtc());
    final carStatus = carModeLabel ?? (carModeActive ? 'ACTIVE' : 'STANDBY');
    final onnxStatus = onnxGuardActive ? 'ACTIVE' : 'OFF';
    final lines = <String>[
      'OMNISIM BRIDGE // SHIELD RECEIPT',
      '--------------------------------',
      'TIMESTAMP    : $ts',
      if (deviceLabel != null && deviceLabel!.trim().isNotEmpty)
        'DEVICE       : ${deviceLabel!.trim()}',
      'BLOCKED SPAM : $blockedSpamCalls',
      'OTP RESCUED  : $otpCodesRescued',
      'ACTIVE SIMS  : $activeSims',
      'TRANSPORT    : ${transportMode.toUpperCase()}',
      'CAR MODE     : $carStatus',
      'ONNX GUARD   : $onnxStatus',
      'MODEL        : $onnxModelName',
      '--------------------------------',
      'STATUS       : PROTECTED',
    ];
    return lines.join('\n');
  }

  static String _formatTimestamp(DateTime dt) {
    final utc = dt.toUtc();
    String two(int v) => v.toString().padLeft(2, '0');
    return '${utc.year}-${two(utc.month)}-${two(utc.day)} '
        '${two(utc.hour)}:${two(utc.minute)} UTC';
  }

  @override
  State<ShieldReceiptDialog> createState() => _ShieldReceiptDialogState();
}

class _ShieldReceiptDialogState extends State<ShieldReceiptDialog> {
  static const Color _cardBg = Color(0xFF111827);
  static const Color _hairline = Color(0xFF2A364B);
  static const Color _textPrimary = Color(0xFFF8FAFC);
  static const Color _textMuted = Color(0xFF94A3B8);
  static const Color _accentGreen = Color(0xFF10B981);
  static const Color _accentAmber = Color(0xFFF59E0B);
  static const Color _accentCyan = Color(0xFF38BDF8);

  bool _copied = false;

  Future<void> _copySummary() async {
    final summary = widget.buildSummaryText();
    await Clipboard.setData(ClipboardData(text: summary));
    if (!mounted) return;
    setState(() => _copied = true);
    final messenger = ScaffoldMessenger.maybeOf(context);
    messenger?.hideCurrentSnackBar();
    messenger?.showSnackBar(
      const SnackBar(
        content: Text('Shield receipt copied to clipboard'),
        duration: Duration(seconds: 2),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final carStatus =
        widget.carModeLabel ?? (widget.carModeActive ? 'ACTIVE' : 'STANDBY');
    final ts = ShieldReceiptDialog._formatTimestamp(
      widget.timestamp ?? DateTime.now().toUtc(),
    );

    return Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.symmetric(horizontal: 20, vertical: 24),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 380),
        child: DecoratedBox(
          decoration: BoxDecoration(
            color: _cardBg,
            borderRadius: BorderRadius.circular(14),
            border: Border.all(color: _hairline, width: 1),
            boxShadow: const [
              BoxShadow(
                color: Color(0x66000000),
                blurRadius: 24,
                offset: Offset(0, 12),
              ),
            ],
          ),
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(20),
            child: DefaultTextStyle(
              style: const TextStyle(
                fontFamily: 'monospace',
                color: _textPrimary,
                fontSize: 12.5,
                height: 1.4,
              ),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      const Icon(
                        Icons.verified_user_outlined,
                        color: _accentGreen,
                        size: 20,
                      ),
                      const SizedBox(width: 8),
                      const Expanded(
                        child: Text(
                          'CALL & SPAM SHIELD RECEIPT',
                          style: TextStyle(
                            fontFamily: 'monospace',
                            fontWeight: FontWeight.w700,
                            fontSize: 13,
                            letterSpacing: 0.9,
                            color: _textPrimary,
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 6),
                  Text(
                    widget.deviceLabel != null &&
                            widget.deviceLabel!.trim().isNotEmpty
                        ? '${widget.deviceLabel!.trim()}  ·  $ts'
                        : 'OMNISIM BRIDGE  ·  $ts',
                    style: const TextStyle(
                      fontFamily: 'monospace',
                      fontSize: 10.5,
                      color: _textMuted,
                    ),
                  ),
                  const SizedBox(height: 14),
                  const _DashedDivider(color: _hairline),
                  const SizedBox(height: 14),
                  Row(
                    children: [
                      Expanded(
                        child: _HeroStat(
                          label: 'BLOCKED SPAM',
                          value: '${widget.blockedSpamCalls}',
                          accent: _accentAmber,
                        ),
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: _HeroStat(
                          label: 'OTP RESCUED',
                          value: '${widget.otpCodesRescued}',
                          accent: _accentGreen,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 14),
                  const _DashedDivider(color: _hairline),
                  const SizedBox(height: 12),
                  _ReceiptRow(
                    label: 'ACTIVE SIMS',
                    value: '${widget.activeSims}',
                    valueColor: _textPrimary,
                  ),
                  _ReceiptRow(
                    label: 'TRANSPORT',
                    value: widget.transportMode.toUpperCase(),
                    valueColor: _accentCyan,
                  ),
                  _ReceiptRow(
                    label: 'CAR MODE BAND',
                    value: carStatus.toUpperCase(),
                    valueColor:
                        widget.carModeActive ? _accentGreen : _textMuted,
                  ),
                  _ReceiptRow(
                    label: 'ONNX GUARD',
                    value: widget.onnxGuardActive ? 'ACTIVE' : 'OFF',
                    valueColor:
                        widget.onnxGuardActive ? _accentGreen : _accentAmber,
                  ),
                  const SizedBox(height: 6),
                  Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 10,
                      vertical: 8,
                    ),
                    decoration: BoxDecoration(
                      color: const Color(0xFF0B1120),
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(color: _hairline, width: 1),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text(
                          'ON-DEVICE MODEL',
                          style: TextStyle(
                            fontFamily: 'monospace',
                            fontSize: 9.5,
                            letterSpacing: 1.0,
                            color: _textMuted,
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          widget.onnxModelName,
                          style: const TextStyle(
                            fontFamily: 'monospace',
                            fontSize: 11.5,
                            color: _textPrimary,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 14),
                  const _DashedDivider(color: _hairline),
                  const SizedBox(height: 14),
                  Row(
                    children: [
                      Expanded(
                        child: OutlinedButton(
                          onPressed: () => Navigator.of(context).pop(),
                          style: OutlinedButton.styleFrom(
                            foregroundColor: _textMuted,
                            side: const BorderSide(color: _hairline),
                            padding: const EdgeInsets.symmetric(vertical: 11),
                          ),
                          child: const Text(
                            'Close',
                            style: TextStyle(fontFamily: 'monospace'),
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: FilledButton(
                          onPressed: _copySummary,
                          style: FilledButton.styleFrom(
                            backgroundColor: _accentGreen,
                            foregroundColor: const Color(0xFF052E16),
                            padding: const EdgeInsets.symmetric(vertical: 11),
                          ),
                          child: Text(
                            _copied ? 'Copied' : 'Copy Summary',
                            style: const TextStyle(
                              fontFamily: 'monospace',
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _HeroStat extends StatelessWidget {
  const _HeroStat({
    required this.label,
    required this.value,
    required this.accent,
  });

  final String label;
  final String value;
  final Color accent;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      decoration: BoxDecoration(
        color: const Color(0xFF0B1120),
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: const Color(0xFF2A364B), width: 1),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: const TextStyle(
              fontFamily: 'monospace',
              fontSize: 9.5,
              letterSpacing: 0.8,
              color: Color(0xFF94A3B8),
            ),
          ),
          const SizedBox(height: 4),
          Text(
            value,
            style: TextStyle(
              fontFamily: 'monospace',
              fontSize: 22,
              fontWeight: FontWeight.w700,
              color: accent,
              height: 1.1,
            ),
          ),
        ],
      ),
    );
  }
}

class _ReceiptRow extends StatelessWidget {
  const _ReceiptRow({
    required this.label,
    required this.value,
    required this.valueColor,
  });

  final String label;
  final String value;
  final Color valueColor;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        children: [
          Expanded(
            child: Text(
              label,
              style: const TextStyle(
                fontFamily: 'monospace',
                fontSize: 11.5,
                color: Color(0xFF94A3B8),
              ),
            ),
          ),
          const SizedBox(width: 8),
          Text(
            value,
            textAlign: TextAlign.right,
            style: TextStyle(
              fontFamily: 'monospace',
              fontSize: 11.5,
              fontWeight: FontWeight.w600,
              color: valueColor,
            ),
          ),
        ],
      ),
    );
  }
}

class _DashedDivider extends StatelessWidget {
  const _DashedDivider({required this.color});

  final Color color;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        const dashWidth = 5.0;
        const dashGap = 4.0;
        final count =
            (constraints.maxWidth / (dashWidth + dashGap)).floor().clamp(1, 200);
        return Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: List.generate(
            count,
            (_) => Container(
              width: dashWidth,
              height: 1,
              color: color,
            ),
          ),
        );
      },
    );
  }
}
