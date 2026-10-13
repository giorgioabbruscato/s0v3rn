//! FEAT-053: write baseline load report under stages/03_verify/output/ (local only).

use std::fs;
use std::path::PathBuf;

use sovereign_network::{LoadConfig, TestNetwork};

#[test]
fn write_network_load_baseline_report() {
    let mut net = TestNetwork::new_ten_nodes();
    let cfg = LoadConfig::from_env();
    let report = net.run_baseline(&cfg).expect("baseline");
    assert!(report.sustained.samples > 0);
    assert!(report.swarm_failure.onion_ok_after);

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("stages/03_verify/output");
    fs::create_dir_all(&root).expect("output dir");
    let path = root.join("network-load-baseline.md");
    fs::write(&path, report.to_markdown()).expect("write report");
    let body = fs::read_to_string(&path).expect("read");
    assert!(body.contains("FEAT-053"));
    assert!(body.contains("p95"));
}
