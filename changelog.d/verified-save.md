### Changed

- Saving checks the new file before it replaces your save. If the check
  fails, the save on disk is left as it was.
- A crash while saving can no longer leave you without a save. The
  original stays in place until the new file is ready.
- A read-only save is no longer saved over. Save now reports the error
  instead.
