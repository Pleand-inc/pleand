use crate::fault::Problem;
use crate::token::{Keyword, Kind, Sign, Token};
use crate::tree::Span;

const MOST_DIGITS_OF_A_DECIMAL: usize = 38;

struct Lexer {
    chars: Vec<(usize, char)>,
    position: usize,
    length: usize,
    signs: SignsOfNumbers,
    tokens: Vec<Token>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SignsOfNumbers {
    Operators,
    PartsOfTheNumber,
}

pub(crate) fn tokens_of(text: &str) -> Vec<Token> {
    tokens_with(text, SignsOfNumbers::Operators)
}

pub(crate) fn tokens_of_plain_values(text: &str) -> Vec<Token> {
    tokens_with(text, SignsOfNumbers::PartsOfTheNumber)
}

fn tokens_with(text: &str, signs: SignsOfNumbers) -> Vec<Token> {
    let mut lexer = Lexer {
        chars: text.char_indices().collect(),
        position: 0,
        length: text.len(),
        signs,
        tokens: Vec::new(),
    };
    let last = match lexer.code() {
        Ok(()) => {
            let end = lexer.tokens.last().map_or(0, |token| token.span.end);
            Token {
                kind: Kind::End,
                span: Span { start: end, end },
            }
        }
        Err(fault) => fault,
    };
    lexer.tokens.push(last);
    lexer.tokens
}

fn is_name_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

pub(crate) fn is_one_name(text: &str) -> bool {
    text.chars().all(is_name_character) && Keyword::of(text).is_none()
}

fn digits_that_count(whole: &str, fraction: &str) -> usize {
    whole.trim_start_matches('0').len() + fraction.trim_end_matches('0').len()
}

impl Lexer {
    fn current(&self) -> Option<(usize, char)> {
        self.chars.get(self.position).copied()
    }

    fn following(&self) -> Option<char> {
        self.chars
            .get(self.position + 1)
            .map(|&(_, character)| character)
    }

    fn offset(&self) -> usize {
        self.current().map_or(self.length, |(offset, _)| offset)
    }

    fn step(&mut self) {
        self.position += 1;
    }

    fn push(&mut self, kind: Kind, start: usize) {
        let end = self.offset();
        self.tokens.push(Token {
            kind,
            span: Span { start, end },
        });
    }

    fn fault(&self, problem: Problem, start: usize) -> Token {
        Token {
            kind: Kind::Fault(problem),
            span: Span {
                start,
                end: self.offset(),
            },
        }
    }

    fn not_closed(open: usize) -> Token {
        Token {
            kind: Kind::Fault(Problem::TextNotClosed),
            span: Span {
                start: open,
                end: open + 1,
            },
        }
    }

    fn code(&mut self) -> Result<(), Token> {
        loop {
            self.skip_space(None)?;
            let Some((start, character)) = self.current() else {
                return Ok(());
            };
            if character == '"' {
                self.text(start)?;
            } else {
                self.word(start, character)?;
            }
        }
    }

    fn skip_space(&mut self, open: Option<usize>) -> Result<(), Token> {
        while let Some((_, character)) = self.current() {
            match character {
                ' ' | '\t' | '\r' => self.step(),
                '\n' => {
                    if let Some(open) = open {
                        return Err(Self::not_closed(open));
                    }
                    self.step();
                }
                '/' if self.following() == Some('/') => self.skip_comment(),
                _ => return Ok(()),
            }
        }
        Ok(())
    }

    fn skip_comment(&mut self) {
        while self
            .current()
            .is_some_and(|(_, character)| character != '\n')
        {
            self.step();
        }
    }

    fn word(&mut self, start: usize, character: char) -> Result<(), Token> {
        if character.is_ascii_alphabetic() || character == '_' {
            self.name(start);
            Ok(())
        } else if character.is_ascii_digit() || self.is_at_the_sign_of_a_number(character) {
            self.number(start)
        } else if character.is_alphanumeric() {
            self.step();
            Err(self.fault(Problem::OutsideAscii, start))
        } else {
            self.sign(start, character)
        }
    }

    fn name(&mut self, start: usize) {
        let mut word = String::new();
        while let Some((_, character)) = self
            .current()
            .filter(|&(_, character)| is_name_character(character))
        {
            word.push(character);
            self.step();
        }
        let kind = Keyword::of(&word).map_or(Kind::Name(word), Kind::Keyword);
        self.push(kind, start);
    }

