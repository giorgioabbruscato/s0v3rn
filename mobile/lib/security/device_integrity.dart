import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// Local jailbreak / root integrity signal (FEAT-060 / TASK-099).
///
/// No network / Play Integrity / DeviceCheck attestation. Resilience is a
/// **secondary** control — PIN/AEAD and network hardening remain primary.
///
/// CI uses [FixtureIntegrityChecker]. Device builds use [HostIntegrityChecker]
/// → MethodChannel `sovereign.integrity` (heuristic root/jailbreak plugin).
enum IntegrityStatus {
  /// No compromise signals detected.
  ok,

  /// Device appears jailbroken / rooted / tampered.
  compromised,

  /// Probe inconclusive (plugin missing / error).
  unknown,
}

/// How to treat [IntegrityStatus.unknown] (TASK-099).
///
/// Override at build time:
/// `--dart-define=SOVEREIGN_INTEGRITY_POLICY=highRisk|standard|lab`
enum IntegrityPolicyKind {
  /// Release default: unknown → soft-warn + explicit acknowledgment.
  standard,

  /// High-risk / hardened flavor: unknown → hard block (fail closed).
  highRisk,

  /// CI / explicit lab: unknown allowed without acknowledgment.
  lab,
}

/// Resolved integrity fail policy.
class IntegrityPolicy {
  const IntegrityPolicy({
    required this.kind,
    required this.blockOnUnknown,
    required this.requireAckOnUnknown,
  });

  final IntegrityPolicyKind kind;

  /// When true, [IntegrityStatus.unknown] sets [IntegrityVerdict.isBlocked].
  final bool blockOnUnknown;

  /// When true (and not blocked), unlock requires user acknowledgment.
  final bool requireAckOnUnknown;

  static const standard = IntegrityPolicy(
    kind: IntegrityPolicyKind.standard,
    blockOnUnknown: false,
    requireAckOnUnknown: true,
  );

  static const highRisk = IntegrityPolicy(
    kind: IntegrityPolicyKind.highRisk,
    blockOnUnknown: true,
    requireAckOnUnknown: false,
  );

  static const lab = IntegrityPolicy(
    kind: IntegrityPolicyKind.lab,
    blockOnUnknown: false,
    requireAckOnUnknown: false,
  );

  /// Production resolver — `SOVEREIGN_INTEGRITY_POLICY` dart-define.
  static IntegrityPolicy forApp() {
    const raw = String.fromEnvironment(
      'SOVEREIGN_INTEGRITY_POLICY',
      defaultValue: 'standard',
    );
    switch (raw.toLowerCase()) {
      case 'highrisk':
      case 'high_risk':
      case 'high-risk':
        return highRisk;
      case 'lab':
      case 'ci':
        return lab;
      default:
        return standard;
    }
  }

  /// Apply policy to a raw probe status.
  IntegrityVerdict apply(IntegrityStatus status, {String reason = ''}) {
    if (status == IntegrityStatus.compromised) {
      return IntegrityVerdict(
        status: status,
        reason: reason.isEmpty ? 'Device integrity check failed' : reason,
        isBlocked: true,
      );
    }
    if (status == IntegrityStatus.unknown) {
      if (blockOnUnknown) {
        return IntegrityVerdict(
          status: status,
          reason: reason.isEmpty
              ? 'Integrity probe unavailable — blocked on high-risk policy'
              : reason,
          isBlocked: true,
        );
      }
      return IntegrityVerdict(
        status: status,
        reason: reason.isEmpty ? 'Integrity status unknown' : reason,
        requiresAcknowledgment: requireAckOnUnknown,
      );
    }
    return IntegrityVerdict(status: IntegrityStatus.ok, reason: reason);
  }
}

/// Result of an integrity check after policy application.
class IntegrityVerdict {
  const IntegrityVerdict({
    required this.status,
    this.reason = '',
    bool? isBlocked,
    this.requiresAcknowledgment = false,
  }) : isBlocked = isBlocked ?? (status == IntegrityStatus.compromised);

  final IntegrityStatus status;

  /// Operator-facing reason (no PII). Shown on fail / ack screens.
  final String reason;

  /// Hard block unlock (`IntegrityFailScreen`).
  final bool isBlocked;

  /// Soft-warn: user must acknowledge before PIN / biometric unlock.
  final bool requiresAcknowledgment;
}

/// Integrity probe.
abstract class DeviceIntegrityChecker {
  Future<IntegrityVerdict> check({bool strict = true});
}

/// CI / tests: configurable verdict (already policy-applied).
class FixtureIntegrityChecker implements DeviceIntegrityChecker {
  FixtureIntegrityChecker({
    this.verdict = const IntegrityVerdict(status: IntegrityStatus.ok),
  });

  IntegrityVerdict verdict;

  @override
  Future<IntegrityVerdict> check({bool strict = true}) async => verdict;
}

/// Host path: MethodChannel `sovereign.integrity` + [IntegrityPolicy] (TASK-099).
///
/// Missing plugin → [IntegrityStatus.unknown] → policy (standard: ack;
/// highRisk: block). Compromised only when host heuristics report it.
class HostIntegrityChecker implements DeviceIntegrityChecker {
  HostIntegrityChecker({
    this.channelInvoke,
    IntegrityPolicy? policy,
  }) : policy = policy ?? IntegrityPolicy.forApp();

  final Future<dynamic> Function(String method, [dynamic args])? channelInvoke;
  final IntegrityPolicy policy;

  static const channelName = 'sovereign.integrity';

  static Future<dynamic> _platformInvoke(String method, [dynamic args]) {
    return const MethodChannel(channelName).invokeMethod<dynamic>(method, args);
  }

  @override
  Future<IntegrityVerdict> check({bool strict = true}) async {
    // Policy owns fail-closed behavior; `strict` kept for API compatibility.
    try {
      final invoke = channelInvoke ?? _platformInvoke;
      final raw = await invoke('check');
      return policy.apply(_parseStatus(raw), reason: _parseReason(raw));
    } on MissingPluginException {
      return policy.apply(
        IntegrityStatus.unknown,
        reason: 'Integrity plugin not wired',
      );
    } on Object catch (e, st) {
      debugPrint('Integrity probe error: $e');
      assert(() {
        debugPrint('$st');
        return true;
      }());
      return policy.apply(
        IntegrityStatus.unknown,
        reason: 'Integrity probe error',
      );
    }
  }

  IntegrityStatus _parseStatus(dynamic raw) {
    if (raw is Map) {
      final status = raw['status']?.toString() ?? 'unknown';
      if (status == 'compromised') return IntegrityStatus.compromised;
      if (status == 'ok') return IntegrityStatus.ok;
      return IntegrityStatus.unknown;
    }
    if (raw == 'compromised') return IntegrityStatus.compromised;
    if (raw == 'ok') return IntegrityStatus.ok;
    return IntegrityStatus.unknown;
  }

  String _parseReason(dynamic raw) {
    if (raw is Map) {
      return raw['reason']?.toString() ?? '';
    }
    return '';
  }
}
