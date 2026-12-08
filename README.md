# Chaperon

Small cross-platform utility that launches a program and closes it when another process exits.

Inspired by [LNKLauncher](https://github.com/Hexaae/LNKLauncher).

## Usage

```sh
chaperon [OPTIONS] <program path> [arguments...]
```

Chaperon starts `<program path>`, waits for the process named by `--wait` to appear and exit, then terminates the launched program. Processes named by `--kill` are terminated after the launched program exits.

Without `--wait`, chaperon waits for the launched program to exit before terminating the `--kill` processes.

### Options

| Option                      | Description                                            | Default |
|-----------------------------|--------------------------------------------------------|---------|
| `-w, --wait <PROCESS_NAME>` | Process whose exit terminates the launched program     | -       |
| `-k, --kill <PROCESS_NAME>` | Process to terminate after exit; repeatable            | -       |
| `-t, --timeout <TIMEOUT>`   | Milliseconds to wait for the watched process to appear | `30000` |
| `-i, --interval <INTERVAL>` | Milliseconds between process checks                    | `1000`  |
| `-s, --silent`              | Hide the console window                                | `false` |

Process names are matched as given (for example, `helper.exe`); names that are not running are ignored.

Put arguments starting with `-` after `--` so they are passed to the launched program instead of parsed as chaperon options.

### Example

Launch Fortnite and close the Epic Games Launcher once the game closes:

```sh
chaperon --wait "FortniteClient" --kill "EpicGamesLauncher" <EPIC_GAMES_LAUNCHER> "com.epicgames.launcher://apps/fn%3A4fe75bbc5a674f4f9b356b5c90567da5%3AFortnite?action=launch&silent=true"
```

You can also run from the shortcut with the following command:

```sh
chaperon --wait "FortniteClient" --kill "EpicGamesLauncher" start <FORTNITE_SHORTCUT>
```

## Build

```sh
cargo build --release
```

## License

Copyright (c) Alexandre Breteau <contact@seldszar.fr> (https://seldszar.fr)

Released under the MIT License. See [LICENSE](LICENSE.md).
