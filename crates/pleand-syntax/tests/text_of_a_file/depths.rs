use pleand_syntax::{Block, Expr, ExprKind, Pattern, PatternKind, TextPart, Type, TypeKind};

fn lines_and_value(block: &Block) -> Vec<&Expr> {
    block
        .lines
        .iter()
        .map(|line| &line.value)
        .chain([&block.value])
        .collect()
}

fn inner_values(expr: &Expr) -> Vec<&Expr> {
    match &expr.kind {
        ExprKind::Int(_) | ExprKind::Decimal(_) | ExprKind::Bool(_) | ExprKind::Path(_) => {
            Vec::new()
        }
        ExprKind::Text(parts) => parts
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(_) => None,
                TextPart::Expression(value) => Some(value),
            })
            .collect(),
        ExprKind::Record(record) => record
            .fields
            .iter()
            .map(|field| &field.value)
            .chain(&record.base)
            .collect(),
        ExprKind::List(values) | ExprKind::Tuple(values) => values.iter().collect(),
        ExprKind::Call { callee, arguments } => {
            [callee.as_ref()].into_iter().chain(arguments).collect()
        }
        ExprKind::Field { value, .. } => vec![value],
        ExprKind::Method {
            receiver,
            arguments,
            ..
        } => [receiver.as_ref()].into_iter().chain(arguments).collect(),
        ExprKind::Unary { operand, .. } => vec![operand],
        ExprKind::Binary { left, right, .. } => vec![left, right],
        ExprKind::Closure { body, .. } => vec![body],
        ExprKind::If(branches) => [&branches.condition]
            .into_iter()
            .chain(lines_and_value(&branches.then))
            .chain([&branches.otherwise])
            .collect(),
        ExprKind::Match(choice) => [&choice.value]
            .into_iter()
            .chain(choice.cases.iter().map(|case| &case.value))
            .collect(),
        ExprKind::Block(block) => lines_and_value(block),
    }
}

fn is_name(expr: &Expr, name: &str) -> bool {
    matches!(&expr.kind, ExprKind::Path(path) if path.names.len() == 1 && path.names[0].text == name)
}

pub fn deepest_name(expr: &Expr, name: &str) -> Option<usize> {
    inner_values(expr)
        .into_iter()
        .filter_map(|inner| deepest_name(inner, name))
        .map(|depth| depth + 1)
        .chain(is_name(expr, name).then_some(0))
        .max()
}

pub fn operators(expr: &Expr) -> usize {
    let own = usize::from(matches!(expr.kind, ExprKind::Binary { .. }));
    own + inner_values(expr).into_iter().map(operators).sum::<usize>()
}

fn inner_patterns(pattern: &Pattern) -> &[Pattern] {
    match &pattern.kind {
        PatternKind::Any
        | PatternKind::Name(_)
        | PatternKind::Int(_)
        | PatternKind::Text(_)
        | PatternKind::Bool(_) => &[],
        PatternKind::Variant { patterns, .. }
        | PatternKind::Tuple(patterns)
        | PatternKind::List { patterns, .. } => patterns,
    }
}

pub fn deepest_any(pattern: &Pattern) -> Option<usize> {
    inner_patterns(pattern)
        .iter()
        .filter_map(deepest_any)
        .map(|depth| depth + 1)
        .chain(matches!(pattern.kind, PatternKind::Any).then_some(0))
        .max()
}

fn inner_types(ty: &Type) -> Vec<&Type> {
    match &ty.kind {
        TypeKind::Named { arguments, .. } => arguments.iter().collect(),
        TypeKind::Tuple(types) => types.iter().collect(),
        TypeKind::Function { parameters, result } => {
            parameters.iter().chain([result.as_ref()]).collect()
        }
    }
}

fn is_type_name(ty: &Type, name: &str) -> bool {
    matches!(&ty.kind, TypeKind::Named { path, .. } if path.names.len() == 1 && path.names[0].text == name)
}

pub fn deepest_type_name(ty: &Type, name: &str) -> Option<usize> {
    inner_types(ty)
        .into_iter()
        .filter_map(|inner| deepest_type_name(inner, name))
        .map(|depth| depth + 1)
        .chain(is_type_name(ty, name).then_some(0))
        .max()
}
