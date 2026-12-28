#[macro_export]
macro_rules! print_safe {
    ($($arg:tt)*) => {
        $crate::output::print_safe(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println_safe {
    ($($arg:tt)*) => {
        $crate::output::println_safe(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! eprintln_safe {
    ($($arg:tt)*) => {
        $crate::output::eprintln_safe(format_args!($($arg)*))
    };
}
