# comm-serial

An experimental TUI App for controlling and communicating with external implementations of the RDIM.

## Implementation

### Channels

Currently, only communications through the serial port are supported.

### TUI

The TUI engine is [Ratatui]. Inputs are handled by [tui-input]

[Ratatui]: https://ratatui.rs

[Ratatui github repository](https://github.com/ratatui/ratatui/tree/main)

[Ratatui on docs.rs](https://docs.rs/ratatui/latest/ratatui/)

[Ratatui crate](https://crates.io/crates/ratatui/)

[tui-input]: https://crates.io/crates/tui-input

[tui-input github repository](https://github.com/sayanarijit/tui-input/tree/main)

[tui-input on docs.rs](https://docs.rs/tui-input/latest/tui_input/index.html)

## License

Copyright (c) Misha Erementchouk <merement@gmail.com>

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE
