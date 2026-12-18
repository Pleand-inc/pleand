use std::cmp::Ordering;
use std::fmt;

const BEYOND_THE_DIGITS: u128 = 10_u128.pow(38);

const MOST_PLACES: u8 = 38;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal {
    digits: [u8; 16],
    places: u8,
    negative: bool,
}

fn power(places: u8) -> Option<u128> {
    10_u128.checked_pow(u32::from(places))
}

fn without(factor: u128, number: u128) -> Option<u128> {
    number.is_multiple_of(factor).then(|| number / factor)
}

fn without_a_ten(one: u128, other: u128) -> Option<(u128, u128)> {
    let split = |of_one, of_other| Some((without(of_one, one)?, without(of_other, other)?));
    split(10, 1)
        .or_else(|| split(1, 10))
        .or_else(|| split(2, 5))
        .or_else(|| split(5, 2))
}

impl Decimal {
    pub(crate) fn read(written: &str) -> Option<Self> {
        let (whole, fraction) = written.split_once('.')?;
        let fraction = fraction.trim_end_matches('0');
        let digits = format!("{whole}{fraction}").parse().ok()?;
        Self::of(digits, u8::try_from(fraction.len()).ok()?)
    }

    fn of(digits: u128, places: u8) -> Option<Self> {
        let mut digits = digits;
        let mut places = places;
        while places > 0 && digits.is_multiple_of(10) {
            digits /= 10;
            places -= 1;
        }
        (digits < BEYOND_THE_DIGITS && places <= MOST_PLACES).then(|| Self {
            digits: digits.to_ne_bytes(),
            places,
            negative: false,
        })
    }

    fn digits(self) -> u128 {
        u128::from_ne_bytes(self.digits)
    }

    fn signed(self, negative: bool) -> Self {
        Self {
            negative: negative && self.digits() != 0,
            ..self
        }
    }

    pub(crate) fn negated(self) -> Self {
        self.signed(!self.negative)
    }

    pub(crate) fn plus(self, other: Self) -> Option<Self> {
        let places = self.places.max(other.places);
        let one = self.digits().checked_mul(power(places - self.places)?)?;
        let two = other.digits().checked_mul(power(places - other.places)?)?;
        if self.negative == other.negative {
            return Some(Self::of(one.checked_add(two)?, places)?.signed(self.negative));
        }
        match one.checked_sub(two) {
            Some(rest) => Some(Self::of(rest, places)?.signed(self.negative)),
            None => Some(Self::of(two - one, places)?.signed(other.negative)),
        }
    }

    pub(crate) fn minus(self, other: Self) -> Option<Self> {
        self.plus(other.negated())
    }

    pub(crate) fn times(self, other: Self) -> Option<Self> {
        let mut one = self.digits();
        let mut two = other.digits();
        let mut places = self.places + other.places;
        while places > 0 {
            let Some(split) = without_a_ten(one, two) else {
                break;
            };
            (one, two) = split;
            places -= 1;
        }
        Some(Self::of(one.checked_mul(two)?, places)?.signed(self.negative != other.negative))
    }

    pub(crate) fn rounded(self, places: u8) -> Option<Self> {
        if places >= self.places {
            return Some(self);
        }
        let dropped = power(self.places - places)?;
        let rest = self.digits() % dropped;
        let kept = self.digits() / dropped + u128::from(rest * 2 >= dropped);
        Some(Self::of(kept, places)?.signed(self.negative))
    }

    fn size(self) -> (u128, u128) {
        let one = power(self.places).unwrap_or(BEYOND_THE_DIGITS);
        let up = power(MOST_PLACES - self.places).unwrap_or(1);
        (self.digits() / one, self.digits() % one * up)
    }

    pub(crate) fn compared(self, other: Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.size().cmp(&other.size()),
            (true, true) => other.size().cmp(&self.size()),
        }
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let places = usize::from(self.places);
        let digits = format!("{:0>width$}", self.digits(), width = places + 1);
        let (whole, fraction) = digits
            .split_at_checked(digits.len() - places)
            .unwrap_or((&digits, ""));
        let sign = if self.negative { "-" } else { "" };
        let point = if fraction.is_empty() { "" } else { "." };
        write!(formatter, "{sign}{whole}{point}{fraction}")
    }
}
