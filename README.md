# SigmaOS-SigmaOS-setarch

`setarch` — change the reported architecture and set personality flags.
Faithful port of util-linux `setarch(8)` (v2.41.3 semantics).

## What it does

- Sets the process `personality(2)` value: architecture domain
  (`linux32`, `i386`, `x86_64`, …) OR'd with personality option flags.
- `--list` — list settable architectures.
- `--show[=personality]` — decode the current or a given personality
  value into `PER_*`/`OPTION` names.
- Personality flags: `-R/--addr-no-randomize`, `-F/--fdpic-funcptrs`,
  `-Z/--mmap-page-zero`, `-L/--addr-compat-layout`,
  `-X/--read-implies-exec`, `-B/--32bit`, `-I/--short-inode`,
  `-S/--whole-seconds`, `-T/--sticky-timeouts`, `-3/--3gb`,
  `--uname-2.6`, `--4gb` (ignored, compat).
- `-v/--verbose` — prints `Switching on FLAG.` and
  `Execute command `X'.` traces.
- Progname dispatch: invoked under another name (e.g. a `linux64`
  symlink) that name is treated as the architecture request.
- With no command, executes `/bin/sh -sh`.

## Usage

```sh
sigmaos-setarch --list
sigmaos-setarch --show=0x40000
sigmaos-setarch -R /bin/true
sigmaos-setarch --uname-2.6 uname -r
sigmaos-setarch linux32 uname -m
```

## Verification

- 30 tests green (`cargo test`), clippy `-D warnings` clean, fmt clean.
- Differential vs `/usr/bin/setarch` (util-linux 2.41.3): **90+
  invocations byte-identical** stdout+stderr+rc, including
  archwrapper symlink modes (`linux64`, `i386`, `sparc32bash`) and
  live personality effects (`linux32 uname -m`).

## License

GPL-3.0-or-later
