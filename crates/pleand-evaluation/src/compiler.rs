use std::collections::HashMap;

use pleand_names::{Meaning, Names, ProjectFile};
use pleand_syntax::{Block, Expr, Name, Span};
use pleand_types::Provider;

use crate::instruction::Instruction;
use crate::program::{BlockOfEntries, EntryOfABlock, Function, Item, Place, Program, Step};
use crate::values::Value;

#[derive(Default)]
pub(crate) struct Scope {
    names: HashMap<usize, Instruction>,
    captured: Vec<usize>,
    depth: usize,
    code: Vec<Instruction>,
    places: Vec<Place>,
}

pub(crate) struct Compiler {
    pub(crate) program: Program,
    pub(crate) names: Names,
    pub(crate) file: usize,
    pub(crate) scopes: Vec<Scope>,
    pub(crate) declared: HashMap<(String, String), Instruction>,
    pub(crate) variants: HashMap<(String, String, String), usize>,
    pub(crate) makers: HashMap<usize, usize>,
    pub(crate) types: HashMap<(String, String), usize>,
    pub(crate) names_of_fields: HashMap<String, usize>,
}

impl Program {
    #[must_use]
    pub fn of(files: &[ProjectFile], names: Names, providers: &[Provider]) -> Self {
        let mut files: Vec<&ProjectFile> = files.iter().collect();
        files.sort_by(|one, other| one.path.cmp(&other.path));
        let mut compiler = Compiler {
            program: Self {
                files: files.iter().map(|file| file.path.clone()).collect(),
                ..Self::default()
            },
            names,
            file: 0,
            scopes: Vec::new(),
            declared: HashMap::new(),
            variants: HashMap::new(),
            makers: HashMap::new(),
            types: HashMap::new(),
            names_of_fields: HashMap::new(),
        };
        compiler.built_in_variants();
        compiler.providers(providers);
        for (index, file) in files.iter().enumerate() {
            compiler.file = index;
            compiler.declarations(&file.tree);
        }
        for (index, file) in files.iter().enumerate() {
            compiler.file = index;
            compiler.items(&file.tree);
        }
        compiler.program
    }
}

impl Compiler {
    pub(crate) fn path_of_the_file(&self) -> String {
        self.program
            .files
            .get(self.file)
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn meaning(&self, at: usize) -> Option<Meaning> {
        let file = self.program.files.get(self.file)?;
        self.names.meaning(file, at).cloned()
    }

    pub(crate) fn place(&self, span: Span) -> Place {
        Place {
            file: self.file,
            start: span.start,
            end: span.end,
        }
    }

    pub(crate) fn emit(&mut self, instruction: Instruction, span: Span) -> usize {
        let place = self.place(span);
        let Some(scope) = self.scopes.last_mut() else {
            return 0;
        };
        scope.depth = (scope.depth + instruction.gives()).saturating_sub(instruction.takes());
        scope.code.push(instruction);
        scope.places.push(place);
        scope.code.len() - 1
    }

    pub(crate) fn depth(&self) -> usize {
        self.scopes.last().map_or(0, |scope| scope.depth)
    }

    pub(crate) fn set_depth(&mut self, depth: usize) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.depth = depth;
        }
    }

    pub(crate) fn next_place(&self) -> usize {
        self.scopes.last().map_or(0, |scope| scope.code.len())
    }

    pub(crate) fn land(&mut self, hole: usize) {
        let Some(scope) = self.scopes.last_mut() else {
            return;
        };
        let landing = scope.code.len();
        if let Some(instruction) = scope.code.get_mut(hole) {
            *instruction = instruction.skipping(landing.saturating_sub(hole + 1));
        }
    }

    pub(crate) fn give_a_name(&mut self, at: usize, slot: usize) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.names.insert(at, Instruction::Local(slot));
        }
    }

    pub(crate) fn local(&mut self, at: usize) -> Instruction {
        match self.scopes.as_mut_slice() {
            [] => Instruction::Impossible("a name stands outside of an item"),
            [item] => item
                .names
                .get(&at)
                .copied()
                .unwrap_or(Instruction::Impossible("a name was given nowhere")),
            [.., function] => {
                let next = Instruction::Captured(function.captured.len());
                let found = *function.names.entry(at).or_insert(next);
                if found == next {
                    function.captured.push(at);
                }
                found
            }
        }
    }

    fn finished(&mut self) -> (usize, Vec<usize>) {
        let start = self.program.code.len();
        let scope = self.scopes.pop().unwrap_or_default();
        self.program.code.extend(scope.code);
        self.program.places.extend(scope.places);
        (start, scope.captured)
    }

    pub(crate) fn body(
        &mut self,
        parameters: &[Name],
        write: impl FnOnce(&mut Self),
    ) -> (usize, Vec<usize>) {
        self.scopes.push(Scope::default());
        for (slot, parameter) in parameters.iter().enumerate() {
            self.give_a_name(parameter.span.start, slot);
        }
        self.set_depth(parameters.len());
        write(self);
        self.finished()
    }

    pub(crate) fn add_function(&mut self, function: Function) -> usize {
        self.program.functions.push(function);
        self.program.functions.len() - 1
    }

    pub(crate) fn block(&mut self, block: &Block) {
        for line in &block.lines {
            let slot = self.depth();
            self.expression(&line.value);
            self.give_a_name(line.name.span.start, slot);
        }
        self.expression(&block.value);
        self.emit(Instruction::DropBelow(block.lines.len()), block.value.span);
    }

    pub(crate) fn value_of_an_item(&mut self, value: &Expr) -> usize {
        let (start, _) = self.body(&[], |compiler| {
            compiler.expression(value);
            compiler.emit(Instruction::Return, value.span);
        });
        start
    }

    pub(crate) fn value_of_a_name(&mut self, name: &Name) -> usize {
        let (start, _) = self.body(&[], |compiler| {
            let instruction = compiler.instruction_of_a_name(name.span.start);
            compiler.emit(instruction, name.span);
            compiler.emit(Instruction::Return, name.span);
        });
        start
    }

    pub(crate) fn add_item(&mut self, item: Item) -> usize {
        self.program.items.push(item);
        self.program.items.len() - 1
    }

    pub(crate) fn add_step(&mut self, step: Step) {
        self.program.steps.push((self.file, step));
    }

    pub(crate) fn constant_text(&mut self, text: &str) -> Instruction {
        Instruction::Constant(Value::Text(self.program.values.add_text(text)))
    }

    pub(crate) fn block_of(&self, name: &Name, entries: Vec<EntryOfABlock>) -> BlockOfEntries {
        BlockOfEntries {
            name: name.text.clone(),
            place: self.place(name.span),
            entries,
        }
    }
}
