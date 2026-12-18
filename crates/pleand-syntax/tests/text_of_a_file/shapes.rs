use pleand_syntax::{
    BinaryOperator, Block, Case, Entry, EntryKind, Expr, ExprKind, Item, Let, NamedValue, Path,
    Pattern, PatternKind, TextPart, Type, TypeKind, UnaryOperator,
};

fn spaced<T>(entries: &[T], shape: impl Fn(&T) -> String) -> String {
    entries
        .iter()
        .flat_map(|entry| [" ".to_owned(), shape(entry)])
        .collect()
}

fn joined<T>(entries: &[T], shape: impl Fn(&T) -> String, between: &str) -> String {
    entries.iter().map(shape).collect::<Vec<_>>().join(between)
}

pub fn path(path: &Path) -> String {
    joined(&path.names, |name| name.text.clone(), "::")
}

pub fn ty(ty: &Type) -> String {
    match &ty.kind {
        TypeKind::Named {
            path: named,
            arguments,
        } if arguments.is_empty() => path(named),
        TypeKind::Named {
            path: named,
            arguments,
        } => {
            format!("{}<{}>", path(named), joined(arguments, self::ty, ", "))
        }
        TypeKind::Tuple(types) => format!("({})", joined(types, self::ty, ", ")),
        TypeKind::Function { parameters, result } => format!(
            "fn({}) -> {}",
            joined(parameters, self::ty, ", "),
            self::ty(result)
        ),
    }
}

fn binary_operator(operator: BinaryOperator) -> &'static str {
    match operator {
        BinaryOperator::Multiply => "*",
        BinaryOperator::Add => "+",
        BinaryOperator::Subtract => "-",
        BinaryOperator::Equal => "==",
        BinaryOperator::NotEqual => "!=",
        BinaryOperator::Less => "<",
        BinaryOperator::LessOrEqual => "<=",
        BinaryOperator::Greater => ">",
        BinaryOperator::GreaterOrEqual => ">=",
        BinaryOperator::And => "&&",
        BinaryOperator::Or => "||",
    }
}

fn unary_operator(operator: UnaryOperator) -> &'static str {
    match operator {
        UnaryOperator::Not => "not",
        UnaryOperator::Negate => "negate",
    }
}

fn text_part(part: &TextPart) -> String {
    match part {
        TextPart::Chars(chars) => format!("{chars:?}"),
        TextPart::Expression(value) => format!("{{{}}}", expr(value)),
    }
}

fn named_value(named: &NamedValue) -> String {
    format!("({}: {})", named.name.text, expr(&named.value))
}

pub fn binding(line: &Let) -> String {
    let annotation = line
        .ty
        .as_ref()
        .map_or_else(String::new, |annotation| format!(": {}", ty(annotation)));
    format!("let {}{annotation} = {}", line.name.text, expr(&line.value))
}

pub fn block(block: &Block) -> String {
    let lines: String = block
        .lines
        .iter()
        .flat_map(|line| [binding(line), "; ".to_owned()])
        .collect();
    format!("{{{lines}{}}}", expr(&block.value))
}

fn case(case: &Case) -> String {
    format!("({} => {})", pattern(&case.pattern), expr(&case.value))
}

