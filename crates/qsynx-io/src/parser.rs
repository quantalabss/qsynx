use qsynx_core::{Circuit, Clifford1q, Gate, QsynxError};
use std::collections::HashMap;
use std::f64::consts::{E, FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, PartialEq)]
enum TokKind {
    Ident(String),
    Number(f64),
    Str(String),
    LBracket,
    RBracket,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Semicolon,
    Arrow,
    Eq,
    Plus,
    Minus,
    Star,
    Slash,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokKind,
    line: usize,
    col: usize,
}

fn tokenize(input: &str) -> Result<Vec<Token>, QsynxError> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut tokens = Vec::new();

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if ch.is_ascii_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        // Line comment //
        if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Block comment /* ... */
        if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            let start_line = line;
            let start_col = col;
            i += 2;
            col += 2;
            let mut closed = false;
            while i + 1 < bytes.len() {
                if bytes[i] == b'\n' {
                    line += 1;
                    col = 1;
                    i += 1;
                } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    col += 2;
                    closed = true;
                    break;
                } else {
                    i += 1;
                    col += 1;
                }
            }
            if !closed {
                return Err(QsynxError::ParseError {
                    line: start_line,
                    column: start_col,
                    message: "unterminated block comment".to_string(),
                });
            }
            continue;
        }

        let start_col = col;
        // String literal
        if ch == '"' {
            i += 1;
            col += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' && bytes[i] != b'\n' {
                i += 1;
                col += 1;
            }
            if i >= bytes.len() || bytes[i] != b'"' {
                return Err(QsynxError::ParseError {
                    line,
                    column: start_col,
                    message: "unterminated string literal".to_string(),
                });
            }
            let s = String::from_utf8_lossy(&bytes[start..i]).into_owned();
            i += 1;
            col += 1;
            tokens.push(Token {
                kind: TokKind::Str(s),
                line,
                col: start_col,
            });
            continue;
        }

        // Arrow ->
        if ch == '-' && i + 1 < bytes.len() && bytes[i + 1] == b'>' {
            tokens.push(Token {
                kind: TokKind::Arrow,
                line,
                col: start_col,
            });
            i += 2;
            col += 2;
            continue;
        }

        // Single-char punctuation
        let single = match ch {
            '[' => Some(TokKind::LBracket),
            ']' => Some(TokKind::RBracket),
            '(' => Some(TokKind::LParen),
            ')' => Some(TokKind::RParen),
            '{' => Some(TokKind::LBrace),
            '}' => Some(TokKind::RBrace),
            ',' => Some(TokKind::Comma),
            ';' => Some(TokKind::Semicolon),
            '=' => Some(TokKind::Eq),
            '+' => Some(TokKind::Plus),
            '-' => Some(TokKind::Minus),
            '*' => Some(TokKind::Star),
            '/' => Some(TokKind::Slash),
            _ => None,
        };
        if let Some(kind) = single {
            tokens.push(Token {
                kind,
                line,
                col: start_col,
            });
            i += 1;
            col += 1;
            continue;
        }

        // Number literal (including .5 and 1.2e-4)
        if ch.is_ascii_digit()
            || (ch == '.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
                col += 1;
            }
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                col += 1;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                    i += 1;
                    col += 1;
                }
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                i += 1;
                col += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                    col += 1;
                }
                let exp_start = i;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                    i += 1;
                    col += 1;
                }
                if i == exp_start {
                    return Err(QsynxError::ParseError {
                        line,
                        column: start_col,
                        message: "invalid scientific notation exponent".to_string(),
                    });
                }
            }
            let num_str =
                std::str::from_utf8(&bytes[start..i]).map_err(|_| QsynxError::ParseError {
                    line,
                    column: start_col,
                    message: "invalid utf-8 in number".to_string(),
                })?;
            let val: f64 = num_str.parse().map_err(|_| QsynxError::ParseError {
                line,
                column: start_col,
                message: format!("invalid float literal `{num_str}`"),
            })?;
            if !val.is_finite() {
                return Err(QsynxError::NonFiniteAngle { angle: val });
            }
            tokens.push(Token {
                kind: TokKind::Number(val),
                line,
                col: start_col,
            });
            continue;
        }

        // Identifier
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
            {
                i += 1;
                col += 1;
            }
            let ident = String::from_utf8_lossy(&bytes[start..i]).into_owned();
            tokens.push(Token {
                kind: TokKind::Ident(ident),
                line,
                col: start_col,
            });
            continue;
        }

        // Handle UTF-8 'π'
        if input[i..].starts_with('π') {
            tokens.push(Token {
                kind: TokKind::Ident("pi".to_string()),
                line,
                col: start_col,
            });
            let len = 'π'.len_utf8();
            i += len;
            col += 1;
            continue;
        }

        return Err(QsynxError::ParseError {
            line,
            column: start_col,
            message: format!("unexpected character `{ch}`"),
        });
    }

    tokens.push(Token {
        kind: TokKind::Eof,
        line,
        col,
    });
    Ok(tokens)
}

