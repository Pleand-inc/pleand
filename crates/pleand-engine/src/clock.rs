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

#[cfg(test)]
mod tests {
    use super::{Clock, Duration, Instant, SystemTime};

    const HOUR: Duration = Duration::from_hours(1);
    const MINUTE: Duration = Duration::from_mins(1);

    #[test]
    fn a_time_is_over_when_one_of_the_two_clocks_says_so() {
        let now = Clock::started();
        let of_a_computer_that_slept = Clock {
            of_the_day: SystemTime::now() - HOUR,
            ..now
        };
        let of_a_day_that_was_set_back = Clock {
            while_awake: Instant::now().checked_sub(HOUR).unwrap(),
            ..now
        };
        let of_a_day_that_is_still_to_come = Clock {
            of_the_day: SystemTime::now() + HOUR,
            ..now
        };

        assert!(now.is_within(MINUTE));
        assert!(!of_a_computer_that_slept.is_within(MINUTE));
        assert!(!of_a_day_that_was_set_back.is_within(MINUTE));
        assert!(!of_a_day_that_is_still_to_come.is_within(MINUTE));
    }
}
