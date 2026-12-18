struct Search {
    next: Vec<Vec<usize>>,
    order: Vec<Option<usize>>,
    low: Vec<usize>,
    held: Vec<bool>,
    stack: Vec<usize>,
    visited: usize,
    groups: Vec<Vec<usize>>,
}

impl Search {
    fn order_of(&self, node: usize) -> Option<usize> {
        self.order.get(node).copied().flatten()
    }

    fn low_of(&self, node: usize) -> usize {
        self.low.get(node).copied().unwrap_or_default()
    }

    fn visit(&mut self, node: usize) {
        if let Some(order) = self.order.get_mut(node) {
            *order = Some(self.visited);
        }
        if let Some(low) = self.low.get_mut(node) {
            *low = self.visited;
        }
        if let Some(held) = self.held.get_mut(node) {
            *held = true;
        }
        self.visited += 1;
        self.stack.push(node);
    }

    fn lower(&mut self, node: usize, value: usize) {
        if let Some(low) = self.low.get_mut(node) {
            *low = (*low).min(value);
        }
    }

    fn close(&mut self, node: usize) {
        let mut group = Vec::new();
        while let Some(member) = self.stack.pop() {
            if let Some(held) = self.held.get_mut(member) {
                *held = false;
            }
            group.push(member);
            if member == node {
                break;
            }
        }
        group.sort_unstable();
        self.groups.push(group);
    }

    fn from(&mut self, root: usize) {
        self.visit(root);
        let mut path = vec![(root, 0)];
        while let Some((node, edge)) = path.pop() {
            let target = self.next.get(node).and_then(|next| next.get(edge)).copied();
            if let Some(target) = target {
                path.push((node, edge + 1));
                match self.order_of(target) {
                    None => {
                        self.visit(target);
                        path.push((target, 0));
                    }
                    Some(order) => {
                        if self.held.get(target).copied().unwrap_or_default() {
                            self.lower(node, order);
                        }
                    }
                }
                continue;
            }
            if let Some((parent, _)) = path.last() {
                let parent = *parent;
                self.lower(parent, self.low_of(node));
            }
            if Some(self.low_of(node)) == self.order_of(node) {
                self.close(node);
            }
        }
    }
}

#[must_use]
pub fn groups_with_those_they_use_first(count: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut next = vec![Vec::new(); count];
    for (from, to) in edges {
        if let Some(targets) = next.get_mut(*from) {
            targets.push(*to);
        }
    }
    let mut search = Search {
        next,
        order: vec![None; count],
        low: vec![0; count],
        held: vec![false; count],
        stack: Vec::new(),
        visited: 0,
        groups: Vec::new(),
    };
    for root in 0..count {
        if search.order_of(root).is_none() {
            search.from(root);
        }
    }
    search.groups
}
