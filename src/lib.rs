// SPDX-License-Identifier: GPL-3.0-or-later
//! setarch — change the reported architecture and set personality flags.
//!
//! Faithful port of util-linux `setarch(8)` semantics:
//!
//! - personality(2) syscall with PER_* type + option bits
//! - arch table (`--list`), `--show[=personality]` decode
//! - progname dispatch: invoked under another name → that name is
//!   the architecture (symlink wrappers like linux64/i386)
//! - `-v` "Switching on X." / "Execute command `Y'." traces
//! - default `/bin/sh -sh` when no command follows

/// Option bits (linux/personality.h).
pub const UNAME26: u32 = 0x0020000;
/// `ADDR_NO_RANDOMIZE`.
pub const ADDR_NO_RANDOMIZE: u32 = 0x0040000;
/// `FDPIC_FUNCPTRS`.
pub const FDPIC_FUNCPTRS: u32 = 0x0080000;
/// `MMAP_PAGE_ZERO`.
pub const MMAP_PAGE_ZERO: u32 = 0x0100000;
/// `ADDR_COMPAT_LAYOUT`.
pub const ADDR_COMPAT_LAYOUT: u32 = 0x0200000;
/// `READ_IMPLIES_EXEC`.
pub const READ_IMPLIES_EXEC: u32 = 0x0400000;
/// `ADDR_LIMIT_32BIT`.
pub const ADDR_LIMIT_32BIT: u32 = 0x0800000;
/// `SHORT_INODE`.
pub const SHORT_INODE: u32 = 0x1000000;
/// `WHOLE_SECONDS`.
pub const WHOLE_SECONDS: u32 = 0x2000000;
/// `STICKY_TIMEOUTS`.
pub const STICKY_TIMEOUTS: u32 = 0x4000000;
/// `ADDR_LIMIT_3GB`.
pub const ADDR_LIMIT_3GB: u32 = 0x8000000;

/// `PER_MASK` — low byte holds the personality type.
pub const PER_MASK: u32 = 0x00ff;

/// Personality type values (sys/personality.h), including the
/// option bits the enum folds in.
pub const PER_LINUX: u32 = 0x0000;
/// `PER_LINUX_32BIT` = PER_LINUX | ADDR_LIMIT_32BIT.
pub const PER_LINUX_32BIT: u32 = ADDR_LIMIT_32BIT;
/// `PER_LINUX_FDPIC` = PER_LINUX | FDPIC_FUNCPTRS.
pub const PER_LINUX_FDPIC: u32 = FDPIC_FUNCPTRS;
/// `PER_SVR4`.
pub const PER_SVR4: u32 = 0x0001 | STICKY_TIMEOUTS | MMAP_PAGE_ZERO;
/// `PER_SVR3`.
pub const PER_SVR3: u32 = 0x0002 | STICKY_TIMEOUTS | SHORT_INODE;
/// `PER_SCOSVR3`.
pub const PER_SCOSVR3: u32 = 0x0003 | STICKY_TIMEOUTS | WHOLE_SECONDS | SHORT_INODE;
/// `PER_OSR5`.
pub const PER_OSR5: u32 = 0x0003 | STICKY_TIMEOUTS | WHOLE_SECONDS;
/// `PER_WYSEV386`.
pub const PER_WYSEV386: u32 = 0x0004 | STICKY_TIMEOUTS | SHORT_INODE;
/// `PER_ISCR4`.
pub const PER_ISCR4: u32 = 0x0005 | STICKY_TIMEOUTS;
/// `PER_BSD`.
pub const PER_BSD: u32 = 0x0006;
/// `PER_SUNOS`.
pub const PER_SUNOS: u32 = 0x0006 | STICKY_TIMEOUTS;
/// `PER_XENIX`.
pub const PER_XENIX: u32 = 0x0007 | STICKY_TIMEOUTS | SHORT_INODE;
/// `PER_LINUX32`.
pub const PER_LINUX32: u32 = 0x0008;
/// `PER_LINUX32_3GB`.
pub const PER_LINUX32_3GB: u32 = PER_LINUX32 | ADDR_LIMIT_3GB;
/// `PER_IRIX32`.
pub const PER_IRIX32: u32 = 0x0009 | STICKY_TIMEOUTS;
/// `PER_IRIXN32`.
pub const PER_IRIXN32: u32 = 0x000a | STICKY_TIMEOUTS;
/// `PER_IRIX64`.
pub const PER_IRIX64: u32 = 0x000b | STICKY_TIMEOUTS;
/// `PER_RISCOS`.
pub const PER_RISCOS: u32 = 0x000c;
/// `PER_SOLARIS`.
pub const PER_SOLARIS: u32 = 0x000d | STICKY_TIMEOUTS;
/// `PER_UW7`.
pub const PER_UW7: u32 = 0x000e | STICKY_TIMEOUTS | MMAP_PAGE_ZERO;
/// `PER_OSF4`.
pub const PER_OSF4: u32 = 0x000f;
/// `PER_HPUX`.
pub const PER_HPUX: u32 = 0x0010;

