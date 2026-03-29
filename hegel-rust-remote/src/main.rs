use hegel::generators as gs;
use hegel::{Generator, Hegel, Settings, TestCase};

#[derive(Clone, Debug)]
enum LargeEnum {
    V1(String),
    V2(String),
    V3(String),
    V4(String),
    V5(String),
    V6(String),
    V7(String),
    V8(String),
    V9(String),
    V10(String),
    V11(String),
    V12(String),
    V13(String),
    V14(String),
    V15(String),
    V16(String),
}

fn main() {
    if let Ok(server_bin) = std::env::var("HEGEL_RUST_REMOTE_SERVER_BIN") {
        unsafe {
            std::env::set_var("HEGEL_SERVER_COMMAND", server_bin);
        }
    }

    let workload = std::env::args().nth(1).expect("missing workload");
    let reps: usize = std::env::args()
        .nth(2)
        .expect("missing reps")
        .parse()
        .expect("invalid reps");

    for _ in 0..reps {
        match workload.as_str() {
            "startup" => startup(),
            "scalar-pass" => scalar_pass(),
            "nested-collections" => nested_collections(),
            "shrink-fail" => shrink_fail(),
            "large-enum" => large_enum(),
            other => panic!("unknown workload: {other}"),
        }
    }
}

fn startup() {
    Hegel::new(|_tc: TestCase| {})
        .settings(Settings::new().test_cases(1).database(None).derandomize(true))
        .run();
}

fn scalar_pass() {
    Hegel::new(|tc: TestCase| {
        let _: [i32; 8] = tc.draw(gs::arrays(gs::integers::<i32>()));
    })
    .settings(Settings::new().test_cases(100).database(None).derandomize(true))
    .run();
}

fn nested_collections() {
    Hegel::new(|tc: TestCase| {
        let _: [[u8; 8]; 16] = tc.draw(gs::arrays(gs::arrays(gs::integers::<u8>())));
    })
    .settings(Settings::new().test_cases(100).database(None).derandomize(true))
    .run();
}

fn shrink_fail() {
    let _ = std::panic::catch_unwind(|| {
        Hegel::new(|tc: TestCase| {
            let values: Vec<i32> = tc.draw(gs::vecs(gs::integers::<i32>().min_value(0).max_value(8)));
            assert_eq!(values.len(), buggy_sort(&values).len());
        })
        .settings(Settings::new().test_cases(100).database(None).derandomize(true))
        .run();
    });
}

fn large_enum() {
    Hegel::new(|tc: TestCase| {
        let _ = tc.draw(large_enum_generator());
    })
    .settings(Settings::new().test_cases(100).database(None).derandomize(true))
    .run();
}

fn large_enum_generator() -> impl Generator<LargeEnum> {
    let text = || gs::text().min_size(0).max_size(16);
    hegel::one_of!(
        text().map(LargeEnum::V1),
        text().map(LargeEnum::V2),
        text().map(LargeEnum::V3),
        text().map(LargeEnum::V4),
        text().map(LargeEnum::V5),
        text().map(LargeEnum::V6),
        text().map(LargeEnum::V7),
        text().map(LargeEnum::V8),
        text().map(LargeEnum::V9),
        text().map(LargeEnum::V10),
        text().map(LargeEnum::V11),
        text().map(LargeEnum::V12),
        text().map(LargeEnum::V13),
        text().map(LargeEnum::V14),
        text().map(LargeEnum::V15),
        text().map(LargeEnum::V16),
    )
}

fn buggy_sort<T: Clone + Ord>(list: &[T]) -> Vec<T> {
    if list.is_empty() {
        vec![]
    } else {
        let pivot = &list[0];
        let mut result = buggy_sort(
            &list[1..]
                .iter()
                .filter(|&value| value < pivot)
                .cloned()
                .collect::<Vec<_>>(),
        );
        result.push(pivot.clone());
        result.extend(
            buggy_sort(
                &list[1..]
                    .iter()
                    .filter(|&value| value > pivot)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
            .iter()
            .cloned(),
        );
        result
    }
}
