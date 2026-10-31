use std::fmt;

/// The exact mathematical value of a decimal or hexadecimal source integer.
///
/// Parsing establishes source syntax, independently of a target's runtime
/// range. Conversion to an `Int` layout must use [`Self::to_i32`]; neither
/// parsing nor negation truncates the value. Original spelling and ranges
/// belong to source syntax, separately from this mathematical value.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IntegerLiteral {
    negative: bool,
    // Canonical little-endian base-2^32 magnitude, without leading zero words.
    // An empty magnitude is zero and always has a nonnegative sign.
    magnitude: Vec<u32>,
}

impl IntegerLiteral {
    /// Parses an optional sign followed by decimal digits or a `0x`/`0X`
    /// hexadecimal magnitude. Whitespace and separators are not source digits.
    pub fn parse(text: &str) -> Option<Self> {
        let (negative, digits) = if let Some(digits) = text.strip_prefix('-') {
            (true, digits)
        } else {
            (false, text.strip_prefix('+').unwrap_or(text))
        };
        let (radix, digits) = match digits
            .strip_prefix("0x")
            .or_else(|| digits.strip_prefix("0X"))
        {
            Some(digits) => (16, digits),
            None => (10, digits),
        };
        if digits.is_empty() {
            return None;
        }
        let mut magnitude = Vec::new();
        for digit in digits.bytes() {
            let value = match digit {
                b'0'..=b'9' => u32::from(digit - b'0'),
                b'a'..=b'f' => u32::from(digit - b'a') + 10,
                b'A'..=b'F' => u32::from(digit - b'A') + 10,
                _ => return None,
            };
            if value >= radix {
                return None;
            }
            let mut carry = u64::from(value);
            for word in &mut magnitude {
                let product = u64::from(*word) * u64::from(radix) + carry;
                *word = product as u32;
                carry = product >> 32;
            }
            if carry != 0 {
                magnitude.push(carry as u32);
            }
        }
        Some(Self {
            negative: negative && !magnitude.is_empty(),
            magnitude,
        })
    }

    /// Returns the mathematical negation, including values outside host and
    /// target integer ranges. Zero retains its canonical nonnegative sign.
    pub fn negated(&self) -> Self {
        Self {
            negative: !self.negative && !self.magnitude.is_empty(),
            magnitude: self.magnitude.clone(),
        }
    }

    /// Converts only when the complete mathematical value fits signed i32.
    pub fn to_i32(&self) -> Option<i32> {
        let magnitude = match self.magnitude.as_slice() {
            [] => 0,
            [word] => i64::from(*word),
            _ => return None,
        };
        i32::try_from(if self.negative { -magnitude } else { magnitude }).ok()
    }
}

impl From<i32> for IntegerLiteral {
    fn from(value: i32) -> Self {
        Self {
            negative: value < 0,
            magnitude: if value == 0 {
                Vec::new()
            } else {
                vec![value.unsigned_abs()]
            },
        }
    }
}

impl fmt::Display for IntegerLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.magnitude.is_empty() {
            return f.write_str("0");
        }
        if self.negative {
            f.write_str("-")?;
        }
        // Dividing a base-2^32 magnitude by 10^9 keeps the full intermediate
        // below 10^9 * 2^32, which fits u64 even for arbitrarily many words.
        let mut words = self.magnitude.clone();
        let mut chunks = Vec::new();
        while !words.is_empty() {
            let mut remainder = 0u64;
            for word in words.iter_mut().rev() {
                let dividend = (remainder << 32) | u64::from(*word);
                *word = (dividend / 1_000_000_000) as u32;
                remainder = dividend % 1_000_000_000;
            }
            chunks.push(remainder);
            while words.last() == Some(&0) {
                words.pop();
            }
        }
        if let Some(first) = chunks.pop() {
            write!(f, "{first}")?;
        }
        for chunk in chunks.into_iter().rev() {
            write!(f, "{chunk:09}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