#[derive(Debug, Clone)]
struct CustomGateDef {
    params: Vec<String>,
    qubits: Vec<String>,
    body: Vec<RawGateCall>,
}

#[derive(Debug, Clone)]
struct RawGateCall {
    name: String,
    params: Vec<Vec<Token>>,
    args: Vec<ArgRef>,
    line: usize,
}

#[derive(Debug, Clone)]
enum ArgRef {
    Whole(String),
    Indexed(String, usize),
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    qregs: HashMap<String, (usize, usize)>,
    total_qubits: usize,
    primary_qreg: Option<String>,
    cregs: HashMap<String, usize>,
    creg_order: Vec<(String, usize)>,
    measures: Vec<(usize, String, usize)>,
    custom_gates: HashMap<String, CustomGateDef>,
    saw_measure: bool,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            qregs: HashMap::new(),
            total_qubits: 0,
            primary_qreg: None,
            cregs: HashMap::new(),
            creg_order: Vec::new(),
            measures: Vec::new(),
            custom_gates: HashMap::new(),
            saw_measure: false,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect_ident(&mut self) -> Result<(String, usize, usize), QsynxError> {
        let tok = self.advance();
        match tok.kind {
            TokKind::Ident(s) => Ok((s, tok.line, tok.col)),
            _ => Err(QsynxError::ParseError {
                line: tok.line,
                column: tok.col,
                message: format!("expected identifier, got {:?}", tok.kind),
            }),
        }
    }

    fn expect_kind(&mut self, expected: TokKind, desc: &str) -> Result<Token, QsynxError> {
        let tok = self.advance();
        if tok.kind == expected {
            Ok(tok)
        } else {
            Err(QsynxError::ParseError {
                line: tok.line,
                column: tok.col,
                message: format!("expected {desc}, got {:?}", tok.kind),
            })
        }
    }

    fn expect_usize(&mut self) -> Result<usize, QsynxError> {
        let tok = self.advance();
        match tok.kind {
            TokKind::Number(v) => {
                if v < 0.0 || !v.is_finite() || (v - v.round()).abs() > 1e-12 {
                    return Err(QsynxError::ParseError {
                        line: tok.line,
                        column: tok.col,
                        message: format!("expected non-negative integer index, got {v}"),
                    });
                }
                Ok(v.round() as usize)
            }
            _ => Err(QsynxError::ParseError {
                line: tok.line,
                column: tok.col,
                message: format!("expected integer, got {:?}", tok.kind),
            }),
        }
    }

    fn parse_program(mut self) -> Result<Circuit, QsynxError> {
        let mut gates = Vec::new();
        while self.peek().kind != TokKind::Eof {
            self.parse_statement(&mut gates)?;
        }
        let mut circuit = Circuit::new(self.total_qubits);
        if let Some(name) = self.primary_qreg {
            circuit.qreg_name = name;
        }
        circuit.cregs = self.creg_order;
        circuit.measures = self.measures;
        for g in gates {
            circuit.push_gate(g)?;
        }
        Ok(circuit)
    }