/// `(value, name)` for every known personality (ALL_PERSONALITIES).
pub const ALL_PERSONALITIES: &[(u32, &str)] = &[
    (PER_LINUX, "PER_LINUX"),
    (PER_LINUX_32BIT, "PER_LINUX_32BIT"),
    (PER_LINUX_FDPIC, "PER_LINUX_FDPIC"),
    (PER_SVR4, "PER_SVR4"),
    (PER_SVR3, "PER_SVR3"),
    (PER_SCOSVR3, "PER_SCOSVR3"),
    (PER_OSR5, "PER_OSR5"),
    (PER_WYSEV386, "PER_WYSEV386"),
    (PER_ISCR4, "PER_ISCR4"),
    (PER_BSD, "PER_BSD"),
    (PER_SUNOS, "PER_SUNOS"),
    (PER_XENIX, "PER_XENIX"),
    (PER_LINUX32, "PER_LINUX32"),
    (PER_LINUX32_3GB, "PER_LINUX32_3GB"),
    (PER_IRIX32, "PER_IRIX32"),
    (PER_IRIXN32, "PER_IRIXN32"),
    (PER_IRIX64, "PER_IRIX64"),
    (PER_RISCOS, "PER_RISCOS"),
    (PER_SOLARIS, "PER_SOLARIS"),
    (PER_UW7, "PER_UW7"),
    (PER_OSF4, "PER_OSF4"),
    (PER_HPUX, "PER_HPUX"),
];

/// `(value, name)` for every personality option bit (ALL_OPTIONS).
pub const ALL_OPTIONS: &[(u32, &str)] = &[
    (UNAME26, "UNAME26"),
    (ADDR_NO_RANDOMIZE, "ADDR_NO_RANDOMIZE"),
    (FDPIC_FUNCPTRS, "FDPIC_FUNCPTRS"),
    (MMAP_PAGE_ZERO, "MMAP_PAGE_ZERO"),
    (ADDR_COMPAT_LAYOUT, "ADDR_COMPAT_LAYOUT"),
    (READ_IMPLIES_EXEC, "READ_IMPLIES_EXEC"),
    (ADDR_LIMIT_32BIT, "ADDR_LIMIT_32BIT"),
    (SHORT_INODE, "SHORT_INODE"),
    (WHOLE_SECONDS, "WHOLE_SECONDS"),
    (STICKY_TIMEOUTS, "STICKY_TIMEOUTS"),
    (ADDR_LIMIT_3GB, "ADDR_LIMIT_3GB"),
];

/// One execution-domain transition `(perval, target_arch, result_arch)`.
pub type ArchDomain = (i32, &'static str, &'static str);