pub fn expr(value: &Expr) -> String {
    match &value.kind {
        ExprKind::Int(number) => number.to_string(),
        ExprKind::Decimal(digits) => digits.clone(),
        ExprKind::Bool(truth) => truth.to_string(),
        ExprKind::Text(parts) => format!("(text{})", spaced(parts, text_part)),
        ExprKind::Path(named) => path(named),
        ExprKind::Record(record) => format!(
            "(record {}{}{})",
            path(&record.ty),
            spaced(&record.fields, named_value),
            record
                .base
                .as_ref()
                .map_or_else(String::new, |base| format!(" ..{}", expr(base)))
        ),
        ExprKind::List(values) => format!("[{}]", joined(values, expr, " ")),
        ExprKind::Tuple(values) => format!("(tuple{})", spaced(values, expr)),
        ExprKind::Call { callee, arguments } => {
            format!("(call {}{})", expr(callee), spaced(arguments, expr))
        }
        ExprKind::Field { value, name } => format!("(field {} {})", expr(value), name.text),
        ExprKind::Method {
            receiver,
            name,
            arguments,
        } => format!(
            "(method {} {}{})",
            name.text,
            expr(receiver),
            spaced(arguments, expr)
        ),
        ExprKind::Unary { operator, operand } => {
            format!("({} {})", unary_operator(*operator), expr(operand))
        }
        ExprKind::Binary {
            operator,
            left,
            right,
        } => format!(
            "({} {} {})",
            binary_operator(*operator),
            expr(left),
            expr(right)
        ),
        ExprKind::Closure { parameters, body } => format!(
            "(fn |{}| {})",
            joined(parameters, |name| name.text.clone(), " "),
            expr(body)
        ),
        ExprKind::If(choice) => format!(
            "(if {} {} {})",
            expr(&choice.condition),
            block(&choice.then),
            expr(&choice.otherwise)
        ),
        ExprKind::Match(choice) => format!(
            "(match {}{})",
            expr(&choice.value),
            spaced(&choice.cases, case)
        ),
        ExprKind::Block(inner) => block(inner),
    }
}

pub fn pattern(pattern: &Pattern) -> String {
    match &pattern.kind {
        PatternKind::Any => "_".to_owned(),
        PatternKind::Name(name) => name.clone(),
        PatternKind::Int(number) => number.to_string(),
        PatternKind::Text(chars) => format!("{chars:?}"),
        PatternKind::Bool(truth) => truth.to_string(),
        PatternKind::Variant {
            path: named,
            patterns,
        } if patterns.is_empty() => path(named),
        PatternKind::Variant {
            path: named,
            patterns,
        } => format!("({}{})", path(named), spaced(patterns, self::pattern)),
        PatternKind::Tuple(patterns) => format!("(tuple{})", spaced(patterns, self::pattern)),
        PatternKind::List { patterns, rest } => format!(
            "[{}{}]",
            joined(patterns, self::pattern, " "),
            rest.as_ref()
                .map_or_else(String::new, |rest| format!(" ..{}", rest.text))
        ),
    }
}

fn entry(entry: &Entry) -> String {
    match &entry.kind {
        EntryKind::Alone(name) => name.text.clone(),
        EntryKind::Named(named) => named_value(named),
        EntryKind::Spread(value) => format!("..{}", expr(value)),
    }
}

pub fn item(item: &Item) -> String {
    match item {
        Item::Use(brought) => format!(
            "(use {}{})",
            path(&brought.module),
            spaced(&brought.names, |name| name.text.clone())
        ),
        Item::Let(line) => format!("({})", binding(line)),
        Item::Function(function) => format!(
            "(fn {} ({}) -> {} {})",
            function.name.text,
            joined(
                &function.parameters,
                |parameter| format!("{}: {}", parameter.name.text, ty(&parameter.ty)),
                ", "
            ),
            ty(&function.result),
            block(&function.body)
        ),
        Item::Struct(declared) => format!(
            "(struct {}{})",
            declared.name.text,
            spaced(&declared.fields, |field| format!(
                "({}: {})",
                field.name.text,
                ty(&field.ty)
            ))
        ),
        Item::Enum(declared) => format!(
            "(enum {}{})",
            declared.name.text,
            spaced(&declared.variants, |variant| if variant.types.is_empty() {
                variant.name.text.clone()
            } else {
                format!("({}{})", variant.name.text, spaced(&variant.types, ty))
            })
        ),
        Item::Manage(block) => format!(
            "(manage {}{})",
            block.target.text,
            spaced(&block.entries, entry)
        ),
        Item::Environment(block) => format!(
            "(environment {}{})",
            block.name.text,
            spaced(&block.entries, named_value)
        ),
    }
}