    fn parse_statement(&mut self, gates: &mut Vec<Gate>) -> Result<(), QsynxError> {
        let tok = self.peek().clone();
        match &tok.kind {
            TokKind::Semicolon => {
                self.advance();
                Ok(())
            }
            TokKind::Ident(kw) => match kw.as_str() {
                "OPENQASM" => {
                    self.advance();
                    let ver = self.advance();
                    match ver.kind {
                        TokKind::Number(v) if (v - 2.0).abs() < 1e-9 || (v - 3.0).abs() < 1e-9 => {}
                        _ => {
                            return Err(QsynxError::ParseError {
                                line: ver.line,
                                column: ver.col,
                                message: format!("unsupported OPENQASM version `{:?}`", ver.kind),
                            });
                        }
                    }
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    Ok(())
                }
                "include" => {
                    self.advance();
                    let s = self.advance();
                    if !matches!(s.kind, TokKind::Str(_)) {
                        return Err(QsynxError::ParseError {
                            line: s.line,
                            column: s.col,
                            message: "expected string path after `include`".to_string(),
                        });
                    }
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    Ok(())
                }
                "qreg" => {
                    self.advance();
                    let (name, line, col) = self.expect_ident()?;
                    self.expect_kind(TokKind::LBracket, "`[`")?;
                    let size = self.expect_usize()?;
                    self.expect_kind(TokKind::RBracket, "`]`")?;
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    self.declare_qreg(name, size, line, col)
                }
                "creg" => {
                    self.advance();
                    let (name, _, _) = self.expect_ident()?;
                    self.expect_kind(TokKind::LBracket, "`[`")?;
                    let size = self.expect_usize()?;
                    self.expect_kind(TokKind::RBracket, "`]`")?;
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    self.declare_creg(name, size);
                    Ok(())
                }
                "qubit" => {
                    self.advance();
                    let size = if self.peek().kind == TokKind::LBracket {
                        self.advance();
                        let s = self.expect_usize()?;
                        self.expect_kind(TokKind::RBracket, "`]`")?;
                        s
                    } else {
                        1
                    };
                    let (name, line, col) = self.expect_ident()?;
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    self.declare_qreg(name, size, line, col)
                }
                "bit" => {
                    self.advance();
                    let size = if self.peek().kind == TokKind::LBracket {
                        self.advance();
                        let s = self.expect_usize()?;
                        self.expect_kind(TokKind::RBracket, "`]`")?;
                        s
                    } else {
                        1
                    };
                    let (name, _, _) = self.expect_ident()?;
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    self.declare_creg(name, size);
                    Ok(())
                }
                "barrier" => Err(QsynxError::UnsupportedFeature {
                    line: tok.line,
                    feature: "statement `barrier` is not supported in unitary compiler".to_string(),
                }),
                "measure" => {
                    self.advance();
                    self.saw_measure = true;
                    let (qname, qidx, qline, qcol) = self.parse_reg_ref()?;
                    self.expect_kind(TokKind::Arrow, "`->`")?;
                    let (cname, cidx, cline, ccol) = self.parse_reg_ref()?;
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    self.record_measure(&qname, qidx, qline, qcol, &cname, cidx, cline, ccol)?;
                    Ok(())
                }
                "reset" | "if" | "for" | "while" => Err(QsynxError::UnsupportedFeature {
                    line: tok.line,
                    feature: format!("statement `{kw}` is not supported in unitary compiler"),
                }),
                "opaque" => {
                    self.advance();
                    while self.peek().kind != TokKind::Semicolon && self.peek().kind != TokKind::Eof
                    {
                        self.advance();
                    }
                    self.expect_kind(TokKind::Semicolon, "`;`")?;
                    Ok(())
                }
                "gate" => self.parse_custom_gate(),
                _ => {
                    // Check OpenQASM 3.0 `c = measure q;`
                    if self.looks_like_qasm3_measure() {
                        self.saw_measure = true;
                        let (cname, cidx, cline, ccol) = self.parse_reg_ref()?;
                        self.expect_kind(TokKind::Eq, "`=`")?;
                        let mtok = self.advance();
                        if !matches!(&mtok.kind, TokKind::Ident(s) if s == "measure") {
                            return Err(QsynxError::ParseError {
                                line: mtok.line,
                                column: mtok.col,
                                message: "expected `measure`".to_string(),
                            });
                        }
                        let (qname, qidx, qline, qcol) = self.parse_reg_ref()?;
                        self.expect_kind(TokKind::Semicolon, "`;`")?;
                        self.record_measure(&qname, qidx, qline, qcol, &cname, cidx, cline, ccol)?;
                        return Ok(());
                    }
                    if self.saw_measure {
                        return Err(QsynxError::UnsupportedFeature {
                            line: tok.line,
                            feature: "gates after measurement (mid-circuit measurement) are not supported"
                                .to_string(),
                        });
                    }
                    let call = self.parse_gate_call()?;
                    self.emit_gate_call(&call, &HashMap::new(), gates, 0)
                }
            },
            _ => Err(QsynxError::ParseError {
                line: tok.line,
                column: tok.col,
                message: format!("unexpected token `{:?}` at statement start", tok.kind),
            }),
        }
    }

    fn looks_like_qasm3_measure(&self) -> bool {
        // Pattern: ident ([idx])? = measure ...
        let mut p = self.pos + 1;
        if p < self.tokens.len() && self.tokens[p].kind == TokKind::LBracket {
            while p < self.tokens.len() && self.tokens[p].kind != TokKind::RBracket {
                p += 1;
            }
            p += 1;
        }
        p + 1 < self.tokens.len()
            && self.tokens[p].kind == TokKind::Eq
            && matches!(&self.tokens[p + 1].kind, TokKind::Ident(s) if s == "measure")
    }

