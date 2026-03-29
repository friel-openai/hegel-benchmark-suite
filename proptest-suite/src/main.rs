use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

#[derive(Clone, Debug)]
#[allow(dead_code)]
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

fn runner() -> TestRunner {
    TestRunner::new(Config {
        cases: 100,
        failure_persistence: None,
        ..Config::default()
    })
}

fn startup() {
    let mut runner = runner();
    runner.run(&Just(()), |_| Ok(())).unwrap();
}

fn scalar_pass() {
    let mut runner = runner();
    runner.run(&any::<[i32; 8]>(), |_| Ok(())).unwrap();
}

fn nested_collections() {
    let mut runner = runner();
    runner.run(&any::<[[u8; 8]; 16]>(), |_| Ok(())).unwrap();
}

fn shrink_fail() {
    let mut runner = runner();
    let _ = runner.run(&prop::collection::vec(0i32..=8, 0..100), |values| {
        prop_assert_eq!(values.len(), buggy_sort(&values).len());
        Ok(())
    });
}

fn large_enum() {
    let mut runner = runner();
    runner.run(&large_enum_strategy(), |_| Ok(())).unwrap();
}

fn large_enum_strategy() -> impl Strategy<Value = LargeEnum> {
    let text = || ".*".prop_map(|value| value);
    prop_oneof![
        text().prop_map(LargeEnum::V1),
        text().prop_map(LargeEnum::V2),
        text().prop_map(LargeEnum::V3),
        text().prop_map(LargeEnum::V4),
        text().prop_map(LargeEnum::V5),
        text().prop_map(LargeEnum::V6),
        text().prop_map(LargeEnum::V7),
        text().prop_map(LargeEnum::V8),
        text().prop_map(LargeEnum::V9),
        text().prop_map(LargeEnum::V10),
        text().prop_map(LargeEnum::V11),
        text().prop_map(LargeEnum::V12),
        text().prop_map(LargeEnum::V13),
        text().prop_map(LargeEnum::V14),
        text().prop_map(LargeEnum::V15),
        text().prop_map(LargeEnum::V16),
    ]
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
