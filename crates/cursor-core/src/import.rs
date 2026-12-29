use crate::{Error, Result, limits};

/// One allowance for the archive, the decoded variants, and their copies.
pub(crate) struct ImportBudget {
    bytes: u64,
    entries: usize,
    inf: u64,
}

impl Default for ImportBudget {
    fn default() -> Self {
        Self {
            bytes: limits::PACK_BYTES,
            entries: limits::PACK_FILES * 2,
            inf: 4 * 1024 * 1024,
        }
    }
}

impl ImportBudget {
    pub fn remaining(&self) -> u64 {
        self.bytes
    }

    pub fn bytes(&mut self, count: u64) -> Result<()> {
        self.bytes = self
            .bytes
            .checked_sub(count)
            .ok_or(Error::TooLarge("the pack"))?;
        Ok(())
    }

    pub fn entries(&mut self, count: usize) -> Result<()> {
        self.entries = self
            .entries
            .checked_sub(count)
            .ok_or(Error::TooLarge("the pack entries"))?;
        Ok(())
    }

    pub fn inf(&mut self, count: usize) -> Result<()> {
        self.inf = self
            .inf
            .checked_sub(count as u64)
            .ok_or(Error::TooLarge("the INF expansion"))?;
        self.bytes(count as u64)
    }
}
