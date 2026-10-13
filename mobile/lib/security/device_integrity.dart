/// Local jailbreak / root integrity signal (FEAT-060). No network attestation.
///
/// Soft gap: host builds may wire a platform detector behind
/// [HostIntegrityChecker]; CI uses [FixtureIntegrityChecker].
enum IntegrityStatus {
  /// No compromise signals detected.
  ok,

  /// Device appears jailbroken / rooted / tampered.
  compromised,

  /// Probe inconclusive — policy: allow with warning only if [strict] is false.
  unknown,
}

/// Result of an integrity check.
class IntegrityVerdict {
  const IntegrityVerdict({
    required this.status,
    this.reason = '',
  });

  final IntegrityStatus status;

  /// Operator-facing reason (no PII). Shown on fail screen.
  final String reason;

  bool get isBlocked => status == IntegrityStatus.compromised;
}

/// Integrity probe.
abstract class DeviceIntegrityChecker {
  Future<IntegrityVerdict> check({bool strict = true});
}

/// CI / tests: configurable verdict.
class FixtureIntegrityChecker implements DeviceIntegrityChecker {
  FixtureIntegrityChecker({
    this.verdict = const IntegrityVerdict(status: IntegrityStatus.ok),
  });

  IntegrityVerdict verdict;

  @override
  Future<IntegrityVerdict> check({bool strict = true}) async => verdict;
}

/// Host path: MethodChannel stub (`sovereign.integrity`).
///
/// Absent channel → [IntegrityStatus.ok] in non-strict lab mode is **not**
/// used in production UI (UnlockFlow uses strict=true). Missing channel under
/// strict returns [IntegrityStatus.unknown] and does not block; compromised
/// only when the host plugin reports it. Soft gap: wire real root/jailbreak
/// signals on device-lab builds.
class HostIntegrityChecker implements DeviceIntegrityChecker {
  HostIntegrityChecker({this.channelInvoke});

  final Future<dynamic> Function(String method, [dynamic args])? channelInvoke;

  static const channelName = 'sovereign.integrity';

  @override
  Future<IntegrityVerdict> check({bool strict = true}) async {
    try {
      final invoke = channelInvoke;
      if (invoke == null) {
        return const IntegrityVerdict(
          status: IntegrityStatus.unknown,
          reason: 'Integrity plugin not wired (host soft gap)',
        );
      }
      final raw = await invoke('check');
      if (raw is Map) {
        final status = raw['status']?.toString() ?? 'unknown';
        final reason = raw['reason']?.toString() ?? '';
        if (status == 'compromised') {
          return IntegrityVerdict(
            status: IntegrityStatus.compromised,
            reason: reason.isEmpty ? 'Device integrity check failed' : reason,
          );
        }
        if (status == 'ok') {
          return const IntegrityVerdict(status: IntegrityStatus.ok);
        }
      }
      if (raw == 'compromised') {
        return const IntegrityVerdict(
          status: IntegrityStatus.compromised,
          reason: 'Device integrity check failed',
        );
      }
      if (raw == 'ok') {
        return const IntegrityVerdict(status: IntegrityStatus.ok);
      }
      return const IntegrityVerdict(
        status: IntegrityStatus.unknown,
        reason: 'Integrity status unknown',
      );
    } on Object {
      return const IntegrityVerdict(
        status: IntegrityStatus.unknown,
        reason: 'Integrity probe error',
      );
    }
  }
}
