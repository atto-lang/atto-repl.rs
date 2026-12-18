use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

use std::collections::BTreeMap;
fn ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
fn name(value: &str) -> bool {
    value
        .bytes()
        .next()
        .is_some_and(|b| ident(b) && !b.is_ascii_digit())
        && value.bytes().all(ident)
}

struct Expr<'a> {
    source: &'a str,
    pos: usize,
    env: &'a BTreeMap<String, i64>,
}
impl Expr<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self
            .source
            .as_bytes()
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.pos += 1
        }
        self.source.as_bytes().get(self.pos).copied()
    }
    fn expression(&mut self, min: u8, depth: u8) -> Result<i64, String> {
        if depth > 64 {
            return Err("expression nesting limit".into());
        }
        let mut left = match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                let result = self.expression(0, depth + 1)?;
                if self.peek() != Some(b')') {
                    return Err("missing closing parenthesis".into());
                }
                self.pos += 1;
                result
            }
            Some(b'-') => {
                self.pos += 1;
                self.expression(3, depth + 1)?
                    .checked_neg()
                    .ok_or("integer overflow")?
            }
            Some(b) if ident(b) => {
                let start = self.pos;
                while self
                    .source
                    .as_bytes()
                    .get(self.pos)
                    .is_some_and(|b| ident(*b))
                {
                    self.pos += 1
                }
                let token = &self.source[start..self.pos];
                if b.is_ascii_digit() {
                    token.parse::<i64>().map_err(|_| "invalid integer")?
                } else {
                    *self
                        .env
                        .get(token)
                        .ok_or_else(|| format!("unknown binding {token}"))?
                }
            }
            _ => return Err("expected an integer, a binding or parentheses".into()),
        };
        while let Some(op @ (b'+' | b'-' | b'*')) = self.peek() {
            let precedence = if op == b'*' { 2 } else { 1 };
            if precedence < min {
                break;
            }
            self.pos += 1;
            let right = self.expression(precedence + 1, depth + 1)?;
            left = match op {
                b'+' => left.checked_add(right),
                b'-' => left.checked_sub(right),
                _ => left.checked_mul(right),
            }
            .ok_or("integer overflow")?;
        }
        Ok(left)
    }
}
fn session(mut input: impl BufRead, mut output: impl Write) -> Result<(), String> {
    let mut env = BTreeMap::new();
    let mut buffer = Vec::new();
    let mut line = 0;
    while read_record(&mut input, &mut buffer, 4096).map_err(|e| e.to_string())? {
        line += 1;
        let text = std::str::from_utf8(&buffer).map_err(|e| format!("line {line}: {e}"))?;
        let text = text.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let error = |e: String| format!("line {line}: {e}");
        if text.len() > 512 {
            return Err(error("expression line limit".into()));
        }
        let (binding, expression) = if let Some(def) = text.strip_prefix("let ") {
            let (id, value) = def
                .split_once('=')
                .ok_or_else(|| error("expected binding assignment".into()))?;
            let id = id.trim();
            if !name(id) || env.contains_key(id) {
                return Err(error("invalid or repeated binding".into()));
            }
            (Some(id), value)
        } else {
            (None, text)
        };
        let mut expr = Expr {
            source: expression,
            pos: 0,
            env: &env,
        };
        let result = expr.expression(0, 0).map_err(error)?;
        if expr.peek().is_some() {
            return Err(error("unexpected token".into()));
        }
        if let Some(id) = binding {
            env.insert(id.to_owned(), result);
            writeln!(output, "{id} = {result}").map_err(|e| e.to_string())?;
        } else {
            writeln!(output, "{result}").map_err(|e| e.to_string())?;
        }
        output.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    if std::env::args_os().len() != 1 {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    match session(io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

/// Read one LF-delimited record without buffering an unbounded line.
fn read_record(input: &mut impl BufRead, buffer: &mut Vec<u8>, limit: usize) -> io::Result<bool> {
    buffer.clear();
    let read = (&mut *input)
        .take(limit as u64 + 1)
        .read_until(b'\n', buffer)?;
    if read > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("record exceeds {limit} bytes"),
        ));
    }
    Ok(read != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(input: &str, _args: &[String]) -> Result<String, String> {
        let mut out = Vec::new();
        session(input.as_bytes(), &mut out)?;
        String::from_utf8(out).map_err(|e| e.to_string())
    }

    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../../examples/input.txt"), &[]).unwrap(),
            "base = 7\nscaled = 21\n-44\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("let a = 9223372036854775807 + 1", &[]).is_err());
    }
}
