# SigmaOS-setarch

Change reported architecture and set personality flags: personality(2) domains, --list/--show decode, -R/-B/-I/-S/-T/-F/-Z/-L/-X/-3/--uname-2.6 flags, progname dispatch for symlink wrappers, /bin/sh fallback (util-linux setarch port)

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `setarch`, `sigmaos-setarch`, `personality-flags`
- **Depends on:** none declared
- **Test evidence:** `30 tests green; differential vs util-linux 2.41.3 setarch byte-identical stdout/stderr/rc across 90 invocations incl. archwrapper symlink modes`
- **Next milestone:** none — flag-complete port

## Overview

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

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-setarch)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