/// x86-64 domain table plus the runtime placeholder filled from
/// `uname -m` when the machine isn't already a target.
pub fn arch_domains() -> Vec<ArchDomain> {
    let mut doms: Vec<ArchDomain> = vec![
        (UNAME26 as i32, "uname26", ""),
        (PER_LINUX32 as i32, "linux32", "i386"),
        (PER_LINUX as i32, "linux64", "x86_64"),
        (PER_LINUX32 as i32, "i386", "i386"),
        (PER_LINUX32 as i32, "i486", "i386"),
        (PER_LINUX32 as i32, "i586", "i386"),
        (PER_LINUX32 as i32, "i686", "i386"),
        (PER_LINUX32 as i32, "athlon", "i386"),
        (PER_LINUX as i32, "x86_64", "x86_64"),
        // placeholder slot filled below when machine is new
        (-1, "", ""),
    ];
    let machine = uname_machine();
    let has_machine = doms.iter().any(|(_, t, _)| *t == machine);
    if !has_machine && !machine.is_empty() {
        // word size 64 → PER_LINUX on this platform
        let m = machine_leak(&machine);
        let last = doms.len() - 1;
        doms[last] = (PER_LINUX as i32, m, m);
    } else {
        doms.pop();
    }
    doms
}

fn machine_leak(s: &str) -> &'static str {
    // uname machine strings are short; leak is fine for a CLI process
    Box::leak(s.to_string().into_boxed_str())
}

