pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
pub mod window;
pub mod display;
pub mod event_tap;
pub mod observer;
pub mod skylight;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
