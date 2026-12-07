--- FILE SHA: 4f36a3d2da4425c144ce52a195452e4e89855436 ---
use std::{collections::HashMap, env, fs, process};

#[derive(Clone, Debug)]
enum Kind {
    Number(f64), String(String), Ident(String),
    Let, Print, True, False, Plus, Minus, Star, Slash, Equal,
    LeftParen, RightParen, Semicolon, Eof,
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
            '*' => self.add(Kind::Star),
            '/' => if self.peek() == '/' { while self.peek() != '\n' && self.peek() != '\0' { self.advance(); } } else { self.add(Kind::Slash); },
            '=' => self.add(Kind::Equal),
            '(' => self.add(Kind::LeftParen), ')' => self.add(Kind::RightParen), ';' => self.add(Kind::Semicolon),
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
                self.add(match word.as_str() { "let" => Kind::Let, "print" => Kind::Print, "true" => Kind::True, "false" => Kind::False, _ => Kind::Ident(word) });
            },
            _ => return Err(format!("line {}: unexpected character '{}'", self.line, c)),
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Expr { Number(f64), String(String), Bool(bool), Variable(String), Negate(Box<Expr>), Binary(Box<Expr>, Kind, Box<Expr>) }
#[derive(Clone, Debug)]
enum Stmt { Let(String, Expr), Print(Expr), Expression(Expr) }

struct Parser { tokens: Vec<Token>, current: usize }
impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, current: 0 } }
    fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        while !self.at_end() { statements.push(self.statement()?); }
        Ok(statements)
    }
    fn statement(&mut self) -> Result<Stmt, String> {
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
            let (precedence, op) = match self.peek() {
                Kind::Plus => (1, Kind::Plus), Kind::Minus => (1, Kind::Minus),
                Kind::Star => (2, Kind::Star), Kind::Slash => (2, Kind::Slash), _ => break,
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

#[derive(Clone, Debug)]
enum Value { Number(f64), String(String), Bool(bool) }
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) if n.fract() == 0.0 && n.abs() <= i64::MAX as f64 => write!(f, "{}", *n as i64),
            Value::Number(n) => write!(f, "{}", n),
            Value::String(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
        }
    }
}
fn evaluate(expr: &Expr, vars: &HashMap<String, Value>) -> Result<Value, String> {
    match expr {
        Expr::Number(n) => Ok(Value::Number(*n)),
        Expr::String(s) => Ok(Value::String(s.clone())),
        Expr::Bool(b) => Ok(Value::Bool(*b)),
        Expr::Variable(name) => vars.get(name).cloned().ok_or_else(|| format!("undefined variable '{}'", name)),
        Expr::Negate(e) => match evaluate(e, vars)? { Value::Number(n) => Ok(Value::Number(-n)), _ => Err("unary '-' requires a number".into()) },
        Expr::Binary(a, op, b) => {
            let left = evaluate(a, vars)?;
            let right = evaluate(b, vars)?;
            match (left, op, right) {
                (Value::Number(x), Kind::Plus, Value::Number(y)) => Ok(Value::Number(x + y)),
                (Value::Number(x), Kind::Minus, Value::Number(y)) => Ok(Value::Number(x - y)),
                (Value::Number(x), Kind::Star, Value::Number(y)) => Ok(Value::Number(x * y)),
                (Value::Number(_), Kind::Slash, Value::Number(y)) if y == 0.0 => Err("division by zero".into()),
                (Value::Number(x), Kind::Slash, Value::Number(y)) => Ok(Value::Number(x / y)),
                (Value::String(x), Kind::Plus, Value::String(y)) => Ok(Value::String(x + &y)),
                _ => Err("operator type mismatch".into()),
            }
        }
    }
}
fn execute(program: &[Stmt]) -> Result<(), String> {
    let mut variables = HashMap::new();
    for statement in program {
        match statement {
            Stmt::Let(name, expr) => { let value = evaluate(expr, &variables)?; variables.insert(name.clone(), value); },
            Stmt::Print(expr) => println!("{}", evaluate(expr, &variables)?),
            Stmt::Expression(expr) => { evaluate(expr, &variables)?; },
        }
    }
    Ok(())
}
fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && (args[1] == "--version" || args[1] == "-V") { println!("OV compiler 0.1.0"); return Ok(()); }
    if args.len() != 3 || (args[1] != "run" && args[1] != "check") {
        return Err("usage: ovc run <file.ov> | ovc check <file.ov> | ovc --version".into());
    }
    let source = fs::read_to_string(&args[2]).map_err(|e| format!("cannot read '{}': {}", args[2], e))?;
    let tokens = Lexer::new(&source).scan()?;
    let program = Parser::new(tokens).parse()?;
    if args[1] == "run" { execute(&program)?; } else { println!("OK: {} parsed successfully", args[2]); }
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
        match program.first() {
            Some(Stmt::Print(expr)) => evaluate(expr, &HashMap::new()),
            _ => Err("expected print statement".into()),
        }
    }

    #[test]
    fn arithmetic_obeys_operator_precedence() {
        assert!(matches!(eval_print("print(2 + 3 * 4);").unwrap(), Value::Number(n) if n == 14.0));
    }

    #[test]
    fn parentheses_override_precedence() {
        assert!(matches!(eval_print("print((2 + 3) * 4);").unwrap(), Value::Number(n) if n == 20.0));
    }

    #[test]
    fn unary_minus_is_supported() {
        assert!(matches!(eval_print("print(-5 + 2);").unwrap(), Value::Number(n) if n == -3.0));
    }

    #[test]
    fn strings_can_be_concatenated() {
        assert!(matches!(eval_print(r#"print("hello " + "OV");"#).unwrap(), Value::String(s) if s == "hello OV"));
    }

    #[test]
    fn booleans_are_recognized() {
        assert!(matches!(eval_print("print(true);").unwrap(), Value::Bool(true)));
        assert!(matches!(eval_print("print(false);").unwrap(), Value::Bool(false)));
    }

    #[test]
    fn division_by_zero_returns_an_error() {
        assert_eq!(eval_print("print(10 / 0);").unwrap_err(), "division by zero");
    }

    #[test]
    fn undefined_variables_return_an_error() {
        assert!(eval_print("print(missing);").unwrap_err().contains("undefined variable"));
    }

    #[test]
    fn mixed_operand_types_return_an_error() {
        assert_eq!(eval_print(r#"print("value " + 2);"#).unwrap_err(), "operator type mismatch");
    }

    #[test]
    fn unterminated_strings_are_rejected() {
        assert!(Lexer::new(r#"print("unfinished);"#).scan().unwrap_err().contains("unterminated string"));
    }

    #[test]
    fn invalid_characters_are_rejected() {
        assert!(Lexer::new("print(@);").scan().unwrap_err().contains("unexpected character"));
    }

    #[test]
    fn declarations_and_comments_parse() {
        let program = parse("// comment\nlet answer = 40 + 2;\nprint(answer);").unwrap();
        assert_eq!(program.len(), 2);
    }

    #[test]
    fn missing_semicolon_is_rejected() {
        assert!(parse("print(42)").unwrap_err().contains("expected ';'"));
    }

    #[test]
    fn escaped_newline_is_preserved() {
        assert!(matches!(eval_print(r#"print("a\nb");"#).unwrap(), Value::String(s) if s == "a\nb"));
    }
}
