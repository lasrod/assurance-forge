//! A change file read from disk, held beside the open case (#1489).

use crate::Desktop;
use af_api::contract::ChangesOpened;
use af_files::Capped;
use std::path::Path;

impl Desktop {
    /// The change file at `path`, held beside the open case; one over its cap
    /// is refused by its size, unread (SD14).
    pub fn open_changes_from(&mut self, path: &Path) -> Result<ChangesOpened, String> {
        let read = af_files::read_capped(path, af_api::changes::changes_bytes_max())
            .map_err(|_| "file-unreadable".to_owned())?;
        Ok(match read {
            Capped::Bytes(bytes) => self.core.open_changes(&bytes),
            Capped::TooLarge(_) => af_api::changes::changes_too_large(),
        })
    }
}
