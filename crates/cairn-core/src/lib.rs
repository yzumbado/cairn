pub mod event_log;
pub mod events;
pub mod graph;
pub mod parse;
pub mod plan;

#[cfg(test)]
mod tests {
    #[test]
    fn smoke_test() {
        assert_eq!(2 + 2, 4);
    }
}
