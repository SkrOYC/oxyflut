use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum JsonValue {
    Null,
    Boolean(bool),
    Integer(i128),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub(crate) fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        if let Self::Object(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_array(&self) -> Option<&[JsonValue]> {
        if let Self::Array(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_string(&self) -> Option<&str> {
        if let Self::String(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_integer(&self) -> Option<i128> {
        if let Self::Integer(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    pub(crate) fn as_numeric(&self) -> Option<f64> {
        match self {
            Self::Integer(value) => Some(*value as f64),
            Self::Number(value) => Some(*value),
            Self::Null | Self::Boolean(_) | Self::String(_) | Self::Array(_) | Self::Object(_) => {
                None
            }
        }
    }
}

pub(crate) fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut parser = Parser::new(input);
    let value = parser.parse_value(0)?;
    parser.skip_whitespace();
    if parser.is_finished() {
        Ok(value)
    } else {
        Err("trailing bytes after JSON value".to_owned())
    }
}

struct Parser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            position: 0,
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, String> {
        if depth >= 64 {
            return Err("JSON nesting depth exceeds the test parser bound".to_owned());
        }
        self.skip_whitespace();
        match self.peek() {
            Some(b'{') => self.parse_object(depth),
            Some(b'[') => self.parse_array(depth),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b't') => self.parse_literal("true", JsonValue::Boolean(true)),
            Some(b'f') => self.parse_literal("false", JsonValue::Boolean(false)),
            Some(b'n') => self.parse_literal("null", JsonValue::Null),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            Some(_) => Err("unexpected JSON value start".to_owned()),
            None => Err("missing JSON value".to_owned()),
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.expect_byte(b'{')?;
        let mut object = BTreeMap::new();
        self.skip_whitespace();
        if self.consume_byte(b'}') {
            return Ok(JsonValue::Object(object));
        }
        loop {
            self.skip_whitespace();
            let key = self.parse_string()?;
            self.skip_whitespace();
            self.expect_byte(b':')?;
            let value = self.parse_value(depth + 1)?;
            if object.insert(key, value).is_some() {
                return Err("duplicate JSON object key".to_owned());
            }
            self.skip_whitespace();
            if self.consume_byte(b'}') {
                return Ok(JsonValue::Object(object));
            }
            self.expect_byte(b',')?;
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.expect_byte(b'[')?;
        let mut array = Vec::new();
        self.skip_whitespace();
        if self.consume_byte(b']') {
            return Ok(JsonValue::Array(array));
        }
        loop {
            array.push(self.parse_value(depth + 1)?);
            self.skip_whitespace();
            if self.consume_byte(b']') {
                return Ok(JsonValue::Array(array));
            }
            self.expect_byte(b',')?;
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect_byte(b'"')?;
        let mut output = String::new();
        loop {
            let Some(byte) = self.peek() else {
                return Err("unterminated JSON string".to_owned());
            };
            match byte {
                b'"' => {
                    self.advance();
                    return Ok(output);
                }
                b'\\' => {
                    self.advance();
                    output.push(self.parse_escape()?);
                }
                0x00..=0x1f => return Err("unescaped control character in JSON string".to_owned()),
                0x20..=0x7f => {
                    output.push(char::from(byte));
                    self.advance();
                }
                _ => {
                    let remaining = self
                        .input
                        .get(self.position..)
                        .ok_or_else(|| "invalid UTF-8 boundary".to_owned())?;
                    let character = remaining
                        .chars()
                        .next()
                        .ok_or_else(|| "invalid UTF-8 boundary".to_owned())?;
                    output.push(character);
                    self.position += character.len_utf8();
                }
            }
        }
    }

    fn parse_escape(&mut self) -> Result<char, String> {
        let Some(escaped) = self.peek() else {
            return Err("unterminated JSON escape".to_owned());
        };
        self.advance();
        match escaped {
            b'"' => Ok('"'),
            b'\\' => Ok('\\'),
            b'/' => Ok('/'),
            b'b' => Ok('\u{08}'),
            b'f' => Ok('\u{0c}'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.parse_unicode_escape(),
            _ => Err("invalid JSON escape".to_owned()),
        }
    }

    fn parse_unicode_escape(&mut self) -> Result<char, String> {
        let first = self.parse_hex_quad()?;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            self.expect_byte(b'\\')?;
            self.expect_byte(b'u')?;
            let second = self.parse_hex_quad()?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err("invalid low surrogate in JSON string".to_owned());
            }
            0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
        } else if (0xdc00..=0xdfff).contains(&first) {
            return Err("unpaired low surrogate in JSON string".to_owned());
        } else {
            first
        };
        char::from_u32(scalar).ok_or_else(|| "invalid Unicode scalar in JSON string".to_owned())
    }

    fn parse_hex_quad(&mut self) -> Result<u32, String> {
        let mut value = 0_u32;
        for _ in 0..4 {
            let Some(byte) = self.peek() else {
                return Err("truncated Unicode escape".to_owned());
            };
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a') + 10,
                b'A'..=b'F' => u32::from(byte - b'A') + 10,
                _ => return Err("invalid Unicode escape digit".to_owned()),
            };
            value = value * 16 + digit;
            self.advance();
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.position;
        let _ = self.consume_byte(b'-');
        match self.peek() {
            Some(b'0') => {
                self.advance();
                if let Some(b'0'..=b'9') = self.peek() {
                    return Err("JSON integer has a leading zero".to_owned());
                }
            }
            Some(b'1'..=b'9') => {
                self.advance();
                while let Some(b'0'..=b'9') = self.peek() {
                    self.advance();
                }
            }
            Some(_) | None => return Err("malformed JSON number".to_owned()),
        }
        let mut extended = false;
        if self.consume_byte(b'.') {
            extended = true;
            self.consume_required_digits()?;
        }
        if self.consume_byte(b'e') || self.consume_byte(b'E') {
            extended = true;
            let _ = self.consume_byte(b'+') || self.consume_byte(b'-');
            self.consume_required_digits()?;
        }
        let raw = self
            .input
            .get(start..self.position)
            .ok_or_else(|| "invalid JSON number boundary".to_owned())?;
        if extended {
            let number = raw
                .parse::<f64>()
                .map_err(|_| "invalid JSON number".to_owned())?;
            if number.is_finite() {
                Ok(JsonValue::Number(number))
            } else {
                Err("JSON number exceeds finite f64 range".to_owned())
            }
        } else {
            raw.parse::<i128>()
                .map(JsonValue::Integer)
                .map_err(|_| "JSON integer exceeds i128 range".to_owned())
        }
    }

    fn consume_required_digits(&mut self) -> Result<(), String> {
        if !matches!(self.peek(), Some(b'0'..=b'9')) {
            return Err("JSON number requires at least one digit".to_owned());
        }
        while let Some(b'0'..=b'9') = self.peek() {
            self.advance();
        }
        Ok(())
    }

    fn parse_literal(&mut self, literal: &str, value: JsonValue) -> Result<JsonValue, String> {
        let remaining = self
            .input
            .get(self.position..)
            .ok_or_else(|| "invalid literal boundary".to_owned())?;
        if !remaining.starts_with(literal) {
            return Err("invalid JSON literal".to_owned());
        }
        self.position += literal.len();
        Ok(value)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.advance();
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), String> {
        if self.consume_byte(expected) {
            Ok(())
        } else {
            Err(format!("expected byte {expected} in JSON input"))
        }
    }

    fn consume_byte(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn is_finished(&self) -> bool {
        self.position == self.bytes.len()
    }
}
