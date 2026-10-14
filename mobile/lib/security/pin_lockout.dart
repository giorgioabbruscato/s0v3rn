/// Progressive PIN unlock lockout (TASK-088 / MASVS-AUTH-1).
///
/// After each consecutive wrong PIN, the next attempt is delayed. At
/// [maxFailuresBeforeCooldown] failures, a longer cooldown applies. Successful
/// unlock resets the counter. State is attempt counts + timestamps only —
/// never PIN or PIN-derived material.
///
/// Example:
/// ```dart
/// final policy = PinLockoutPolicy();
/// final delay = policy.delayAfterFailures(3); // 4 seconds
/// ```
///
/// Errors: [PinLockoutException] when an attempt is made while locked.
///
/// Security: Auto-Wipe after N failures is product-gated and deferred — see
/// residual on TASK-088 / Phase 5 Auto-Wipe (TASK-103). This policy only
/// rate-limits interactive unlock.
class PinLockoutPolicy {
  /// Creates the default progressive lockout schedule.
  const PinLockoutPolicy();

  /// Progressive backoff after N consecutive failures (1-indexed failure count).
  ///
  /// Index 0 unused; after 1st failure wait [1]s, after 2nd [2]s, … capped at 300s.
  static const List<int> delaySecondsByFailureCount = <int>[
    0, // unused (0 failures)
    1,
    2,
    4,
    8,
    16,
    32,
    60,
    120,
    300,
  ];

  /// Consecutive failures before the long cooldown applies.
  static const int maxFailuresBeforeCooldown = 10;

  /// Cooldown after [maxFailuresBeforeCooldown] wrong PINs.
  static const Duration cooldownDuration = Duration(minutes: 15);

  /// Delay to apply after [failedAttempts] consecutive failures (just recorded).
  Duration delayAfterFailures(int failedAttempts) {
    if (failedAttempts <= 0) return Duration.zero;
    if (failedAttempts >= maxFailuresBeforeCooldown) return cooldownDuration;
    final idx = failedAttempts.clamp(
      0,
      delaySecondsByFailureCount.length - 1,
    );
    return Duration(seconds: delaySecondsByFailureCount[idx]);
  }
}

/// Thrown when unlock is attempted during a lockout window.
///
/// [code] is always `PIN_LOCKED`. Message is safe for UI (no PIN material).
class PinLockoutException implements Exception {
  PinLockoutException(this.remaining, {this.failedAttempts = 0})
      : code = 'PIN_LOCKED',
        message = remaining.inSeconds <= 1
            ? 'Too many attempts — try again in 1 second'
            : 'Too many attempts — try again in ${remaining.inSeconds} seconds';

  final String code;
  final String message;
  final Duration remaining;
  final int failedAttempts;

  @override
  String toString() => 'PinLockoutException($code)';
}

/// Persisted lockout state (counts + epoch ms only — never PIN).
class PinAttemptState {
  const PinAttemptState({
    this.failedAttempts = 0,
    this.unlockAvailableAtMs,
  });

  final int failedAttempts;

  /// Epoch ms when the next attempt is allowed; null if unlocked.
  final int? unlockAvailableAtMs;

  bool get isPristine => failedAttempts == 0 && unlockAvailableAtMs == null;

  PinAttemptState copyWith({
    int? failedAttempts,
    int? unlockAvailableAtMs,
    bool clearUnlockAt = false,
  }) {
    return PinAttemptState(
      failedAttempts: failedAttempts ?? this.failedAttempts,
      unlockAvailableAtMs: clearUnlockAt
          ? null
          : (unlockAvailableAtMs ?? this.unlockAvailableAtMs),
    );
  }
}

/// Survives process kill; must not store PIN material.
abstract class PinAttemptStore {
  Future<PinAttemptState> load();
  Future<void> save(PinAttemptState state);
  Future<void> clear();
}

/// In-memory store for tests / first-run without secure storage.
class MemoryPinAttemptStore implements PinAttemptStore {
  PinAttemptState _state = const PinAttemptState();

  @override
  Future<PinAttemptState> load() async => _state;

  @override
  Future<void> save(PinAttemptState state) async {
    _state = state;
  }

  @override
  Future<void> clear() async {
    _state = const PinAttemptState();
  }
}
