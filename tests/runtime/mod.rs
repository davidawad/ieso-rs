//! Runs async integration tests with the Tokio features already enabled by the client dependencies.

use std::future::Future;

/// Runs `test` to completion on a new current-thread runtime with the I/O
/// and time drivers, the runtime `#[tokio::test]` builds.
pub fn block_on<F: Future>(test: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the test runtime builds")
        .block_on(test)
}
