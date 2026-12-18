#![cfg(test)]

const TYPES: &str = "struct Branch { number: Int, children: List<Branch>, up: Option<Branch> }
enum Tree { Leaf, Node(Tree, (Int, Tree)), Many(List<Tree>) }
";

const DEEPEST_EXPRESSION: usize = 5;

const MOST_CALLS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    Int,
    Numbers,
    Branch,
    Branches,
    Tree,
    Trees,
}

const TYPES_OF_A_PARAMETER: [Ty; 6] = [
    Ty::Int,
    Ty::Numbers,
    Ty::Branch,
    Ty::Branches,
    Ty::Tree,
    Ty::Trees,
];

impl Ty {
    fn written(self) -> &'static str {
        match self {
            Self::Int => "Int",
            Self::Numbers => "List<Int>",
            Self::Branch => "Branch",
            Self::Branches => "List<Branch>",
            Self::Tree => "Tree",
            Self::Trees => "List<Tree>",
        }
    }

    fn inside(self) -> Option<Self> {
        match self {
            Self::Numbers => Some(Self::Int),
            Self::Branches => Some(Self::Branch),
            Self::Trees => Some(Self::Tree),
            Self::Int | Self::Branch | Self::Tree => None,
        }
    }

    fn start(self) -> &'static str {
        match self {
            Self::Int => "2",
            Self::Numbers => "[1, 2, 3]",
            Self::Branch => "Branch { number: 1, children: [Branch { number: 2, children: [] }, Branch { number: 3, children: [Branch { number: 4, children: [] }] }], up: Some(Branch { number: 5, children: [] }) }",
            Self::Branches => "[Branch { number: 2, children: [] }, Branch { number: 3, children: [Branch { number: 4, children: [] }] }]",
            Self::Tree => "Node(Node(Leaf, (1, Leaf)), (2, Many([Leaf, Node(Leaf, (3, Leaf))])))",
            Self::Trees => "[Leaf, Node(Leaf, (3, Many([Leaf])))]",
        }
    }
}

pub struct Maker {
    state: u64,
    names: Vec<(String, Ty)>,
    given: usize,
    calls: usize,
    parameters: [Ty; 2],
    smaller: usize,
}

impl Maker {
    pub fn new(start: u64) -> Self {
        Self {
            state: start,
            names: Vec::new(),
            given: 0,
            calls: 0,
            parameters: [Ty::Int; 2],
            smaller: 0,
        }
    }

