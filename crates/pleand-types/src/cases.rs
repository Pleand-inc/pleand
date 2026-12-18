use std::collections::{HashMap, HashSet};
use std::mem;

use crate::witness::{text_of, Step};

pub(crate) const ANY: usize = 0;

const ROWS_THAT_ARE_COMPARED: usize = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Enumeration {
    Option,
    OnDrift,
    Declared(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Constructor {
    Bool(bool),
    Int(i64),
    Text(String),
    Tuple,
    Variant {
        enumeration: Enumeration,
        place: usize,
    },
}

#[derive(Clone)]
struct ListPattern {
    first: Vec<usize>,
    has_a_rest: bool,
}

impl ListPattern {
    fn takes(&self, lists: ListsOfALength) -> bool {
        if self.has_a_rest {
            return self.first.len() <= lists.length;
        }
        !lists.and_longer && self.first.len() == lists.length
    }
}

#[derive(Clone, Copy)]
struct ListsOfALength {
    length: usize,
    and_longer: bool,
}

struct RowOfALength {
    rest: Row,
    list: Option<ListPattern>,
}

enum Node {
    Any,
    Of {
        constructor: Constructor,
        parts: Vec<usize>,
    },
    List(ListPattern),
}

struct Cell {
    node: usize,
    next: Option<usize>,
    takes_all: bool,
}

#[derive(Debug, Clone, Copy)]
struct Row {
    case: usize,
    cell: Option<usize>,
}

struct Group {
    step: Step,
    rows: Vec<Row>,
}

struct State {
    rows: Vec<Row>,
    trail: Option<usize>,
}

struct Trail {
    step: Step,
    before: Option<usize>,
}

pub(crate) struct Outcome {
    pub(crate) missing: Option<String>,
    pub(crate) reached: Vec<bool>,
}

struct Variants {
    all: Vec<(String, usize)>,
    places: HashMap<String, usize>,
}

pub(crate) struct Cases {
    nodes: Vec<Node>,
    roots: Vec<usize>,
    enumerations: HashMap<Enumeration, Variants>,
    cells: Vec<Cell>,
    trails: Vec<Trail>,
    left_to_compare: Option<usize>,
}

fn order_of(constructor: &Constructor) -> usize {
    match constructor {
        Constructor::Bool(is_true) => usize::from(!is_true),
        Constructor::Variant { place, .. } => *place,
        Constructor::Int(_) | Constructor::Text(_) | Constructor::Tuple => 1,
    }
}

impl Cases {
    pub(crate) fn new() -> Self {
        Self {
            nodes: vec![Node::Any],
            roots: Vec::new(),
            enumerations: HashMap::new(),
            cells: Vec::new(),
            trails: Vec::new(),
            left_to_compare: Some(ROWS_THAT_ARE_COMPARED),
        }
    }

    pub(crate) fn add(&mut self, node: usize) {
        self.roots.push(node);
    }

    fn node(&mut self, node: Node) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    pub(crate) fn of(&mut self, constructor: Constructor, parts: Vec<usize>) -> usize {
        self.node(Node::Of { constructor, parts })
    }

    pub(crate) fn list(&mut self, first: Vec<usize>, has_a_rest: bool) -> usize {
        if first.is_empty() && has_a_rest {
            return ANY;
        }
        self.node(Node::List(ListPattern { first, has_a_rest }))
    }

    pub(crate) fn learn(
        &mut self,
        enumeration: Enumeration,
        variants: impl FnOnce() -> Vec<(String, usize)>,
    ) {
        self.enumerations.entry(enumeration).or_insert_with(|| {
            let all = variants();
            let places = all
                .iter()
                .enumerate()
                .map(|(place, (name, _))| (name.clone(), place))
                .collect();
            Variants { all, places }
        });
    }

    pub(crate) fn variant(&self, enumeration: Enumeration, name: &str) -> Option<Constructor> {
        let place = self.enumerations.get(&enumeration)?.places.get(name)?;
        Some(Constructor::Variant {
            enumeration,
            place: *place,
        })
    }

    fn compare(&mut self, rows: usize) {
        self.left_to_compare = self.left_to_compare.and_then(|left| left.checked_sub(rows));
    }

    fn cell(&mut self, node: usize, next: Option<usize>) -> usize {
        let takes_all = node == ANY && self.takes_all(next);
        self.cells.push(Cell {
            node,
            next,
            takes_all,
        });
        self.cells.len() - 1
    }

    fn takes_all(&self, cell: Option<usize>) -> bool {
        cell.and_then(|cell| self.cells.get(cell))
            .is_none_or(|cell| cell.takes_all)
    }

    fn first_of(&self, row: Row) -> (usize, Option<usize>) {
        row.cell
            .and_then(|cell| self.cells.get(cell))
            .map_or((ANY, None), |cell| (cell.node, cell.next))
    }

    fn with_cells(&mut self, row: Row, nodes: &[usize]) -> Row {
        self.compare(1 + nodes.len());
        let mut cell = row.cell;
        for node in nodes.iter().rev() {
            cell = Some(self.cell(*node, cell));
        }
        Row {
            case: row.case,
            cell,
        }
    }

    fn after(&mut self, trail: Option<usize>, step: Step) -> usize {
        self.trails.push(Trail {
            step,
            before: trail,
        });
        self.trails.len() - 1
    }

    fn witness(&self, trail: Option<usize>) -> String {
        let mut steps = Vec::new();
        let mut place = trail;
        while let Some(trail) = place.and_then(|place| self.trails.get(place)) {
            steps.push(trail.step.clone());
            place = trail.before;
        }
        text_of(&mut steps)
    }

    pub(crate) fn outcome(mut self) -> Option<Outcome> {
        let mut outcome = Outcome {
            missing: None,
            reached: vec![false; self.roots.len()],
        };
        let roots = mem::take(&mut self.roots);
        let rows = roots
            .iter()
            .enumerate()
            .map(|(case, node)| self.with_cells(Row { case, cell: None }, &[*node]))
            .collect();
        let mut waiting = vec![State { rows, trail: None }];
        while let Some(State { mut rows, trail }) = waiting.pop() {
            if rows.is_empty() {
                outcome.missing.get_or_insert_with(|| self.witness(trail));
                continue;
            }
            let all = rows.iter().position(|row| self.takes_all(row.cell));
            if all == Some(0) {
                if let Some(is_reached) = rows
                    .first()
                    .and_then(|row| outcome.reached.get_mut(row.case))
                {
                    *is_reached = true;
                }
                continue;
            }
            if let Some(place) = all {
                rows.truncate(place + 1);
            }
            let are_reached = rows
                .iter()
                .all(|row| outcome.reached.get(row.case).copied().unwrap_or(true));
            if are_reached && (all.is_some() || outcome.missing.is_some()) {
                continue;
            }
            let groups = self.groups(&rows);
            self.left_to_compare?;
            for group in groups.into_iter().rev() {
                let trail = Some(self.after(trail, group.step));
                waiting.push(State {
                    rows: group.rows,
                    trail,
                });
            }
        }
        Some(outcome)
    }

    fn groups(&mut self, rows: &[Row]) -> Vec<Group> {
        let first = rows
            .iter()
            .map(|row| self.first_of(*row).0)
            .find(|node| *node != ANY);
        match first.and_then(|node| self.nodes.get(node)) {
            Some(Node::Of { constructor, .. }) => {
                let constructor = constructor.clone();
                self.groups_of_constructors(rows, &constructor)
            }
            Some(Node::List(_)) => self.groups_of_lengths(rows),
            Some(Node::Any) | None => vec![Group {
                step: Step::Any,
                rows: rows
                    .iter()
                    .map(|row| self.with_cells(self.after_the_first(*row), &[]))
                    .collect(),
            }],
        }
    }

    fn after_the_first(&self, row: Row) -> Row {
        Row {
            case: row.case,
            cell: self.first_of(row).1,
        }
    }

    fn named_constructors(&self, rows: &[Row]) -> Vec<(Constructor, usize)> {
        let mut seen = HashSet::new();
        let mut named = Vec::new();
        for row in rows {
            let (node, _) = self.first_of(*row);
            if let Some(Node::Of { constructor, parts }) = self.nodes.get(node) {
                if seen.insert(constructor) {
                    named.push((constructor.clone(), parts.len()));
                }
            }
        }
        named
    }

    fn groups_of_constructors(&mut self, rows: &[Row], family: &Constructor) -> Vec<Group> {
        let named = self.named_constructors(rows);
        let places: HashMap<&Constructor, usize> = named
            .iter()
            .enumerate()
            .map(|(place, (constructor, _))| (constructor, place))
            .collect();
        let mut groups: Vec<Vec<Row>> = vec![Vec::new(); named.len()];
        let mut others = Vec::new();
        for row in rows {
            if self.left_to_compare.is_none() {
                break;
            }
            let rest = self.after_the_first(*row);
            let found = match self.nodes.get(self.first_of(*row).0) {
                Some(Node::Of { constructor, parts }) => {
                    places.get(constructor).map(|place| (*place, parts.clone()))
                }
                Some(Node::Any | Node::List(_)) | None => None,
            };
            if let Some((place, parts)) = found {
                let row = self.with_cells(rest, &parts);
                if let Some(group) = groups.get_mut(place) {
                    group.push(row);
                }
                continue;
            }
            others.push(self.with_cells(rest, &[]));
            for (group, (_, parts)) in groups.iter_mut().zip(&named) {
                group.push(self.with_cells(rest, &vec![ANY; *parts]));
            }
        }
        let mut found: Vec<(usize, Group)> = named
            .iter()
            .zip(groups)
            .map(|((constructor, parts), rows)| {
                let step = self.step_of(constructor, Some(*parts));
                (order_of(constructor), Group { step, rows })
            })
            .collect();
        if let Some((order, step)) = self.first_that_is_missing(family, &named) {
            found.push((order, Group { step, rows: others }));
        }
        found.sort_by_key(|(order, _)| *order);
        found.into_iter().map(|(_, group)| group).collect()
    }

    fn step_of(&self, constructor: &Constructor, parts: Option<usize>) -> Step {
        match constructor {
            Constructor::Bool(is_true) => Step::word(is_true.to_string()),
            Constructor::Int(_) | Constructor::Text(_) => Step::Any,
            Constructor::Tuple => Step::tuple(parts.unwrap_or_default()),
            Constructor::Variant { enumeration, place } => {
                let (name, holds) = self
                    .enumerations
                    .get(enumeration)
                    .and_then(|variants| variants.all.get(*place))
                    .cloned()
                    .unwrap_or_default();
                match parts {
                    Some(parts) => Step::variant(name, parts),
                    None => Step::variant_of_any(name, holds),
                }
            }
        }
    }

    fn first_that_is_missing(
        &self,
        family: &Constructor,
        named: &[(Constructor, usize)],
    ) -> Option<(usize, Step)> {
        let orders: HashSet<usize> = named
            .iter()
            .map(|(constructor, _)| order_of(constructor))
            .collect();
        let first_of = |count: usize| (0..count).find(|order| !orders.contains(order));
        match family {
            Constructor::Int(_) | Constructor::Text(_) => Some((0, Step::Any)),
            Constructor::Tuple => None,
            Constructor::Bool(_) => {
                first_of(2).map(|order| (order, Step::word((order == 0).to_string())))
            }
            Constructor::Variant { enumeration, .. } => {
                let count = self.enumerations.get(enumeration)?.all.len();
                first_of(count).map(|place| {
                    let missing = Constructor::Variant {
                        enumeration: *enumeration,
                        place,
                    };
                    (place, self.step_of(&missing, None))
                })
            }
        }
    }

    fn row_of_a_length(&self, row: Row) -> RowOfALength {
        let (node, next) = self.first_of(row);
        RowOfALength {
            rest: Row {
                case: row.case,
                cell: next,
            },
            list: match self.nodes.get(node) {
                Some(Node::List(list)) => Some(list.clone()),
                Some(Node::Any | Node::Of { .. }) | None => None,
            },
        }
    }

    fn lengths(&mut self, rows: &[RowOfALength]) -> Vec<(ListsOfALength, bool)> {
        let lists = || rows.iter().filter_map(|row| row.list.as_ref());
        let longest = lists()
            .map(|list| list.first.len())
            .max()
            .unwrap_or_default();
        let mut lengths = Vec::new();
        for length in 0..=longest + 1 {
            self.compare(rows.len());
            if self.left_to_compare.is_none() {
                break;
            }
            let of_a_length = ListsOfALength {
                length,
                and_longer: length > longest,
            };
            let is_named = lists().any(|list| list.takes(of_a_length));
            lengths.push((of_a_length, is_named));
        }
        lengths
    }

    fn groups_of_lengths(&mut self, rows: &[Row]) -> Vec<Group> {
        let rows: Vec<RowOfALength> = rows.iter().map(|row| self.row_of_a_length(*row)).collect();
        let lengths = self.lengths(&rows);
        let first_without_a_name = lengths.iter().position(|(_, is_named)| !is_named);
        let mut groups = Vec::new();
        for (place, (lists, is_named)) in lengths.into_iter().enumerate() {
            if !is_named && Some(place) != first_without_a_name {
                continue;
            }
            let cells = if is_named { lists.length } else { 0 };
            groups.push(Group {
                step: Step::list(lists.length, (lists.and_longer, is_named)),
                rows: self.rows_of_a_length(&rows, (lists, cells)),
            });
        }
        groups
    }

    fn rows_of_a_length(
        &mut self,
        rows: &[RowOfALength],
        lists_and_cells: (ListsOfALength, usize),
    ) -> Vec<Row> {
        let (lists, cells) = lists_and_cells;
        let mut taken = Vec::new();
        for row in rows {
            if self.left_to_compare.is_none() {
                break;
            }
            let mut nodes = match &row.list {
                Some(list) if list.takes(lists) => list.first.clone(),
                Some(_) => continue,
                None => Vec::new(),
            };
            nodes.resize(cells, ANY);
            taken.push(self.with_cells(row.rest, &nodes));
        }
        taken
    }
}
