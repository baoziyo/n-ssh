pub mod config;
pub mod error;
pub mod ffi;
pub mod keyring;
pub mod logging;
pub mod scp;
pub mod session;
pub mod ssh;

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}