    fn declare_creg(&mut self, name: String, size: usize) {
        if !self.cregs.contains_key(&name) {
            self.creg_order.push((name.clone(), size));
        }
        self.cregs.insert(name, size);
    }

    fn parse_reg_ref(&mut self) -> Result<(String, Option<usize>, usize, usize), QsynxError> {
        let (name, line, col) = self.expect_ident()?;
        let idx = if self.peek().kind == TokKind::LBracket {
            self.advance();
            let i = self.expect_usize()?;
            self.expect_kind(TokKind::RBracket, "`]`")?;
            Some(i)
        } else {
            None
        };
        Ok((name, idx, line, col))
    }

    #[allow(clippy::too_many_arguments)]
    fn record_measure(
        &mut self,
        qname: &str,
        qidx: Option<usize>,
        qline: usize,
        qcol: usize,
        cname: &str,
        cidx: Option<usize>,
        cline: usize,
        ccol: usize,
    ) -> Result<(), QsynxError> {
        let &(q_off, q_size) = self
            .qregs
            .get(qname)
            .ok_or_else(|| QsynxError::ParseError {
                line: qline,
                column: qcol,
                message: format!("undefined quantum register `{qname}`"),
            })?;
        let c_size = *self
            .cregs
            .get(cname)
            .ok_or_else(|| QsynxError::ParseError {
                line: cline,
                column: ccol,
                message: format!("undefined classical register `{cname}`"),
            })?;
        match (qidx, cidx) {
            (Some(qi), Some(ci)) => {
                if qi >= q_size {
                    return Err(QsynxError::InvalidQubit {
                        qubit: qi,
                        num_qubits: q_size,
                    });
                }
                if ci >= c_size {
                    return Err(QsynxError::ParseError {
                        line: cline,
                        column: ccol,
                        message: format!(
                            "classical bit index {ci} out of bounds for `{cname}[{c_size}]`"
                        ),
                    });
                }
                self.measures.push((q_off + qi, cname.to_string(), ci));
            }
            (None, Some(ci)) if q_size == 1 => {
                if ci >= c_size {
                    return Err(QsynxError::ParseError {
                        line: cline,
                        column: ccol,
                        message: format!(
                            "classical bit index {ci} out of bounds for `{cname}[{c_size}]`"
                        ),
                    });
                }
                self.measures.push((q_off, cname.to_string(), ci));
            }
            (Some(qi), None) if c_size == 1 => {
                if qi >= q_size {
                    return Err(QsynxError::InvalidQubit {
                        qubit: qi,
                        num_qubits: q_size,
                    });
                }
                self.measures.push((q_off + qi, cname.to_string(), 0));
            }
            (None, None) => {
                if q_size != c_size {
                    return Err(QsynxError::ParseError {
                        line: qline,
                        column: qcol,
                        message: format!(
                            "register size mismatch in measure: `{qname}[{q_size}]` vs `{cname}[{c_size}]`"
                        ),
                    });
                }
                for i in 0..q_size {
                    self.measures.push((q_off + i, cname.to_string(), i));
                }
            }
            _ => {
                return Err(QsynxError::ParseError {
                    line: qline,
                    column: qcol,
                    message: "measure must map single qubit to single bit or register to register"
                        .to_string(),
                });
            }
        }
        Ok(())
    }

    fn declare_qreg(
        &mut self,
        name: String,
        size: usize,
        line: usize,
        col: usize,
    ) -> Result<(), QsynxError> {
        if self.qregs.contains_key(&name) {
            return Err(QsynxError::ParseError {
                line,
                column: col,
                message: format!("duplicate quantum register `{name}`"),
            });
        }
        let offset = self.total_qubits;
        self.qregs.insert(name.clone(), (offset, size));
        self.total_qubits += size;
        if self.primary_qreg.is_none() {
            self.primary_qreg = Some(name);
        }
        Ok(())
    }

