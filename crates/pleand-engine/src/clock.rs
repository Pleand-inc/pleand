use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Clock {
    while_awake: Instant,
    of_the_day: SystemTime,
}

impl Clock {
    pub(crate) fn started() -> Self {
        Self {
            while_awake: Instant::now(),
            of_the_day: SystemTime::now(),
        }
    }

    pub(crate) fn is_within(&self, time: Duration) -> bool {
        let of_the_day = self.of_the_day.elapsed();
        self.while_awake.elapsed() < time && of_the_day.is_ok_and(|elapsed| elapsed < time)
    }
}
