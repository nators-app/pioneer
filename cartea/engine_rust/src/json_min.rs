//! Zero-dependency safe recursive JSON parser & escaper (Pure Rust stdlib only).

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    pub fn as_str(&self) -> Option<&str> {
        if let JsonVal::Str(s) = self { Some(s) } else { None }
    }
    pub fn as_i64(&self) -> Option<i64> {
        if let JsonVal::Num(n) = self { Some(*n as i64) } else { None }
    }
    pub fn as_arr(&self) -> Option<&[JsonVal]> {
        if let JsonVal::Arr(a) = self { Some(a) } else { None }
    }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, JsonVal>> {
        if let JsonVal::Obj(o) = self { Some(o) } else { None }
    }
    pub fn get(&self, key: &str) -> Option<&JsonVal> {
        self.as_obj()?.get(key)
    }
    pub fn get_str(&self, key: &str) -> &str {
        self.get(key).and_then(|v| v.as_str()).unwrap_or("")
    }
    pub fn get_i64(&self, key: &str) -> i64 {
        self.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
    }
}

pub fn parse_json(input: &str) -> Result<JsonVal, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    skip_ws(&chars, &mut pos);
    let val = parse_val(&chars, &mut pos, 0)?;
    Ok(val)
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    // Also skip UTF-8 BOM if present at start
    while *pos < chars.len() && (chars[*pos].is_whitespace() || chars[*pos] == '\u{feff}') {
        *pos += 1;
    }
}

fn parse_val(chars: &[char], pos: &mut usize, depth: usize) -> Result<JsonVal, String> {
    if depth > 64 {
        return Err("JSON nesting depth limit exceeded".to_string());
    }
    skip_ws(chars, pos);
    if *pos >= chars.len() {
        return Err("Unexpected end of JSON".to_string());
    }
    match chars[*pos] {
        '"' => Ok(JsonVal::Str(parse_str(chars, pos)?)),
        '{' => parse_obj(chars, pos, depth + 1),
        '[' => parse_arr(chars, pos, depth + 1),
        't' => {
            expect_kw(chars, pos, "true")?;
            Ok(JsonVal::Bool(true))
        }
        'f' => {
            expect_kw(chars, pos, "false")?;
            Ok(JsonVal::Bool(false))
        }
        'n' => {
            expect_kw(chars, pos, "null")?;
            Ok(JsonVal::Null)
        }
        c if c == '-' || c.is_ascii_digit() => parse_num(chars, pos),
        c => Err(format!("Unexpected char '{}' at {}", c, *pos)),
    }
}

fn expect_kw(chars: &[char], pos: &mut usize, kw: &str) -> Result<(), String> {
    for expected in kw.chars() {
        if *pos >= chars.len() || chars[*pos] != expected {
            return Err(format!("Invalid keyword near {}", *pos));
        }
        *pos += 1;
    }
    Ok(())
}

fn parse_str(chars: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // skip opening quote
    let mut out = String::new();
    while *pos < chars.len() {
        let c = chars[*pos];
        *pos += 1;
        if c == '"' {
            return Ok(out);
        }
        if c == '\\' {
            if *pos >= chars.len() {
                return Err("Unterminated escape".to_string());
            }
            let esc = chars[*pos];
            *pos += 1;
            match esc {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    if *pos + 4 > chars.len() {
                        return Err("Invalid unicode escape".to_string());
                    }
                    let hex: String = chars[*pos..*pos + 4].iter().collect();
                    *pos += 4;
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                }
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Err("Unterminated string".to_string())
}

fn parse_num(chars: &[char], pos: &mut usize) -> Result<JsonVal, String> {
    let start = *pos;
    while *pos < chars.len() {
        let c = chars[*pos];
        if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
            *pos += 1;
        } else {
            break;
        }
    }
    let s: String = chars[start..*pos].iter().collect();
    let n = s.parse::<f64>().map_err(|e| format!("Invalid number '{}': {}", s, e))?;
    Ok(JsonVal::Num(n))
}

fn parse_arr(chars: &[char], pos: &mut usize, depth: usize) -> Result<JsonVal, String> {
    *pos += 1;
    let mut items = Vec::new();
    loop {
        skip_ws(chars, pos);
        if *pos >= chars.len() {
            return Err("Unterminated array".to_string());
        }
        if chars[*pos] == ']' {
            *pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        items.push(parse_val(chars, pos, depth)?);
        skip_ws(chars, pos);
        if *pos < chars.len() && chars[*pos] == ',' {
            *pos += 1;
        }
    }
}

fn parse_obj(chars: &[char], pos: &mut usize, depth: usize) -> Result<JsonVal, String> {
    *pos += 1;
    let mut map = BTreeMap::new();
    loop {
        skip_ws(chars, pos);
        if *pos >= chars.len() {
            return Err("Unterminated object".to_string());
        }
        if chars[*pos] == '}' {
            *pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        if chars[*pos] != '"' {
            return Err(format!("Expected string key at {}", *pos));
        }
        let key = parse_str(chars, pos)?;
        skip_ws(chars, pos);
        if *pos >= chars.len() || chars[*pos] != ':' {
            return Err(format!("Expected ':' after key '{}'", key));
        }
        *pos += 1;
        let val = parse_val(chars, pos, depth)?;
        map.insert(key, val);
        skip_ws(chars, pos);
        if *pos < chars.len() && chars[*pos] == ',' {
            *pos += 1;
        }
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}