    fn parse_custom_gate(&mut self) -> Result<(), QsynxError> {
        self.advance(); // `gate`
        let (name, _, _) = self.expect_ident()?;
        let mut params = Vec::new();
        if self.peek().kind == TokKind::LParen {
            self.advance();
            if self.peek().kind != TokKind::RParen {
                loop {
                    let (p, _, _) = self.expect_ident()?;
                    params.push(p);
                    if self.peek().kind == TokKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            self.expect_kind(TokKind::RParen, "`)`")?;
        }
        let mut qubits = Vec::new();
        loop {
            let (q, _, _) = self.expect_ident()?;
            qubits.push(q);
            if self.peek().kind == TokKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.expect_kind(TokKind::LBrace, "`{`")?;
        let mut body = Vec::new();
        while self.peek().kind != TokKind::RBrace && self.peek().kind != TokKind::Eof {
            if self.peek().kind == TokKind::Semicolon {
                self.advance();
                continue;
            }
            if matches!(&self.peek().kind, TokKind::Ident(s) if s == "barrier") {
                while self.peek().kind != TokKind::Semicolon && self.peek().kind != TokKind::Eof {
                    self.advance();
                }
                self.expect_kind(TokKind::Semicolon, "`;`")?;
                continue;
            }
            body.push(self.parse_gate_call()?);
        }
        self.expect_kind(TokKind::RBrace, "`}`")?;
        self.custom_gates.insert(
            name,
            CustomGateDef {
                params,
                qubits,
                body,
            },
        );
        Ok(())
    }

    fn parse_gate_call(&mut self) -> Result<RawGateCall, QsynxError> {
        let (name, line, _) = self.expect_ident()?;
        let mut params = Vec::new();
        if self.peek().kind == TokKind::LParen {
            self.advance();
            if self.peek().kind != TokKind::RParen {
                let mut cur = Vec::new();
                let mut depth = 0usize;
                loop {
                    let t = self.peek().clone();
                    match t.kind {
                        TokKind::LParen => {
                            depth += 1;
                            cur.push(self.advance());
                        }
                        TokKind::RParen if depth == 0 => {
                            params.push(cur);
                            break;
                        }
                        TokKind::RParen => {
                            depth -= 1;
                            cur.push(self.advance());
                        }
                        TokKind::Comma if depth == 0 => {
                            self.advance();
                            params.push(std::mem::take(&mut cur));
                        }
                        TokKind::Eof => {
                            return Err(QsynxError::ParseError {
                                line: t.line,
                                column: t.col,
                                message: "unexpected EOF inside parameter list".to_string(),
                            });
                        }
                        _ => cur.push(self.advance()),
                    }
                }
            }
            self.expect_kind(TokKind::RParen, "`)`")?;
        }

        let mut args = Vec::new();
        loop {
            let (qname, _, _) = self.expect_ident()?;
            if self.peek().kind == TokKind::LBracket {
                self.advance();
                let idx = self.expect_usize()?;
                self.expect_kind(TokKind::RBracket, "`]`")?;
                args.push(ArgRef::Indexed(qname, idx));
            } else {
                args.push(ArgRef::Whole(qname));
            }
            if self.peek().kind == TokKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.expect_kind(TokKind::Semicolon, "`;`")?;
        Ok(RawGateCall {
            name,
            params,
            args,
            line,
        })
    }

    fn resolve_arg_qubits(
        &self,
        arg: &ArgRef,
        qmap: &HashMap<String, usize>,
        line: usize,
    ) -> Result<Vec<usize>, QsynxError> {
        match arg {
            ArgRef::Indexed(name, idx) => {
                if let Some(&(offset, size)) = self.qregs.get(name) {
                    if *idx >= size {
                        return Err(QsynxError::InvalidQubit {
                            qubit: *idx,
                            num_qubits: size,
                        });
                    }
                    Ok(vec![offset + idx])
                } else {
                    Err(QsynxError::ParseError {
                        line,
                        column: 1,
                        message: format!("undeclared quantum register `{name}`"),
                    })
                }
            }
            ArgRef::Whole(name) => {
                if let Some(&q) = qmap.get(name) {
                    Ok(vec![q])
                } else if let Some(&(offset, size)) = self.qregs.get(name) {
                    Ok((offset..offset + size).collect())
                } else {
                    Err(QsynxError::ParseError {
                        line,
                        column: 1,
                        message: format!("undeclared qubit or register `{name}`"),
                    })
                }
            }
        }
    }

    fn emit_gate_call(
        &self,
        call: &RawGateCall,
        env: &HashMap<String, f64>,
        out: &mut Vec<Gate>,
        depth: usize,
    ) -> Result<(), QsynxError> {
        self.emit_gate_call_with_qmap(call, env, &HashMap::new(), out, depth)
    }

    fn emit_gate_call_with_qmap(
        &self,
        call: &RawGateCall,
        env: &HashMap<String, f64>,
        qmap: &HashMap<String, usize>,
        out: &mut Vec<Gate>,
        depth: usize,
    ) -> Result<(), QsynxError> {
        if depth > 16 {
            return Err(QsynxError::ParseError {
                line: call.line,
                column: 1,
                message: "custom gate expansion exceeded max recursion depth (16)".to_string(),
            });
        }

        let mut param_vals = Vec::with_capacity(call.params.len());
        for ptoks in &call.params {
            param_vals.push(eval_expr(ptoks, env, call.line)?);
        }

        let mut resolved_args = Vec::with_capacity(call.args.len());
        for a in &call.args {
            resolved_args.push(self.resolve_arg_qubits(a, qmap, call.line)?);
        }

        // Handle register-broadcasting (all arguments either len 1 or equal len L)
        let broadcast_len = resolved_args.iter().map(Vec::len).max().unwrap_or(0);
        if broadcast_len == 0 {
            return Err(QsynxError::ParseError {
                line: call.line,
                column: 1,
                message: format!("gate `{}` called with empty qubit register", call.name),
            });
        }
        for v in &resolved_args {
            if v.len() != 1 && v.len() != broadcast_len {
                return Err(QsynxError::ParseError {
                    line: call.line,
                    column: 1,
                    message: format!("mismatched register sizes in call to `{}`", call.name),
                });
            }
        }

        for lane in 0..broadcast_len {
            let qargs: Vec<usize> = resolved_args
                .iter()
                .map(|v| if v.len() == 1 { v[0] } else { v[lane] })
                .collect();

            if let Some(def) = self.custom_gates.get(&call.name) {
                if def.params.len() != param_vals.len() || def.qubits.len() != qargs.len() {
                    return Err(QsynxError::ParseError {
                        line: call.line,
                        column: 1,
                        message: format!("arity mismatch in call to custom gate `{}`", call.name),
                    });
                }
                let mut child_env = HashMap::new();
                for (k, v) in def.params.iter().zip(param_vals.iter()) {
                    child_env.insert(k.clone(), *v);
                }
                let mut child_qmap = HashMap::new();
                for (k, q) in def.qubits.iter().zip(qargs.iter()) {
                    child_qmap.insert(k.clone(), *q);
                }
                for body_call in &def.body {
                    self.emit_gate_call_with_qmap(
                        body_call,
                        &child_env,
                        &child_qmap,
                        out,
                        depth + 1,
                    )?;
                }
            } else {
                lower_builtin_gate(&call.name, &param_vals, &qargs, call.line, out)?;
            }
        }
        Ok(())
    }
}

fn check_arity(
    name: &str,
    params: &[f64],
    expected_p: usize,
    qargs: &[usize],
    expected_q: usize,
    line: usize,
) -> Result<(), QsynxError> {
    if params.len() != expected_p || qargs.len() != expected_q {
        return Err(QsynxError::ParseError {
            line,
            column: 1,
            message: format!(
                "gate `{name}` expects {expected_p} params and {expected_q} qubits, got {} params and {} qubits",
                params.len(),
                qargs.len()
            ),
        });
    }
    Ok(())
}

fn push_ry(q: usize, theta: f64, out: &mut Vec<Gate>) {
    // Ry(theta) = S * H * Rz(theta) * H * Sdg (matrix product order), so circuit order: Sdg, H, Rz(theta), H, S
    out.push(Gate::Clifford1q {
        gate: Clifford1q::Sdg,
        target: q,
    });
    out.push(Gate::Clifford1q {
        gate: Clifford1q::H,
        target: q,
    });
    out.push(Gate::Rz {
        angle: theta,
        target: q,
    });
    out.push(Gate::Clifford1q {
        gate: Clifford1q::H,
        target: q,
    });
    out.push(Gate::Clifford1q {
        gate: Clifford1q::S,
        target: q,
    });
}

fn lower_builtin_gate(
    name: &str,
    params: &[f64],
    qargs: &[usize],
    line: usize,
    out: &mut Vec<Gate>,
) -> Result<(), QsynxError> {
    match name {
        "id" | "i" => {
            check_arity(name, params, 0, qargs, 1, line)?;
        }
        "x" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::X,
                target: qargs[0],
            });
        }
        "y" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Y,
                target: qargs[0],
            });
        }
        "z" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Z,
                target: qargs[0],
            });
        }
        "h" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: qargs[0],
            });
        }
        "s" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: qargs[0],
            });
        }
        "sdg" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: qargs[0],
            });
        }
        "sx" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            let q = qargs[0];
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: q,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
        }
        "sxdg" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            let q = qargs[0];
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: q,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
        }
        "t" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::T { target: qargs[0] });
        }
        "tdg" => {
            check_arity(name, params, 0, qargs, 1, line)?;
            out.push(Gate::Tdg { target: qargs[0] });
        }
        "rz" | "p" | "u1" => {
            check_arity(name, params, 1, qargs, 1, line)?;
            out.push(Gate::Rz {
                angle: params[0],
                target: qargs[0],
            });
        }
        "rx" => {
            check_arity(name, params, 1, qargs, 1, line)?;
            let q = qargs[0];
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
            out.push(Gate::Rz {
                angle: params[0],
                target: q,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            });
        }
        "ry" => {
            check_arity(name, params, 1, qargs, 1, line)?;
            push_ry(qargs[0], params[0], out);
        }
        "u" | "u3" | "U" => {
            check_arity(name, params, 3, qargs, 1, line)?;
            let (theta, phi, lam) = (params[0], params[1], params[2]);
            let q = qargs[0];
            out.push(Gate::Rz {
                angle: lam,
                target: q,
            });
            push_ry(q, theta, out);
            out.push(Gate::Rz {
                angle: phi,
                target: q,
            });
        }
        "u2" => {
            check_arity(name, params, 2, qargs, 1, line)?;
            let (phi, lam) = (params[0], params[1]);
            let q = qargs[0];
            out.push(Gate::Rz {
                angle: lam,
                target: q,
            });
            push_ry(q, FRAC_PI_2, out);
            out.push(Gate::Rz {
                angle: phi,
                target: q,
            });
        }
        "cx" | "CX" => {
            check_arity(name, params, 0, qargs, 2, line)?;
            out.push(Gate::Cnot {
                control: qargs[0],
                target: qargs[1],
            });
        }
        "cz" => {
            check_arity(name, params, 0, qargs, 2, line)?;
            let (c, t) = (qargs[0], qargs[1]);
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: t,
            });
            out.push(Gate::Cnot {
                control: c,
                target: t,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: t,
            });
        }
        "cy" => {
            check_arity(name, params, 0, qargs, 2, line)?;
            let (c, t) = (qargs[0], qargs[1]);
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: t,
            });
            out.push(Gate::Cnot {
                control: c,
                target: t,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: t,
            });
        }
        "swap" => {
            check_arity(name, params, 0, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Cnot {
                control: b,
                target: a,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
        }
        "cp" | "cu1" => {
            check_arity(name, params, 1, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            let half = 0.5 * params[0];
            out.push(Gate::Rz {
                angle: half,
                target: a,
            });
            out.push(Gate::Rz {
                angle: half,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Rz {
                angle: -half,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
        }
        "crz" => {
            check_arity(name, params, 1, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            let half = 0.5 * params[0];
            out.push(Gate::Rz {
                angle: half,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Rz {
                angle: -half,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
        }
        "rzz" => {
            check_arity(name, params, 1, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Rz {
                angle: params[0],
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
        }
        "rxx" => {
            check_arity(name, params, 1, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Rz {
                angle: params[0],
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: b,
            });
        }
        "ryy" => {
            check_arity(name, params, 1, qargs, 2, line)?;
            let (a, b) = (qargs[0], qargs[1]);
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: b,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Rz {
                angle: params[0],
                target: b,
            });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: b,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: a,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: b,
            });
        }
        "ccx" | "toffoli" => {
            check_arity(name, params, 0, qargs, 3, line)?;
            let (a, b, c) = (qargs[0], qargs[1], qargs[2]);
            // Standard 7-T Nielsen & Chuang Toffoli decomposition
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: c,
            });
            out.push(Gate::Cnot {
                control: b,
                target: c,
            });
            out.push(Gate::Tdg { target: c });
            out.push(Gate::Cnot {
                control: a,
                target: c,
            });
            out.push(Gate::T { target: c });
            out.push(Gate::Cnot {
                control: b,
                target: c,
            });
            out.push(Gate::Tdg { target: c });
            out.push(Gate::Cnot {
                control: a,
                target: c,
            });
            out.push(Gate::T { target: b });
            out.push(Gate::T { target: c });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
            out.push(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: c,
            });
            out.push(Gate::T { target: a });
            out.push(Gate::Tdg { target: b });
            out.push(Gate::Cnot {
                control: a,
                target: b,
            });
        }
        _ => {
            return Err(QsynxError::UnsupportedGate {
                name: name.to_string(),
                line,
            });
        }
    }
    Ok(())
}

// --- Expression parser for rotation parameters ---

struct ExprParser<'a> {
    tokens: &'a [Token],
    pos: usize,
    env: &'a HashMap<String, f64>,
    line: usize,
}

impl<'a> ExprParser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_add_sub(&mut self) -> Result<f64, QsynxError> {
        let mut val = self.parse_mul_div()?;
        while let Some(tok) = self.peek() {
            match tok.kind {
                TokKind::Plus => {
                    self.next();
                    val += self.parse_mul_div()?;
                }
                TokKind::Minus => {
                    self.next();
                    val -= self.parse_mul_div()?;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn parse_mul_div(&mut self) -> Result<f64, QsynxError> {
        let mut val = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match tok.kind {
                TokKind::Star => {
                    self.next();
                    val *= self.parse_unary()?;
                }
                TokKind::Slash => {
                    let sl_col = tok.col;
                    self.next();
                    let denom = self.parse_unary()?;
                    if denom == 0.0 {
                        return Err(QsynxError::ParseError {
                            line: self.line,
                            column: sl_col,
                            message: "division by zero in angle expression".to_string(),
                        });
                    }
                    val /= denom;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn parse_unary(&mut self) -> Result<f64, QsynxError> {
        if let Some(tok) = self.peek() {
            match tok.kind {
                TokKind::Plus => {
                    self.next();
                    return self.parse_unary();
                }
                TokKind::Minus => {
                    self.next();
                    return Ok(-self.parse_unary()?);
                }
                _ => {}
            }
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<f64, QsynxError> {
        let line = self.line;
        let tok = self.next().ok_or_else(|| QsynxError::ParseError {
            line,
            column: 1,
            message: "unexpected end of angle expression".to_string(),
        })?;
        match tok.kind {
            TokKind::Number(v) => Ok(v),
            TokKind::LParen => {
                let inner = self.parse_add_sub()?;
                let close = self.next().ok_or_else(|| QsynxError::ParseError {
                    line,
                    column: tok.col,
                    message: "unclosed `(` in angle expression".to_string(),
                })?;
                if close.kind != TokKind::RParen {
                    return Err(QsynxError::ParseError {
                        line: close.line,
                        column: close.col,
                        message: "expected `)` in angle expression".to_string(),
                    });
                }
                Ok(inner)
            }
            TokKind::Ident(id) => {
                if self.peek().is_some_and(|t| t.kind == TokKind::LParen) {
                    self.next();
                    let arg = self.parse_add_sub()?;
                    let close = self.next().ok_or_else(|| QsynxError::ParseError {
                        line,
                        column: tok.col,
                        message: format!("unclosed function call `{id}(...`"),
                    })?;
                    if close.kind != TokKind::RParen {
                        return Err(QsynxError::ParseError {
                            line: close.line,
                            column: close.col,
                            message: format!("expected `)` after `{id}(arg`"),
                        });
                    }
                    let res = match id.as_str() {
                        "sin" => arg.sin(),
                        "cos" => arg.cos(),
                        "tan" => arg.tan(),
                        "sqrt" => {
                            if arg < 0.0 {
                                return Err(QsynxError::ParseError {
                                    line: tok.line,
                                    column: tok.col,
                                    message: "sqrt of negative number in angle".to_string(),
                                });
                            }
                            arg.sqrt()
                        }
                        "exp" => arg.exp(),
                        _ => {
                            return Err(QsynxError::ParseError {
                                line: tok.line,
                                column: tok.col,
                                message: format!("unknown math function `{id}`"),
                            });
                        }
                    };
                    Ok(res)
                } else if let Some(&v) = self.env.get(&id) {
                    Ok(v)
                } else {
                    match id.as_str() {
                        "pi" => Ok(PI),
                        "tau" => Ok(TAU),
                        "euler" => Ok(E),
                        _ => Err(QsynxError::ParseError {
                            line: tok.line,
                            column: tok.col,
                            message: format!("unknown identifier `{id}` in angle expression"),
                        }),
                    }
                }
            }
            _ => Err(QsynxError::ParseError {
                line: tok.line,
                column: tok.col,
                message: format!("unexpected token `{:?}` in angle expression", tok.kind),
            }),
        }
    }
}

fn eval_expr(tokens: &[Token], env: &HashMap<String, f64>, line: usize) -> Result<f64, QsynxError> {
    if tokens.is_empty() {
        return Err(QsynxError::ParseError {
            line,
            column: 1,
            message: "empty parameter expression".to_string(),
        });
    }
    let mut parser = ExprParser {
        tokens,
        pos: 0,
        env,
        line,
    };
    let val = parser.parse_add_sub()?;
    if parser.pos != tokens.len() {
        let rem = &tokens[parser.pos];
        return Err(QsynxError::ParseError {
            line: rem.line,
            column: rem.col,
            message: "trailing tokens in angle expression".to_string(),
        });
    }
    if !val.is_finite() {
        return Err(QsynxError::NonFiniteAngle { angle: val });
    }
    Ok(val)
}

/// Parses an OpenQASM 2.0 or 3.0 string into a typed `Circuit` without panicking.
pub fn parse_qasm(input: &str) -> Result<Circuit, QsynxError> {
    let tokens = tokenize(input)?;
    Parser::new(tokens).parse_program()
}
