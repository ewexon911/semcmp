use std::cmp::Ordering;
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

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_prerelease(&self.pre, &other.pre))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(left: &[Identifier], right: &[Identifier]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (left_identifier, right_identifier) in left.iter().zip(right.iter()) {
                let order = compare_identifier(left_identifier, right_identifier);

                if order != Ordering::Equal {
                    return order;
                }
            }

            left.len().cmp(&right.len())
        }
    }
}

fn compare_identifier(left: &Identifier, right: &Identifier) -> Ordering {
    match (left, right) {
        (Identifier::Numeric(left), Identifier::Numeric(right)) => left.cmp(right),
        (Identifier::Numeric(_), Identifier::Alpha(_)) => Ordering::Less,
        (Identifier::Alpha(_), Identifier::Numeric(_)) => Ordering::Greater,
        (Identifier::Alpha(left), Identifier::Alpha(right)) => left.cmp(right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).expect("valid version")
    }

    #[test]
    fn orders_core_numbers_numerically() {
        assert!(version("1.10.0") > version("1.2.3"));
        assert!(version("2.0.0") > version("1.99.99"));
        assert!(version("0.0.2") > version("0.0.1"));
    }

    #[test]
    fn release_outranks_prerelease() {
        assert!(version("1.0.0") > version("1.0.0-rc.1"));
        assert!(version("1.0.0-alpha") < version("1.0.0"));
    }

    #[test]
    fn numeric_prerelease_identifiers_sort_numerically() {
        assert!(version("1.0.0-alpha.10") > version("1.0.0-alpha.2"));
        assert!(version("1.0.0-2") < version("1.0.0-10"));
    }

    #[test]
    fn numeric_identifiers_rank_before_alphanumeric() {
        assert!(version("1.0.0-1") < version("1.0.0-alpha"));
        assert!(version("1.0.0-alpha") > version("1.0.0-1"));
    }

    #[test]
    fn shorter_prerelease_loses_when_prefix_matches() {
        assert!(version("1.0.0-alpha") < version("1.0.0-alpha.1"));
        assert!(version("1.0.0-alpha.1") > version("1.0.0-alpha"));
    }

    #[test]
    fn build_metadata_does_not_affect_precedence() {
        assert_eq!(version("1.2.3+001"), version("1.2.3+999"));
        assert_eq!(version("1.2.3-alpha+one"), version("1.2.3-alpha+two"));
    }

    #[test]
    fn rejects_malformed_versions() {
        assert!(Version::parse("").is_err());
        assert!(Version::parse("1.2").is_err());
        assert!(Version::parse("1.2.3.4").is_err());
        assert!(Version::parse("01.2.3").is_err());
        assert!(Version::parse("1.2.3-01").is_err());
        assert!(Version::parse("1.2.3-").is_err());
        assert!(Version::parse("1.2.3+").is_err());
    }

    #[test]
    fn displays_original_prerelease_shape() {
        assert_eq!(version("1.2.3-alpha.4").to_string(), "1.2.3-alpha.4");
        assert_eq!(version("1.2.3+build.9").to_string(), "1.2.3");
    }
}
