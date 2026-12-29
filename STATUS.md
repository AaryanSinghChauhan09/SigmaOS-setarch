# STATUS — SigmaOS-SigmaOS-setarch

- **Status**: Beta — implemented, oracle-verified.
- **Reference**: util-linux `setarch(8)` v2.41.3.
- **Differential**: 90+ invocations byte-identical vs `/usr/bin/setarch`
  (stdout+stderr+rc), including symlink-wrapper progname dispatch.

## Limits

- Architecture domain table covers the x86/x86-64 set plus the runtime
  `uname -m` placeholder; non-x86 kernels may expose fewer domains
  (same as the reference on such kernels).
- `personality(2)` is a process-wide syscall; effects (e.g. `linux32`
  uname machine, `ADDR_NO_RANDOMIZE`) are verified live via child
  commands.
- `--4gb` accepted and ignored, matching upstream.
