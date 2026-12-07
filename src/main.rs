use std::{collections::{HashMap, HashSet}, env, fs, path::{Path, PathBuf}, process};

#[derive(Clone, Debug)]
enum Kind {
    Number(f64), String(String), Ident(String),
    Let, Import, Print, True, False, Plus, Minus, Star, Slash, Percent, Equal,
    LeftParen, RightParen, LeftBracket, RightBracket, Comma, Semicolon, Eof,
}
#[derive(Clone, Debug)]
struct Token { kind: Kind, line: usize }

struct Lexer { chars: Vec<char>, current: usize, line: usize, tokens: Vec<Token> }
impl Lexer {
    fn new(source: &str) -> Self { Self { chars: source.chars().collect(), current: 0, line: 1, tokens: Vec::new() } }
    fn scan(mut self) -> Result<Vec<Token>, String> {
        while self.current < self.chars.len() { self.token()?; }
        self.tokens.push(Token { kind: Kind::Eof, line: self.line });
        Ok(self.tokens)
    }
    fn peek(&self) -> char { self.chars.get(self.current).copied().unwrap_or('\0') }
    fn peek_next(&self) -> char { self.chars.get(self.current + 1).copied().unwrap_or('\0') }
    fn advance(&mut self) -> char { let c = self.peek(); self.current += 1; c }
    fn add(&mut self, kind: Kind) { self.tokens.push(Token { kind, line: self.line }); }
    fn token(&mut self) -> Result<(), String> {
        let c = self.advance();
        match c {
            ' ' | '\r' | '\t' => {},
            '\n' => self.line += 1,
            '+' => self.add(Kind::Plus), '-' => self.add(Kind::Minus),
            '*' => self.add(Kind::Star), '%' => self.add(Kind::Percent),
            '/' => if self.peek() == '/' { while self.peek() != '\n' && self.peek() != '\0' { self.advance(); } } else { self.add(Kind::Slash); },
            '=' => self.add(Kind::Equal),
            '(' => self.add(Kind::LeftParen), ')' => self.add(Kind::RightParen), '[' => self.add(Kind::LeftBracket), ']' => self.add(Kind::RightBracket), ',' => self.add(Kind::Comma), ';' => self.add(Kind::Semicolon),
            '"' => {
                let mut value = String::new();
                while self.peek() != '"' && self.peek() != '\0' {
                    let ch = self.advance();
                    if ch == '\n' { self.line += 1; }
                    if ch == '\\' && self.peek() != '\0' {
                        match self.advance() { 'n' => value.push('\n'), 't' => value.push('\t'), '"' => value.push('"'), '\\' => value.push('\\'), x => { value.push('\\'); value.push(x); } }
                    } else { value.push(ch); }
                }
                if self.peek() == '\0' { return Err(format!("line {}: unterminated string", self.line)); }
                self.advance();
                self.add(Kind::String(value));
            },
            d if d.is_ascii_digit() => {
                let start = self.current - 1;
                while self.peek().is_ascii_digit() { self.advance(); }
                if self.peek() == '.' && self.peek_next().is_ascii_digit() { self.advance(); while self.peek().is_ascii_digit() { self.advance(); } }
                let raw: String = self.chars[start..self.current].iter().collect();
                self.add(Kind::Number(raw.parse().map_err(|_| format!("line {}: invalid number", self.line))?));
            },
            a if a.is_ascii_alphabetic() || a == '_' => {
                let start = self.current - 1;
                while self.peek().is_ascii_alphanumeric() || self.peek() == '_' { self.advance(); }
                let word: String = self.chars[start..self.current].iter().collect();
                self.add(match word.as_str() { "let" => Kind::Let, "import" => Kind::Import, "print" => Kind::Print, "true" => Kind::True, "false" => Kind::False, _ => Kind::Ident(word) });
            },
            _ => return Err(format!("line {}: unexpected character '{}'", self.line, c)),
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Expr { Number(f64), String(String), Bool(bool), Variable(String), Array(Vec<Expr>), Index(Box<Expr>, Box<Expr>), Call(String, Vec<Expr>), Negate(Box<Expr>), Binary(Box<Expr>, Kind, Box<Expr>) }
#[derive(Clone, Debug)]
enum Stmt { Import(String), Let(String, Expr), Print(Expr), Expression(Expr) }

struct Parser { tokens: Vec<Token>, current: usize }
impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, current: 0 } }
    fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        while !self.at_end() { statements.push(self.statement()?); }
        Ok(statements)
    }
    fn statement(&mut self) -> Result<Stmt, String> {
        if self.take(|k| matches!(k, Kind::Import)) {
            let path = match self.advance().kind.clone() { Kind::String(path) => path, _ => return self.error("expected quoted module path after import") };
            self.expect(|k| matches!(k, Kind::Semicolon), "expected ';' after import")?;
            return Ok(Stmt::Import(path));
        }
        if self.take(|k| matches!(k, Kind::Let)) {
            let name = match self.advance().kind.clone() { Kind::Ident(s) => s, _ => return self.error("expected variable name") };
            self.expect(|k| matches!(k, Kind::Equal), "expected '=' after variable name")?;
            let value = self.expression(0)?;
            self.expect(|k| matches!(k, Kind::Semicolon), "expected ';' after declaration")?;
            return Ok(Stmt::Let(name, value));
        }
        if self.take(|k| matches!(k, Kind::Print)) {
            self.expect(|k| matches!(k, Kind::LeftParen), "expected '(' after print")?;
            let value = self.expression(0)?;
            self.expect(|k| matches!(k, Kind::RightParen), "expected ')' after value")?;
            self.expect(|k| matches!(k, Kind::Semicolon), "expected ';' after print")?;
            return Ok(Stmt::Print(value));
        }
        let value = self.expression(0)?;
        self.expect(|k| matches!(k, Kind::Semicolon), "expected ';' after expression")?;
        Ok(Stmt::Expression(value))
    }
    fn expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = self.prefix()?;
        loop {
            if min_precedence == 0 {
                if self.take(|k| matches!(k, Kind::LeftBracket)) {
                    let index = self.expression(0)?;
                    self.expect(|k| matches!(k, Kind::RightBracket), "expected ']' after index")?;
                    left = Expr::Index(Box::new(left), Box::new(index));
                    continue;
                }
                if self.take(|k| matches!(k, Kind::LeftParen)) {
                    let name = match left { Expr::Variable(name) => name, _ => return self.error("only named functions can be called") };
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Kind::RightParen) {
                        loop { args.push(self.expression(0)?); if !self.take(|k| matches!(k, Kind::Comma)) { break; } }
                    }
                    self.expect(|k| matches!(k, Kind::RightParen), "expected ')' after arguments")?;
                    left = Expr::Call(name, args);
                    continue;
                }
            }
            let (precedence, op) = match self.peek() {
                Kind::Plus => (1, Kind::Plus), Kind::Minus => (1, Kind::Minus),
                Kind::Star => (2, Kind::Star), Kind::Slash => (2, Kind::Slash), Kind::Percent => (2, Kind::Percent), _ => break,
            };
            if precedence < min_precedence { break; }
            self.advance();
            let right = self.expression(precedence + 1)?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }
    fn prefix(&mut self) -> Result<Expr, String> {
        let token = self.advance().clone();
        match token.kind {
            Kind::Number(n) => Ok(Expr::Number(n)),
            Kind::String(s) => Ok(Expr::String(s)),
            Kind::True => Ok(Expr::Bool(true)), Kind::False => Ok(Expr::Bool(false)),
            Kind::Ident(s) => Ok(Expr::Variable(s)),
            Kind::LeftBracket => { let mut items = Vec::new(); if !matches!(self.peek(), Kind::RightBracket) { loop { items.push(self.expression(0)?); if !self.take(|k| matches!(k, Kind::Comma)) { break; } } } self.expect(|k| matches!(k, Kind::RightBracket), "expected ']' after array items")?; Ok(Expr::Array(items)) },
            Kind::Minus => Ok(Expr::Negate(Box::new(self.expression(3)?))),
            Kind::LeftParen => { let e = self.expression(0)?; self.expect(|k| matches!(k, Kind::RightParen), "expected ')'")?; Ok(e) },
            _ => Err(format!("line {}: expected expression", token.line)),
        }
    }
    fn peek(&self) -> &Kind { &self.tokens[self.current].kind }
    fn advance(&mut self) -> &Token { let i = self.current; if !self.at_end() { self.current += 1; } &self.tokens[i] }
    fn at_end(&self) -> bool { matches!(self.peek(), Kind::Eof) }
    fn take(&mut self, predicate: impl FnOnce(&Kind) -> bool) -> bool { if predicate(self.peek()) { self.advance(); true } else { false } }
    fn expect(&mut self, predicate: impl FnOnce(&Kind) -> bool, message: &str) -> Result<(), String> {
        if predicate(self.peek()) { self.advance(); Ok(()) } else { self.error(message) }
    }
    fn error<T>(&self, message: &str) -> Result<T, String> { Err(format!("line {}: {}", self.tokens[self.current].line, message)) }
}

