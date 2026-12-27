//! Reads the files that Lite's story comes in. examples/lite_files writes them.

/// Text from a file. Files only have plain letters, so anything else means that this isn't text.
pub fn plain(bytes: &[u8]) -> &str {
    match core::str::from_utf8(bytes) {
        Ok(text) if text.is_ascii() => text,
        _ => "?",
    }
}

pub struct Reader {
    bytes: &'static [u8],
    at: usize,
}

impl Reader {
    pub fn new(bytes: &'static [u8]) -> Self {
        Reader { bytes, at: 0 }
    }

    /// All that hasn't been read yet.
    pub fn rest(&self) -> &'static [u8] {
        &self.bytes[self.at..]
    }

    /// The next `n` bytes, or as many as there are.
    pub fn bytes(&mut self, n: usize) -> &'static [u8] {
        let from = self.at;
        self.at = (from + n).min(self.bytes.len());
        &self.bytes[from..self.at]
    }

    /// The next byte. Past the end there is nothing but zeroes.
    pub fn u8(&mut self) -> u8 {
        self.bytes(1).first().copied().unwrap_or(0)
    }

    pub fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }

    pub fn text(&mut self) -> &'static str {
        let n = self.u16() as usize;
        plain(self.bytes(n))
    }
}
