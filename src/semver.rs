use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<Identifier>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum Identifier {
    Numeric(u64),
    Alpha(String),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ParseError {
    Empty,
    MissingField(&'static str),
    TooManyFields,
    InvalidNumber(String),
    InvalidPrerelease(String),
    InvalidBuild(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(formatter, "version is empty"),
            ParseError::MissingField(name) => write!(formatter, "missing {name} field"),
            ParseError::TooManyFields => write!(formatter, "too many core fields"),
            ParseError::InvalidNumber(value) => write!(formatter, "invalid numeric field: {value}"),
            ParseError::InvalidPrerelease(value) => {
                write!(formatter, "invalid prerelease: {value}")
            }
            ParseError::InvalidBuild(value) => write!(formatter, "invalid build metadata: {value}"),
        }
    }
}

impl Error for ParseError {}

impl Version {
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        if input.is_empty() {
            return Err(ParseError::Empty);
        }

        let without_build = match input.split_once('+') {
            Some((core, build)) => {
                validate_build(build)?;
                core
            }
            None => input,
        };

        let (core, prerelease_text) = match without_build.split_once('-') {
            Some((core, prerelease)) => (core, Some(prerelease)),
            None => (without_build, None),
        };

        let mut fields = core.split('.');
        let major = parse_core_field(fields.next(), "major")?;
        let minor = parse_core_field(fields.next(), "minor")?;
        let patch = parse_core_field(fields.next(), "patch")?;

        if fields.next().is_some() {
            return Err(ParseError::TooManyFields);
        }

        let pre = match prerelease_text {
            Some(text) => parse_prerelease(text)?,
            None => Vec::new(),
        };

        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

fn parse_core_field(field: Option<&str>, name: &'static str) -> Result<u64, ParseError> {
    let value = field.ok_or(ParseError::MissingField(name))?;

    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseError::InvalidNumber(value.to_string()));
    }

    if value.len() > 1 && value.starts_with('0') {
        return Err(ParseError::InvalidNumber(value.to_string()));
    }

    value
        .parse::<u64>()
        .map_err(|_| ParseError::InvalidNumber(value.to_string()))
}

fn validate_build(build: &str) -> Result<(), ParseError> {
    if build.is_empty() {
        return Err(ParseError::InvalidBuild(build.to_string()));
    }

    for identifier in build.split('.') {
        if identifier.is_empty() || !identifier.bytes().all(is_identifier_byte) {
            return Err(ParseError::InvalidBuild(build.to_string()));
        }
    }

    Ok(())
}

fn parse_prerelease(text: &str) -> Result<Vec<Identifier>, ParseError> {
    if text.is_empty() {
        return Err(ParseError::InvalidPrerelease(text.to_string()));
    }

    let mut identifiers = Vec::new();

    for part in text.split('.') {
        if part.is_empty() || !part.bytes().all(is_identifier_byte) {
            return Err(ParseError::InvalidPrerelease(text.to_string()));
        }

        if part.bytes().all(|byte| byte.is_ascii_digit()) {
            if part.len() > 1 && part.starts_with('0') {
                return Err(ParseError::InvalidPrerelease(text.to_string()));
            }

            let number = part
                .parse::<u64>()
                .map_err(|_| ParseError::InvalidPrerelease(text.to_string()))?;
            identifiers.push(Identifier::Numeric(number));
        } else {
            identifiers.push(Identifier::Alpha(part.to_string()));
        }
    }

    Ok(identifiers)
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-'
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;

        if !self.pre.is_empty() {
            write!(formatter, "-")?;

            for (index, identifier) in self.pre.iter().enumerate() {
                if index > 0 {
                    write!(formatter, ".")?;
                }

                match identifier {
                    Identifier::Numeric(number) => write!(formatter, "{number}")?,
                    Identifier::Alpha(text) => write!(formatter, "{text}")?,
                }
            }
        }

        Ok(())
    }
}
