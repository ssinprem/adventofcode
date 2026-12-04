pub fn _pause() {
    use std::io;
    use std::io::prelude::*;
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();

    write!(stdout, "Press any key to continue...").unwrap();
    stdout.flush().unwrap();

    let _ = stdin.read(&mut [0u8]).unwrap();
}

pub fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

pub fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}

#[macro_export]
macro_rules! test_case {
    (
        $fn_name:ident,
        $solver:path,
        $expect:expr,
        $input:expr
    ) => {
        #[test]
        fn $fn_name() {
            let input = $input.to_string();
            assert_eq!($solver(input), $expect);
        }
    };
}

#[macro_export]
macro_rules! test_cases {
    (
        $fn_name:ident,
        $solver1:path,
        $expect1:expr,
        $solver2:path,
        $expect2:expr,
        $input:expr
    ) => {
        paste::paste! {
        #[test]
        fn [< $fn_name _part1 >]() {
            let input = $input.to_string();
            assert_eq!($solver1(input),$expect1);
        }

        #[test]
        fn [< $fn_name _part2 >]() {
            let input = $input.to_string();
            assert_eq!($solver2(input),$expect2);
        }
        }
    };
}

#[macro_export]
macro_rules! test_case_n {
    (
        $fn_name:ident,
        $input:expr,
        $( $part:ident: ($solver:path, $expect:expr $(, $args:expr)*) ),+
    ) => {
        paste::paste! {
            $(
                #[test]
                fn [< $fn_name _ $part >]() {
                    let input = $input.to_string();
                    assert_eq!($solver(input $(, $args)*), $expect);
                }
            )+
        }
    };
}

#[macro_export]
macro_rules! test_case_n_ignore {
    (
        $fn_name:ident,
        $input:expr,
        $( $part:ident: ($solver:path, $expect:expr $(, $args:expr)*) ),+
    ) => {
        paste::paste! {
            $(
                #[test]
                #[ignore]
                fn [< $fn_name _ $part >]() {
                    let input = $input.to_string();
                    assert_eq!($solver(input $(, $args)*), $expect);
                }
            )+
        }
    };
}
