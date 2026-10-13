//! FEAT-054: write cover battery profile report (synthetic; no PII).

use std::fs;
use std::path::PathBuf;

use sovereign_network::{profile_all_modes, profile_report_markdown};

#[test]
fn write_cover_battery_profile_report() {
    let profiles = profile_all_modes();
    let device_note = if std::env::var("SOVEREIGN_COVER_DEVICE").ok().as_deref() == Some("1") {
        "Device flag set — run adb/Instruments per methodology in report; this artifact remains synthetic baseline."
    } else {
        "Host/CI: **synthetic harness only** (no Android/iOS device attached). Real-device batterystats path documented in report; soft gap same pattern as FEAT-044/051."
    };
    let md = profile_report_markdown(&profiles, device_note);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("stages/03_verify/output");
    fs::create_dir_all(&root).expect("dir");
    let path = root.join("cover-battery-profile.md");
    fs::write(&path, &md).expect("write");
    let body = fs::read_to_string(&path).expect("read");
    assert!(body.contains("FEAT-054"));
    assert!(body.contains("Recommended beta"));
    assert!(!body.contains("Sov_"));
}