    fn digits(&mut self) -> String {
        let mut digits = String::new();
        while let Some((_, digit)) = self
            .current()
            .filter(|&(_, character)| character.is_ascii_digit())
        {
            digits.push(digit);
            self.step();
        }
        digits
    }

    fn is_at(&self, wanted: char) -> bool {
        self.current()
            .is_some_and(|(_, character)| character == wanted)
    }

    fn is_at_the_sign_of_a_number(&self, character: char) -> bool {
        self.signs == SignsOfNumbers::PartsOfTheNumber
            && character == '-'
            && self.following().is_some_and(|next| next.is_ascii_digit())
    }

    fn sign_of_the_number(&mut self) -> &'static str {
        if self.is_at('-') {
            self.step();
            return "-";
        }
        ""
    }

    fn number(&mut self, start: usize) -> Result<(), Token> {
        let mut digits = format!("{}{}", self.sign_of_the_number(), self.digits());
        if !self.is_at('.') {
            return match digits.parse::<i64>() {
                Ok(value) => {
                    self.push(Kind::Int(value), start);
                    Ok(())
                }
                Err(cause) => Err(self.fault(Problem::IntTooLarge(cause), start)),
            };
        }
        self.step();
        let fraction = self.digits();
        if fraction.is_empty() {
            return Err(self.fault(Problem::NoDigitsAfterPoint, self.offset()));
        }
        if digits_that_count(&digits, &fraction) > MOST_DIGITS_OF_A_DECIMAL {
            return Err(self.fault(Problem::DecimalTooLong, start));
        }
        digits.push('.');
        digits.push_str(&fraction);
        self.push(Kind::Decimal(digits), start);
        Ok(())
    }

    fn sign(&mut self, start: usize, character: char) -> Result<(), Token> {
        let pair = self
            .following()
            .and_then(|next| Sign::of(&format!("{character}{next}")));
        if let Some(sign) = pair {
            self.step();
            self.step();
            self.push(Kind::Sign(sign), start);
            return Ok(());
        }
        self.step();
        match Sign::of(character.encode_utf8(&mut [0; 4])) {
            Some(sign) => {
                self.push(Kind::Sign(sign), start);
                Ok(())
            }
            None => Err(self.fault(Problem::NoWord(character), start)),
        }
    }

    fn text(&mut self, open: usize) -> Result<(), Token> {
        self.step();
        self.push(Kind::TextOpen, open);
        loop {
            let start = self.offset();
            let (chars, stop) = self.text_chars(open)?;
            if !chars.is_empty() {
                self.push(Kind::TextChars(chars), start);
            }
            if stop == '"' {
                let close = self.offset();
                self.step();
                self.push(Kind::TextClose, close);
                return Ok(());
            }
            self.interpolation(open)?;
        }
    }

    fn text_chars(&mut self, open: usize) -> Result<(String, char), Token> {
        let mut chars = String::new();
        loop {
            let Some((at, character)) = self.current() else {
                return Err(Self::not_closed(open));
            };
            match character {
                '"' | '{' => return Ok((chars, character)),
                '\n' => return Err(Self::not_closed(open)),
                '}' => {
                    self.step();
                    return Err(self.fault(Problem::LoneClosingBrace, at));
                }
                '\\' => chars.push(self.escape(at, open)?),
                other => {
                    chars.push(other);
                    self.step();
                }
            }
        }
    }

    fn escape(&mut self, at: usize, open: usize) -> Result<char, Token> {
        self.step();
        let Some((_, character)) = self.current() else {
            return Err(Self::not_closed(open));
        };
        let written = match character {
            '{' | '}' | '"' | '\\' => character,
            'n' => '\n',
            '\n' => return Err(Self::not_closed(open)),
            _ => {
                self.step();
                return Err(self.fault(Problem::UnknownEscape, at));
            }
        };
        self.step();
        Ok(written)
    }

    fn interpolation(&mut self, open: usize) -> Result<(), Token> {
        let start = self.offset();
        self.step();
        self.push(Kind::InterpolationOpen, start);
        let mut depth = 0_usize;
        loop {
            self.skip_space(Some(open))?;
            let Some((start, character)) = self.current() else {
                return Err(Self::not_closed(open));
            };
            match character {
                '"' => {
                    self.step();
                    return Err(self.fault(Problem::TextInExpressionOfText, start));
                }
                '}' if depth == 0 => {
                    self.step();
                    self.push(Kind::InterpolationClose, start);
                    return Ok(());
                }
                '}' => depth -= 1,
                '{' => depth += 1,
                _ => {}
            }
            self.word(start, character)?;
        }
    }
}