#[derive(Clone, Debug, PartialEq)]
enum Value { Number(f64), String(String), Bool(bool), Array(Vec<Value>) }
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) if n.fract() == 0.0 && n.abs() <= i64::MAX as f64 => write!(f, "{}", *n as i64),
            Value::Number(n) => write!(f, "{}", n),
            Value::String(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Array(items) => write!(f, "[{}]", items.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
        }
    }
}

// OV bytecode instruction set. The compiler emits stack-machine instructions.
#[derive(Clone, Debug)]
enum Instruction {
    Constant(Value), Load(String), Store(String),
    Add, Subtract, Multiply, Divide, Modulo, Negate, BuildArray(usize), Index, CallBuiltin(String, usize), Print, Pop, Halt,
}
fn compile_expr(expr: &Expr, code: &mut Vec<Instruction>) {
    match expr {
        Expr::Number(n) => code.push(Instruction::Constant(Value::Number(*n))),
        Expr::String(s) => code.push(Instruction::Constant(Value::String(s.clone()))),
        Expr::Bool(b) => code.push(Instruction::Constant(Value::Bool(*b))),
        Expr::Variable(name) => code.push(Instruction::Load(name.clone())),
        Expr::Array(items) => { for item in items { compile_expr(item, code); } code.push(Instruction::BuildArray(items.len())); },
        Expr::Index(array, index) => { compile_expr(array, code); compile_expr(index, code); code.push(Instruction::Index); },
        Expr::Call(name, args) => { for arg in args { compile_expr(arg, code); } code.push(Instruction::CallBuiltin(name.clone(), args.len())); },
        Expr::Array(items) => { for item in items { compile_expr(item, code); } code.push(Instruction::BuildArray(items.len())); },
        Expr::Index(array, index) => { compile_expr(array, code); compile_expr(index, code); code.push(Instruction::Index); },
        Expr::Call(name, args) => { for arg in args { compile_expr(arg, code); } code.push(Instruction::CallBuiltin(name.clone(), args.len())); },
        Expr::Negate(inner) => { compile_expr(inner, code); code.push(Instruction::Negate); }
        Expr::Binary(left, op, right) => {
            compile_expr(left, code);
            compile_expr(right, code);
            code.push(match op {
                Kind::Plus => Instruction::Add, Kind::Minus => Instruction::Subtract,
                Kind::Star => Instruction::Multiply, Kind::Slash => Instruction::Divide, Kind::Percent => Instruction::Modulo,
                _ => unreachable!("parser only creates arithmetic binary expressions"),
            });
        }
    }
}
fn compile(program: &[Stmt]) -> Vec<Instruction> {
    let mut code = Vec::new();
    for statement in program {
        match statement {
            Stmt::Import(_) => {},
            Stmt::Let(name, expr) => { compile_expr(expr, &mut code); code.push(Instruction::Store(name.clone())); }
            Stmt::Print(expr) => { compile_expr(expr, &mut code); code.push(Instruction::Print); }
            Stmt::Expression(expr) => { compile_expr(expr, &mut code); code.push(Instruction::Pop); }
        }
    }
    code.push(Instruction::Halt);
    code
}
fn apply_binary(left: Value, instruction: &Instruction, right: Value) -> Result<Value, String> {
    match (left, instruction, right) {
        (Value::Number(x), Instruction::Add, Value::Number(y)) => Ok(Value::Number(x + y)),
        (Value::Number(x), Instruction::Subtract, Value::Number(y)) => Ok(Value::Number(x - y)),
        (Value::Number(x), Instruction::Multiply, Value::Number(y)) => Ok(Value::Number(x * y)),
        (Value::Number(_), Instruction::Modulo, Value::Number(y)) if y == 0.0 => Err("modulo by zero".into()),
        (Value::Number(x), Instruction::Modulo, Value::Number(y)) => Ok(Value::Number(x % y)),
        (Value::Number(_), Instruction::Divide, Value::Number(y)) if y == 0.0 => Err("division by zero".into()),
        (Value::Number(x), Instruction::Divide, Value::Number(y)) => Ok(Value::Number(x / y)),
        (Value::String(x), Instruction::Add, Value::String(y)) => Ok(Value::String(x + &y)),
        _ => Err("operator type mismatch".into()),
    }
}
fn call_builtin(name: &str, args: Vec<Value>) -> Result<Value, String> {
    let arity = |n: usize| if args.len() == n { Ok(()) } else { Err(format!("{} expects {} argument(s), got {}", name, n, args.len())) };
    match name {
        "len" => { arity(1)?; match &args[0] { Value::Array(v) => Ok(Value::Number(v.len() as f64)), Value::String(v) => Ok(Value::Number(v.chars().count() as f64)), _ => Err("len expects an array or string".into()) } }
        "str" => { arity(1)?; Ok(Value::String(args[0].to_string())) }
        "type" => { arity(1)?; Ok(Value::String(match &args[0] { Value::Number(_) => "number", Value::String(_) => "string", Value::Bool(_) => "bool", Value::Array(_) => "array" }.into())) }
        "number" => { arity(1)?; match &args[0] { Value::Number(n) => Ok(Value::Number(*n)), Value::String(s) => s.parse::<f64>().map(Value::Number).map_err(|_| "number could not parse string".into()), _ => Err("number expects a number or numeric string".into()) } }
        "abs" | "sqrt" | "floor" | "ceil" | "round" => { arity(1)?; let n = match args[0] { Value::Number(n) => n, _ => return Err(format!("{} expects a number", name)) }; let result = match name { "abs" => n.abs(), "sqrt" if n >= 0.0 => n.sqrt(), "sqrt" => return Err("sqrt requires a non-negative number".into()), "floor" => n.floor(), "ceil" => n.ceil(), _ => n.round() }; Ok(Value::Number(result)) }
        "min" | "max" => { arity(2)?; let (a,b) = match (&args[0],&args[1]) { (Value::Number(a),Value::Number(b)) => (*a,*b), _ => return Err(format!("{} expects two numbers", name)) }; Ok(Value::Number(if name == "min" { a.min(b) } else { a.max(b) })) }
        _ => Err(format!("unknown function '{}'", name))
    }
}
fn run_bytecode(code: &[Instruction]) -> Result<Vec<Value>, String> {
    let mut stack: Vec<Value> = Vec::new();
    let mut variables: HashMap<String, Value> = HashMap::new();
    let mut output = Vec::new();
    for instruction in code {
        match instruction {
            Instruction::Constant(value) => stack.push(value.clone()),
            Instruction::Load(name) => stack.push(variables.get(name).cloned().ok_or_else(|| format!("undefined variable '{}'", name))?),
            Instruction::Store(name) => {
                let value = stack.pop().ok_or("bytecode stack underflow")?;
                variables.insert(name.clone(), value);
            }
            Instruction::Add | Instruction::Subtract | Instruction::Multiply | Instruction::Divide | Instruction::Modulo => {
                let right = stack.pop().ok_or("bytecode stack underflow")?;
                let left = stack.pop().ok_or("bytecode stack underflow")?;
                stack.push(apply_binary(left, instruction, right)?);
            }
            Instruction::BuildArray(count) => { if stack.len() < *count { return Err("bytecode stack underflow".into()); } let start = stack.len() - count; let values = stack.drain(start..).collect(); stack.push(Value::Array(values)); }
            Instruction::Index => { let index = stack.pop().ok_or("bytecode stack underflow")?; let array = stack.pop().ok_or("bytecode stack underflow")?; let i = match index { Value::Number(n) if n >= 0.0 && n.fract() == 0.0 => n as usize, _ => return Err("array index must be a non-negative integer".into()) }; match array { Value::Array(items) => stack.push(items.get(i).cloned().ok_or_else(|| format!("array index {} out of bounds", i))?), _ => return Err("indexing requires an array".into()) } }
            Instruction::CallBuiltin(name, count) => { if stack.len() < *count { return Err("bytecode stack underflow".into()); } let start = stack.len() - count; let args: Vec<Value> = stack.drain(start..).collect(); stack.push(call_builtin(name, args)?); }
            Instruction::Negate => {
                let value = stack.pop().ok_or("bytecode stack underflow")?;
                match value { Value::Number(n) => stack.push(Value::Number(-n)), _ => return Err("unary '-' requires a number".into()) }
            }
            Instruction::Print => output.push(stack.pop().ok_or("bytecode stack underflow")?),
            Instruction::Pop => { stack.pop().ok_or("bytecode stack underflow")?; }
            Instruction::Halt => break,
        }
    }
    Ok(output)
}
fn disassemble(code: &[Instruction]) -> String {
    code.iter().enumerate().map(|(i, instruction)| format!("{:04} {:?}", i, instruction)).collect::<Vec<_>>().join("\n")
}
fn load_modules(path: &Path, visited: &mut HashSet<PathBuf>) -> Result<Vec<Stmt>, String> {
    let canonical = fs::canonicalize(path).map_err(|e| format!("cannot resolve module '{}': {}", path.display(), e))?;
    if !visited.insert(canonical.clone()) { return Ok(Vec::new()); }
    let source = fs::read_to_string(&canonical).map_err(|e| format!("cannot read '{}': {}", canonical.display(), e))?;
    let tokens = Lexer::new(&source).scan().map_err(|e| format!("{}: {}", canonical.display(), e))?;
    let parsed = Parser::new(tokens).parse().map_err(|e| format!("{}: {}", canonical.display(), e))?;
    let mut expanded = Vec::new();
    for statement in parsed {
        match statement {
            Stmt::Import(module) => {
                let module_path = canonical.parent().unwrap_or(Path::new(".")).join(&module);
                if module_path.extension().and_then(|x| x.to_str()) != Some("ov") {
                    return Err(format!("{}: imported modules must use the .ov extension", module_path.display()));
                }
                expanded.extend(load_modules(&module_path, visited)?);
            }
            other => expanded.push(other),
        }
    }
    Ok(expanded)
}
fn execute(program: &[Stmt]) -> Result<(), String> {
    let code = compile(program);
    for value in run_bytecode(&code)? { println!("{}", value); }
    Ok(())
}
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && (args[1] == "--version" || args[1] == "-V") { println!("OV compiler 0.5.0 (bytecode VM + modules + arrays + stdlib)"); return Ok(()); }
    if args.len() != 3 || !["run", "check", "bytecode"].contains(&args[1].as_str()) {
        return Err("usage: ovc run <file.ov> | ovc check <file.ov> | ovc bytecode <file.ov> | ovc --version".into());
    }
    let program = load_modules(Path::new(&args[2]), &mut HashSet::new())?;
    match args[1].as_str() {
        "run" => execute(&program)?,
        "check" => println!("OK: {} parsed successfully", args[2]),
        "bytecode" => println!("{}", disassemble(&compile(&program))),
        _ => unreachable!(),
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() { eprintln!("OV error: {}", error); process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(source: &str) -> Result<Vec<Stmt>, String> {
        let tokens = Lexer::new(source).scan()?;
        Parser::new(tokens).parse()
    }
    fn eval_print(source: &str) -> Result<Value, String> {
        let program = parse(source)?;
        let code = compile(&program);
        run_bytecode(&code)?.into_iter().next().ok_or_else(|| "expected print output".into())
    }
    #[test] fn arithmetic_obeys_operator_precedence() {
        assert_eq!(eval_print("print(2 + 3 * 4);").unwrap(), Value::Number(14.0));
    }
    #[test] fn parentheses_override_precedence() {
        assert_eq!(eval_print("print((2 + 3) * 4);").unwrap(), Value::Number(20.0));
    }
    #[test] fn unary_minus_is_supported() {
        assert_eq!(eval_print("print(-5 + 2);").unwrap(), Value::Number(-3.0));
    }
    #[test] fn strings_can_be_concatenated() {
        assert_eq!(eval_print(r#"print("hello " + "OV");"#).unwrap(), Value::String("hello OV".into()));
    }
    #[test] fn booleans_are_recognized() {
        assert_eq!(eval_print("print(true);").unwrap(), Value::Bool(true));
        assert_eq!(eval_print("print(false);").unwrap(), Value::Bool(false));
    }
    #[test] fn division_by_zero_returns_an_error() {
        assert_eq!(eval_print("print(10 / 0);").unwrap_err(), "division by zero");
    }
    #[test] fn undefined_variables_return_an_error() {
        assert!(eval_print("print(missing);").unwrap_err().contains("undefined variable"));
    }
    #[test] fn mixed_operand_types_return_an_error() {
        assert_eq!(eval_print(r#"print("value " + 2);"#).unwrap_err(), "operator type mismatch");
    }
    #[test] fn unterminated_strings_are_rejected() {
        assert!(Lexer::new(r#"print("unfinished);"#).scan().unwrap_err().contains("unterminated string"));
    }
    #[test] fn invalid_characters_are_rejected() {
        assert!(Lexer::new("print(@);").scan().unwrap_err().contains("unexpected character"));
    }
    #[test] fn declarations_and_comments_parse() {
        let program = parse("// comment\nlet answer = 40 + 2;\nprint(answer);").unwrap();
        assert_eq!(program.len(), 2);
    }
    #[test] fn missing_semicolon_is_rejected() {
        assert!(parse("print(42)").unwrap_err().contains("expected ';'"));
    }
    #[test] fn escaped_newline_is_preserved() {
        assert_eq!(eval_print(r#"print("a\nb");"#).unwrap(), Value::String("a\nb".into()));
    }
    #[test] fn import_statements_are_parsed() {
        let program = parse(r#"import "math.ov";"#).unwrap();
        assert!(matches!(program.first(), Some(Stmt::Import(path)) if path == "math.ov"));
    }
    #[test] fn modulo_operator_works_with_arithmetic_precedence() {
        assert_eq!(eval_print("print(17 % 5 + 2 * 3);").unwrap(), Value::Number(8.0));
    }
    #[test] fn modulo_by_zero_returns_an_error() {
        assert_eq!(eval_print("print(9 % 0);").unwrap_err(), "modulo by zero");
    }
    #[test] fn arrays_and_array_indexing_work() { assert_eq!(eval_print("print([10, 20, 30][1]);").unwrap(), Value::Number(20.0)); }
    #[test] fn standard_library_functions_work() { assert_eq!(eval_print("print(len([1, 2, 3]) + sqrt(16));").unwrap(), Value::Number(7.0)); assert_eq!(eval_print("print(type(42));").unwrap(), Value::String("number".into())); }
    #[test] fn array_index_bounds_are_checked() { assert!(eval_print("print([1][2]);").unwrap_err().contains("out of bounds")); }
    #[test] fn compiler_emits_halt_instruction() {
        let code = compile(&parse("print(1);").unwrap());
        assert!(matches!(code.last(), Some(Instruction::Halt)));
    }
    #[test] fn bytecode_vm_executes_multiple_statements() {
        let program = parse("let x = 6 * 7; print(x); print(x + 1);").unwrap();
        assert_eq!(run_bytecode(&compile(&program)).unwrap(), vec![Value::Number(42.0), Value::Number(43.0)]);
    }
}