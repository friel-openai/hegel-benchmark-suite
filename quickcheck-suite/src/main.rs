use quickcheck::{Arbitrary, Gen, QuickCheck, TestResult};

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

impl Arbitrary for LargeEnum {
    fn arbitrary(g: &mut Gen) -> Self {
        match u8::arbitrary(g) % 16 {
            0 => Self::V1(String::arbitrary(g)),
            1 => Self::V2(String::arbitrary(g)),
            2 => Self::V3(String::arbitrary(g)),
            3 => Self::V4(String::arbitrary(g)),
            4 => Self::V5(String::arbitrary(g)),
            5 => Self::V6(String::arbitrary(g)),
            6 => Self::V7(String::arbitrary(g)),
            7 => Self::V8(String::arbitrary(g)),
            8 => Self::V9(String::arbitrary(g)),
            9 => Self::V10(String::arbitrary(g)),
            10 => Self::V11(String::arbitrary(g)),
            11 => Self::V12(String::arbitrary(g)),
            12 => Self::V13(String::arbitrary(g)),
            13 => Self::V14(String::arbitrary(g)),
            14 => Self::V15(String::arbitrary(g)),
            _ => Self::V16(String::arbitrary(g)),
        }
    }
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

fn startup() {
    QuickCheck::new()
        .tests(1)
        .quicktest((|_: ()| true) as fn(()) -> bool)
        .unwrap();
}

fn scalar_pass() {
    QuickCheck::new()
        .tests(100)
        .quicktest((|_: [i32; 8]| true) as fn([i32; 8]) -> bool)
        .unwrap();
}

fn nested_collections() {
    QuickCheck::new()
        .tests(100)
        .quicktest((|_: [[u8; 8]; 16]| true) as fn([[u8; 8]; 16]) -> bool)
        .unwrap();
}

fn shrink_fail() {
    let _ = QuickCheck::new()
        .tests(100)
        .quicktest((|values: Vec<i32>| {
            TestResult::from_bool(values.len() == buggy_sort(&values).len())
        }) as fn(Vec<i32>) -> TestResult);
}

fn large_enum() {
    QuickCheck::new()
        .tests(100)
        .quicktest((|_: LargeEnum| true) as fn(LargeEnum) -> bool)
        .unwrap();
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
