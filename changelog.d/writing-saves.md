### Changed

- If a save fails, the message says what stopped it, such as another
  program using the file or a full disk. It also says that your edits are
  still open.
- A save that is cut short or damaged is described as "damaged or
  incomplete" when you open it.

### Fixed

- Saving works while another program is reading the file. If that program
  won't share it, Galaxy Forge keeps trying for two seconds.
- If Stellaris writes the file while Galaxy Forge is saving it, you are
  asked which version to keep.
- A crash while saving no longer leaves a temporary file in the save folder
  for good. Once it is a day old, it is deleted when you open or save a
  file in that folder.
- An empty save is reported as damaged. Before, it opened as an empty map.
