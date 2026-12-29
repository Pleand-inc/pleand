use std::io;
use std::panic;
use std::thread;

const STACK_OF_A_CHECK: usize = 16 * 1024 * 1024;

pub fn on_the_stack_of_a_check<T: Send>(work: impl FnOnce() -> T + Send) -> io::Result<T> {
    thread::scope(|scope| {
        let worker = thread::Builder::new()
            .stack_size(STACK_OF_A_CHECK)
            .spawn_scoped(scope, work)?;
        Ok(worker
            .join()
            .unwrap_or_else(|stop| panic::resume_unwind(stop)))
    })
}