/// `uname(2)` machine field.
pub fn uname_machine() -> String {
    unsafe {
        let mut u: libc::utsname = std::mem::zeroed();
        if libc::uname(&mut u) != 0 {
            return String::new();
        }
        let m = u.machine;
        let bytes: Vec<u8> = m
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Full `uname(2)` release field (for tests/diagnostics).
pub fn uname_release() -> String {
    unsafe {
        let mut u: libc::utsname = std::mem::zeroed();
        if libc::uname(&mut u) != 0 {
            return String::new();
        }
        let r = u.release;
        let bytes: Vec<u8> = r
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// `list_arch_domains` — target_arch of each domain, one per line.
pub fn list_arch() -> String {
    arch_domains()
        .iter()
        .map(|d| format!("{}\n", d.1))
        .collect()
}

/// `get_arch_domain` — find domain by target_arch name.
pub fn get_arch(name: &str) -> Option<ArchDomain> {
    arch_domains().into_iter().find(|d| d.0 >= 0 && d.1 == name)
}

/// `show_personality` — decode a personality value like the reference.
pub fn show_personality(pers: u32) -> String {
    // exact match including option bits
    for &(v, n) in ALL_PERSONALITIES {
        if pers == v {
            return format!("{n}\n");
        }
    }
    let mut out = String::new();
    let options = pers & !PER_MASK;
    let ty = pers & PER_MASK;
    let mut matched = false;
    for &(v, n) in ALL_PERSONALITIES {
        if ty == v {
            out.push_str(n);
            matched = true;
            break;
        }
    }
    if !matched {
        out.push_str(&format!("0x{ty:02x}"));
    }
    if options != 0 {
        out.push_str(" (");
        let mut opts = options;
        for &(v, n) in ALL_OPTIONS {
            if opts & v != 0 {
                out.push_str(n);
                opts &= !v;
                if opts != 0 {
                    out.push(' ');
                }
            }
        }
        if opts != 0 {
            out.push_str(&format!("0x{opts:08x}"));
        }
        out.push(')');
    }
    out.push('\n');
    out
}

/// `personality(0xffffffff)` — query current personality.
pub fn current_personality() -> Result<u32, i32> {
    let r = unsafe { libc::syscall(libc::SYS_personality, 0xffffffffu64) };
    if r < 0 {
        Err(io_errno())
    } else {
        Ok(r as u32)
    }
}

/// `personality(pers)` — set personality; Err(errno) on failure.
pub fn set_personality(pers: u32) -> Result<(), i32> {
    let r = unsafe { libc::syscall(libc::SYS_personality, pers as u64) };
    if r < 0 {
        Err(io_errno())
    } else {
        Ok(())
    }
}

fn io_errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

/// `execvp` wrapper — Err(errno) on failure, never returns on success.
pub fn exec_command(args: &[String]) -> Result<std::convert::Infallible, i32> {
    use std::ffi::CString;
    let c_args: Vec<CString> = args
        .iter()
        .map(|s| CString::new(s.as_bytes()).unwrap_or_default())
        .collect();
    let mut argv: Vec<*const libc::c_char> = c_args.iter().map(|c| c.as_ptr()).collect();
    argv.push(std::ptr::null());
    let file = CString::new(args[0].as_bytes()).unwrap_or_default();
    unsafe {
        libc::execvp(file.as_ptr(), argv.as_ptr());
    }
    Err(io_errno())
}

/// `execl(path, arg0, NULL)` wrapper — used for the shell fallback.
pub fn exec_shell(path: &str, arg0: &str) -> Result<std::convert::Infallible, i32> {
    use std::ffi::CString;
    let p = CString::new(path).unwrap_or_default();
    let a = CString::new(arg0).unwrap_or_default();
    unsafe {
        libc::execl(p.as_ptr(), a.as_ptr(), std::ptr::null::<libc::c_char>());
    }
    Err(io_errno())
}

/// Bare strerror text.
pub fn errno_str(e: i32) -> String {
    if e == 0 {
        return String::new();
    }
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            return format!("Unknown error {e}");
        }
        std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

/// `verify_arch_domain` — after setting personality, confirm the
/// kernel reports the expected machine. Returns Err(wanted) on mismatch.
pub fn verify_arch_domain(
    doms: &[ArchDomain],
    target: &ArchDomain,
    wanted: &str,
) -> Result<(), String> {
    let machine = uname_machine();
    if Some(target.2) == Some(machine.as_str()) {
        return Ok(());
    }
    if target.2 == "i386" || target.2 == "arm" {
        for d in doms {
            if d.2 == target.2 && d.1 == machine {
                return Ok(());
            }
        }
    }
    Err(wanted.to_string())
}

/// `str2num_or_err(optarg, 16, ..., 0, INT_MAX)` — parse a base-16
/// integer with optional sign and `0x` prefix. Returns Err(errno-ish)
/// where 0 = generic parse error (errx, no suffix), ERANGE = range.
pub fn parse_show_personality(s: &str) -> Result<i32, i32> {
    // strtoll base 16: skip leading whitespace, optional sign,
    // optional 0x prefix (only when followed by a hex digit).
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        neg = b[i] == b'-';
        i += 1;
    }
    let hexstart = i;
    if i + 1 < b.len() && b[i] == b'0' && (b[i + 1] == b'x' || b[i + 1] == b'X') {
        // 0x consumed only if a hex digit follows
        if b.get(i + 2).is_some_and(|c| c.is_ascii_hexdigit()) {
            i += 2;
        }
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_hexdigit() {
        i += 1;
    }
    if i == ds {
        return Err(0); // no digits
    }
    if i != b.len() {
        // trailing junk: strtoll stops; ul_strtos64 requires full consume
        // trailing whitespace is allowed by strtoll? ul_strtos64 uses
        // strtoll and checks *endptr — trailing spaces fail. Match that.
        return Err(0);
    }
    let _ = hexstart;
    let digits = &s[ds..i];
    // accumulate as i64 with overflow → ERANGE like strtoll
    let mut v: i64 = 0;
    let mut overflow = false;
    for c in digits.bytes() {
        let d = (c as char).to_digit(16).unwrap() as i64;
        v = match v.checked_mul(16).and_then(|x| x.checked_add(d)) {
            Some(x) => x,
            None => {
                overflow = true;
                break;
            }
        };
    }
    if overflow {
        return Err(libc::ERANGE);
    }
    let num: i64 = if neg { -v } else { v };
    // up = INT_MAX; low = 0 is falsy → no lower bound
    if num > i32::MAX as i64 {
        return Err(libc::ERANGE);
    }
    Ok(num as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personalities_exact() {
        assert_eq!(show_personality(PER_LINUX), "PER_LINUX\n");
        assert_eq!(show_personality(PER_LINUX32), "PER_LINUX32\n");
        assert_eq!(show_personality(PER_SVR4), "PER_SVR4\n");
    }

    #[test]
    fn personality_with_options() {
        assert_eq!(
            show_personality(PER_LINUX | ADDR_NO_RANDOMIZE),
            "PER_LINUX (ADDR_NO_RANDOMIZE)\n"
        );
        assert_eq!(
            show_personality(ADDR_LIMIT_32BIT | UNAME26),
            "PER_LINUX (UNAME26 ADDR_LIMIT_32BIT)\n"
        );
        assert_eq!(show_personality(PER_LINUX_32BIT), "PER_LINUX_32BIT\n");
    }

    #[test]
    fn personality_unknown_type() {
        assert_eq!(show_personality(0xff), "0xff\n");
        assert_eq!(
            show_personality(0xff | ADDR_NO_RANDOMIZE),
            "0xff (ADDR_NO_RANDOMIZE)\n"
        );
    }

    #[test]
    fn personality_leftover_bits() {
        // high unknown bits print as 0x%08x after known option names
        let s = show_personality(0xffff_ffff);
        assert!(s.starts_with("0xff ("));
        assert!(s.contains("0x"));
        assert!(s.ends_with(")\n"));
    }

    #[test]
    fn parse_show_basic() {
        assert_eq!(parse_show_personality("40000"), Ok(0x40000));
        assert_eq!(parse_show_personality("0x40000"), Ok(0x40000));
        assert_eq!(parse_show_personality("+10"), Ok(0x10));
        assert_eq!(parse_show_personality("-1"), Ok(-1));
        assert_eq!(parse_show_personality(" 10"), Ok(0x10));
    }

    #[test]
    fn parse_show_errors() {
        assert_eq!(parse_show_personality(""), Err(0));
        assert_eq!(parse_show_personality("xyz"), Err(0));
        assert_eq!(parse_show_personality("PER_LINUX"), Err(0));
        assert_eq!(parse_show_personality("10 "), Err(0));
        assert_eq!(parse_show_personality("0x"), Err(0));
        assert_eq!(parse_show_personality("ffffffff"), Err(libc::ERANGE));
        assert_eq!(parse_show_personality("7fffffff"), Ok(i32::MAX));
        assert_eq!(parse_show_personality("80000000"), Err(libc::ERANGE));
    }

    #[test]
    fn arch_domains_nonempty() {
        let d = arch_domains();
        assert!(d.iter().any(|x| x.1 == "x86_64" || x.1 == "linux64"));
        assert!(d.iter().all(|x| x.0 >= 0));
    }

    #[test]
    fn get_arch_lookup() {
        assert!(get_arch("linux64").is_some());
        assert!(get_arch("bogus").is_none());
    }

    #[test]
    fn list_arch_lines() {
        let l = list_arch();
        assert!(l.lines().count() >= 8);
        assert!(l.contains("linux64"));
    }

    #[test]
    fn personality_roundtrip() {
        // query current personality (process starts at PER_LINUX)
        let cur = current_personality().unwrap();
        assert_eq!(cur, PER_LINUX);
        // set ADDR_NO_RANDOMIZE then restore
        set_personality(cur | ADDR_NO_RANDOMIZE).unwrap();
        assert_eq!(current_personality().unwrap(), cur | ADDR_NO_RANDOMIZE);
        set_personality(cur).unwrap();
        assert_eq!(current_personality().unwrap(), cur);
    }

    #[test]
    fn uname_machine_nonempty() {
        assert!(!uname_machine().is_empty());
    }
}