    fn below(&mut self, count: usize) -> usize {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.state >> 33).unwrap() % count
    }

    fn name(&mut self, ty: Ty) -> String {
        self.given += 1;
        let name = format!("n{}", self.given);
        self.names.push((name.clone(), ty));
        name
    }

    fn within(&mut self, write: impl FnOnce(&mut Self) -> String) -> String {
        let names = self.names.len();
        let written = write(self);
        self.names.truncate(names);
        written
    }

    fn known(&mut self, ty: Ty) -> Option<String> {
        let names: Vec<String> = self
            .names
            .iter()
            .filter(|(_, other)| *other == ty)
            .map(|(name, _)| name.clone())
            .collect();
        if names.is_empty() {
            return None;
        }
        let latest = names.len() - 1;
        let place = latest - self.below(names.len()).min(self.below(names.len()));
        Some(names[place].clone())
    }

    fn fresh(&mut self, ty: Ty) -> String {
        match ty {
            Ty::Int => self.below(4).to_string(),
            Ty::Numbers => "[1, 2]".to_owned(),
            Ty::Branch => self.known(Ty::Branch).map_or_else(
                || "Branch { number: 1, children: [] }".to_owned(),
                |branch| format!("Branch {{ number: 1, children: [{branch}] }}"),
            ),
            Ty::Branches => self
                .known(Ty::Branch)
                .map_or_else(|| "[]".to_owned(), |branch| format!("[{branch}]")),
            Ty::Tree => self.known(Ty::Tree).map_or_else(
                || "Leaf".to_owned(),
                |tree| format!("Node(Leaf, (1, {tree}))"),
            ),
            Ty::Trees => self
                .known(Ty::Tree)
                .map_or_else(|| "[]".to_owned(), |tree| format!("[{tree}]")),
        }
    }

    fn changed(&mut self, ty: Ty) -> Option<String> {
        let name = self.known(ty)?;
        Some(match (self.below(6), ty.inside()) {
            (0, _) => format!("if true {{ {name} }} else {{ {name} }}"),
            (1, _) => format!("match {name} {{ all => all }}"),
            (2, _) => format!("{{ {name} }}"),
            (3, Some(_)) => format!("{name}.filter(|each| true)"),
            (4, Some(_)) => format!("{name}.map(|each| each)"),
            (5, Some(_)) => format!("{name}.flat_map(|each| [each])"),
            _ => return None,
        })
    }

    fn value(&mut self, ty: Ty) -> String {
        let known = match self.below(10) {
            0 => None,
            1 => self.changed(ty),
            2 if ty == Ty::Branches => self
                .known(Ty::Branch)
                .map(|branch| format!("{branch}.children")),
            2 if ty == Ty::Int => self.known(Ty::Int).map(|number| format!("{number} - 1")),
            _ => self.known(ty),
        };
        known.unwrap_or_else(|| self.fresh(ty))
    }

    fn part(&mut self, ty: Ty) -> Option<String> {
        let parts: Vec<String> = self
            .names
            .iter()
            .skip(self.parameters.len())
            .filter(|(_, other)| *other == ty)
            .map(|(name, _)| name.clone())
            .collect();
        if parts.is_empty() {
            return None;
        }
        Some(parts[self.below(parts.len())].clone())
    }

    fn argument(&mut self, place: usize) -> String {
        let ty = self.parameters[place];
        let part = if place == self.smaller && self.below(12) > 0 {
            self.part(ty)
        } else {
            None
        };
        part.unwrap_or_else(|| self.value(ty))
    }

    fn call(&mut self) -> String {
        if self.part(self.parameters[self.smaller]).is_none() && self.below(12) > 0 {
            return "1".to_owned();
        }
        self.calls += 1;
        format!("f({}, {})", self.argument(0), self.argument(1))
    }

    fn cases_of_a_list(&mut self, depth: usize) -> Option<String> {
        let ty = [Ty::Numbers, Ty::Branches, Ty::Trees][self.below(3)];
        let inside = ty.inside()?;
        let list = self.known(ty)?;
        let more_than_one = self.below(4) == 0;
        let some = self.within(|maker| {
            let first = maker.name(inside);
            let rest = maker.name(ty);
            let value = maker.number(depth);
            if more_than_one {
                format!("[_, {first}, ..{rest}] => {value}")
            } else {
                format!("[{first}, ..{rest}] => {value}")
            }
        });
        let other = self.within(|maker| {
            let all = maker.name(ty);
            format!("{all} => {}", maker.number(depth))
        });
        Some(format!("match {list} {{ {some}, {other} }}"))
    }

    fn cases_of_a_tree(&mut self, depth: usize) -> Option<String> {
        let tree = self.known(Ty::Tree)?;
        let leaf = self.number(depth);
        let node = self.within(|maker| {
            let left = maker.name(Ty::Tree);
            let number = maker.name(Ty::Int);
            let right = maker.name(Ty::Tree);
            let value = maker.number(depth);
            format!("Node({left}, ({number}, {right})) => {value}")
        });
        let many = self.within(|maker| {
            let trees = maker.name(Ty::Trees);
            let value = maker.number(depth);
            format!("Many({trees}) => {value}")
        });
        Some(format!("match {tree} {{ Leaf => {leaf}, {node}, {many} }}"))
    }

    fn cases_of_a_field(&mut self, depth: usize) -> Option<String> {
        let branch = self.known(Ty::Branch)?;
        let none = self.number(depth);
        let some = self.within(|maker| {
            let up = maker.name(Ty::Branch);
            let value = maker.number(depth);
            format!("Some({up}) => {value}")
        });
        Some(format!("match {branch}.up {{ None => {none}, {some} }}"))
    }

    fn cases_of_two_lists(&mut self, depth: usize) -> Option<String> {
        let one = self.known(Ty::Numbers)?;
        let two = self.known(Ty::Branches)?;
        let otherwise = self.number(depth);
        let both = self.within(|maker| {
            let first = maker.name(Ty::Int);
            let rest = maker.name(Ty::Numbers);
            let branch = maker.name(Ty::Branch);
            let others = maker.name(Ty::Branches);
            let value = maker.number(depth);
            format!("([{first}, ..{rest}], [{branch}, ..{others}]) => {value}")
        });
        Some(format!(
            "match ({one}, {two}) {{ {both}, _ => {otherwise} }}"
        ))
    }

    fn through_a_list(&mut self, depth: usize) -> Option<String> {
        let (list, inside) = match self.below(3) {
            0 => (self.known(Ty::Branches)?, Ty::Branch),
            1 => (self.known(Ty::Trees)?, Ty::Tree),
            _ => (format!("{}.children", self.known(Ty::Branch)?), Ty::Branch),
        };
        let form = self.below(4);
        Some(self.within(|maker| {
            let each = maker.name(inside);
            if form == 0 {
                let sum = maker.name(Ty::Int);
                let value = maker.number(depth);
                return format!("{list}.fold(0, |{sum}, {each}| {value})");
            }
            let value = maker.number(depth);
            match form {
                1 => format!("{list}.map(|{each}| {value}).len()"),
                2 => format!("{list}.filter(|{each}| {value} == 1).len()"),
                _ => format!("{list}.flat_map(|{each}| [{value}]).len()"),
            }
        }))
    }

    fn line(&mut self, depth: usize) -> String {
        let ty = TYPES_OF_A_PARAMETER[self.below(6)];
        let value = self.value(ty);
        self.within(|maker| {
            let name = maker.name(ty);
            let rest = maker.number(depth);
            format!("{{ let {name}: {} = {value}; {rest} }}", ty.written())
        })
    }

    fn number(&mut self, depth: usize) -> String {
        if depth == 0 {
            return if self.calls < MOST_CALLS && self.below(3) > 0 {
                self.call()
            } else {
                self.below(4).to_string()
            };
        }
        let deeper = depth - 1;
        let written = match self.below(12) {
            0 | 1 => self.cases_of_a_list(deeper),
            2 | 3 => self.cases_of_a_tree(deeper),
            4 => self.cases_of_a_field(deeper),
            5 => self.cases_of_two_lists(deeper),
            6 | 7 => self.through_a_list(deeper),
            8 => Some(self.line(deeper)),
            9 => {
                let condition = self.number(0);
                let then = self.number(deeper);
                let otherwise = self.number(deeper);
                Some(format!(
                    "if {condition} == 1 {{ {then} }} else {{ {otherwise} }}"
                ))
            }
            10 => {
                let one = self.number(0);
                let other = self.number(deeper);
                Some(format!("({one} + {{ {other} }})"))
            }
            _ => None,
        };
        written.unwrap_or_else(|| self.number(0))
    }

    pub fn project(&mut self) -> (String, usize) {
        self.names.clear();
        self.calls = 0;
        self.parameters = [
            TYPES_OF_A_PARAMETER[self.below(6)],
            TYPES_OF_A_PARAMETER[self.below(6)],
        ];
        self.smaller = self.below(2);
        let [one, two] = self.parameters;
        let first = self.name(one);
        let second = self.name(two);
        let body = self.number(DEEPEST_EXPRESSION);
        let text = format!(
            "{TYPES}fn f({first}: {}, {second}: {}) -> Int {{ {body} }}\nlet a = f({}, {})\n",
            one.written(),
            two.written(),
            one.start(),
            two.start()
        );
        (text, self.calls)
    }
}
