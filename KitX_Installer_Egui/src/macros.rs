#[macro_export]
macro_rules! report_error {
    ($content:expr) => {
        println!($content);
        eprintln!($content);
    };
}
