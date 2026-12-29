enum Step {
    LookAt(usize),
    Place(usize),
}

pub(crate) fn each_after_what_goes_first(goes_first: &[Vec<usize>]) -> Vec<usize> {
    let mut seen = vec![false; goes_first.len()];
    let mut order = Vec::new();
    for start in 0..goes_first.len() {
        let mut waiting = vec![Step::LookAt(start)];
        while let Some(step) = waiting.pop() {
            match step {
                Step::Place(at) => order.push(at),
                Step::LookAt(at) => {
                    let Some(seen) = seen.get_mut(at).filter(|seen| !**seen) else {
                        continue;
                    };
                    *seen = true;
                    waiting.push(Step::Place(at));
                    let before_it = goes_first.get(at).map_or(&[][..], Vec::as_slice);
                    waiting.extend(before_it.iter().rev().copied().map(Step::LookAt));
                }
            }
        }
    }
    order
}
