use criterion::{criterion_group, criterion_main, Criterion};
use std::path::PathBuf;
use std::process::Command;

fn bench_command(criterion: &mut Criterion) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut group = criterion.benchmark_group("property_testing_suite");
    group.sample_size(10);
    group.warm_up_time(std::time::Duration::from_secs(1));
    group.measurement_time(std::time::Duration::from_secs(3));

    let mut bins = vec![
        (
            "hegel-classic",
            root.join("hegel-classic/target/release/hegel-classic"),
            None,
        ),
        (
            "hegel-rust-linked",
            root.join("hegel-rust-linked/target/release/hegel-rust-linked"),
            None,
        ),
        ("proptest", root.join("target/release/proptest-suite"), None),
        ("quickcheck", root.join("target/release/quickcheck-suite"), None),
    ];

    if let Ok(server_bin) = std::env::var("HEGEL_RUST_REMOTE_SERVER_BIN") {
        bins.insert(
            1,
            (
                "hegel-rust-remote",
                root.join("hegel-rust-remote/target/release/hegel-rust-remote"),
                Some(server_bin),
            ),
        );
    }

    for workload in [
        "startup",
        "scalar-pass",
        "nested-collections",
        "shrink-fail",
        "large-enum",
    ] {
        for (name, binary, server_bin) in &bins {
            let benchmark_id = format!("{name}/{workload}");
            group.bench_function(benchmark_id, |bencher| {
                bencher.iter(|| {
                    let mut command = Command::new(binary);
                    if let Some(server_bin) = server_bin {
                        command.env("HEGEL_RUST_REMOTE_SERVER_BIN", server_bin);
                    }
                    let output = command.arg(workload).arg("10").output().unwrap_or_else(|error| {
                        panic!("failed to run {}: {}", binary.display(), error)
                    });
                    assert!(
                        output.status.success(),
                        "command failed: {}\nstdout:\n{}\nstderr:\n{}",
                        binary.display(),
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                });
            });
        }
    }

    group.finish();
}

criterion_group!(benches, bench_command);
criterion_main!(benches);
