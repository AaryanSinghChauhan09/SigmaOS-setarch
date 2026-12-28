// SPDX-License-Identifier: GPL-3.0-or-later
//! setarch — change the reported architecture and set personality flags.
//!
//! Faithful port of util-linux `setarch(8)`:
//! progname dispatch (symlink wrappers), pre-getopt arch extraction,
//! non-permuting `+` getopt_long with unique-prefix abbreviations,
//! personality(2) with double-call error detection, arch verification,
//! and the `/bin/sh -sh` fallback.

use sigmaos_setarch as sa;
use std::io::Write;

static PROG: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn prog_name() -> &'static str {
    PROG.get().map(|s| s.as_str()).unwrap_or("setarch")
}
const LONGOPTS: &[(&str, u8, bool)] = &[
    // (name, val, has_arg) — has_arg true only for --show (optional)
    ("help", b'h', false),
    ("version", b'V', false),
    ("verbose", b'v', false),
    ("addr-no-randomize", b'R', false),
    ("fdpic-functrs", b'F', false),
    ("mmap-page-zero", b'Z', false),
    ("addr-compat-layout", b'L', false),
    ("read-implies-exec", b'X', false),
    ("32bit", b'B', false),
    ("short-inode", b'I', false),
    ("whole-seconds", b'S', false),
    ("sticky-timeouts", b'T', false),
    ("3gb", b'3', false),
    ("4gb", 0, false),       // OPT_4GB — ignored
    ("uname-2.6", 0, false), // OPT_UNAME26
    ("list", 0, false),      // OPT_LIST
    ("show", 0, true),       // OPT_SHOW, optional_argument
];
const OPT_4GB: u8 = 1;
const OPT_UNAME26: u8 = 2;
const OPT_LIST: u8 = 3;
const OPT_SHOW: u8 = 4;

fn out(s: &str) {
    let mut so = std::io::stdout().lock();
    let _ = so.write_all(s.as_bytes());
    let _ = so.flush();
}

fn err_msg(s: &str) {
    let mut se = std::io::stderr().lock();
    let _ = se.write_all(s.as_bytes());
    let _ = se.flush();
}

fn errx(code: i32, msg: &str) -> ! {
    let p = prog_name();
    err_msg(&format!("{p}: {msg}\n"));
    std::process::exit(code);
}

fn warnx(msg: &str) {
    let p = prog_name();
    err_msg(&format!("{p}: {msg}\n"));
}

fn tryhelp(code: i32) -> ! {
    let p = prog_name();
    err_msg(&format!("Try '{p} --help' for more information.\n"));
    std::process::exit(code);
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

fn usage(prog: &str, archwrapper: bool) {
    let mut u = String::new();
    u.push_str("\nUsage:\n");
    if !archwrapper {
        u.push_str(&format!(
            " {prog} [<arch>] [options] [<program> [<argument>...]]\n"
        ));
    } else {
        u.push_str(&format!(" {prog} [options] [<program> [<argument>...]]\n"));
    }
    u.push_str("\nChange the reported architecture and set personality flags.\n\nOptions:\n");
    u.push_str(" -B, --32bit              turns on ADDR_LIMIT_32BIT\n");
    u.push_str(" -F, --fdpic-funcptrs     makes function pointers point to descriptors\n");
    u.push_str(" -I, --short-inode        turns on SHORT_INODE\n");
    u.push_str(" -L, --addr-compat-layout changes the way virtual memory is allocated\n");
    u.push_str(" -R, --addr-no-randomize  disables randomization of the virtual address space\n");
    u.push_str(" -S, --whole-seconds      turns on WHOLE_SECONDS\n");
    u.push_str(" -T, --sticky-timeouts    turns on STICKY_TIMEOUTS\n");
    u.push_str(" -X, --read-implies-exec  turns on READ_IMPLIES_EXEC\n");
    u.push_str(" -Z, --mmap-page-zero     turns on MMAP_PAGE_ZERO\n");
    u.push_str(" -3, --3gb                limits the used address space to a maximum of 3 GB\n");
    u.push_str("     --4gb                ignored (for backward compatibility only)\n");
    u.push_str("     --uname-2.6          turns on UNAME26\n");
    u.push_str(" -v, --verbose            say what options are being switched on\n");
    if !archwrapper {
        u.push_str("     --list               list settable architectures, and exit\n");
        u.push_str("     --show[=personality] show current or specific personality and exit\n");
    }
    u.push_str("\n -h, --help               display this help\n");
    u.push_str(" -V, --version            display version\n\n");
    u.push_str("For more details see setarch(8).\n");
    out(&u);
    std::process::exit(0);
}

fn version(prog: &str) {
    out(&format!("{prog} from util-linux 2.41.3\n"));
    std::process::exit(0);
}

struct Parsed {
    arch: Option<String>,
    options: u32,
    verbose: bool,
    operands: Vec<String>,
    shell: Option<(String, String)>, // (path, argv0)
}

fn flag_bit(val: u8) -> Option<u32> {
    Some(match val {
        b'R' => sa::ADDR_NO_RANDOMIZE,
        b'F' => sa::FDPIC_FUNCPTRS,
        b'Z' => sa::MMAP_PAGE_ZERO,
        b'L' => sa::ADDR_COMPAT_LAYOUT,
        b'X' => sa::READ_IMPLIES_EXEC,
        b'B' => sa::ADDR_LIMIT_32BIT,
        b'I' => sa::SHORT_INODE,
        b'S' => sa::WHOLE_SECONDS,
        b'T' => sa::STICKY_TIMEOUTS,
        b'3' => sa::ADDR_LIMIT_3GB,
        _ => return None,
    })
}

fn flag_print(val: u8) -> &'static str {
    match val {
        b'R' => "ADDR_NO_RANDOMIZE",
        b'F' => "FDPIC_FUNCPTRS",
        b'Z' => "MMAP_PAGE_ZERO",
        b'L' => "ADDR_COMPAT_LAYOUT",
        b'X' => "READ_IMPLIES_EXEC",
        b'B' => "ADDR_LIMIT_32BIT",
        b'I' => "SHORT_INODE",
        b'S' => "WHOLE_SECONDS",
        b'T' => "STICKY_TIMEOUTS",
        b'3' => "ADDR_LIMIT_3GB",
        _ => "",
    }
}

/// getopt_long error helpers (glibc-style messages on stderr).
fn opt_error_invalid_short(c: u8) -> ! {
    let p = prog_name();
    err_msg(&format!("{p}: invalid option -- '{}'\n", c as char));
    tryhelp(1);
}

fn opt_error_unrecognized(long: &str) -> ! {
    let p = prog_name();
    err_msg(&format!("{p}: unrecognized option '--{long}'\n"));
    tryhelp(1);
}

fn opt_error_ambiguous(long: &str, matches: &[&str]) -> ! {
    let p = prog_name();
    let mut m = format!("{p}: option '--{long}' is ambiguous; possibilities:");
    for name in matches {
        m.push_str(&format!(" '--{name}'"));
    }
    m.push('\n');
    err_msg(&m);
    tryhelp(1);
}

/// Match a `--name` (no '=') against longopts with unique-prefix rules.
/// Returns (index, attached_value).
fn match_long(raw: &str) -> Result<(usize, Option<String>), String> {
    let name = raw;
    // split on first '='
    let raw_name = name;
    let (n, val) = match name.find('=') {
        Some(i) => (&name[..i], Some(name[i + 1..].to_string())),
        None => (name, None),
    };
    // exact match wins
    for (i, (lname, _, _)) in LONGOPTS.iter().enumerate() {
        if *lname == n {
            return Ok((i, val));
        }
    }
    let matches: Vec<usize> = LONGOPTS
        .iter()
        .enumerate()
        .filter(|(_, (lname, _, _))| lname.starts_with(n))
        .map(|(i, _)| i)
        .collect();
    match matches.len() {
        0 => Err(format!("unrecognized\0{}", raw_name)),
        1 => Ok((matches[0], val)),
        _ => Err(format!(
            "ambiguous\0{}\0{}",
            raw_name,
            matches
                .iter()
                .map(|&i| LONGOPTS[i].0)
                .collect::<Vec<_>>()
                .join("\x01")
        )),
    }
}

fn parse_args(args: &[String], prog: &str, archwrapper: bool) -> Parsed {
    let mut arch: Option<String> = None;
    let mut args = args.to_vec();

    // progname dispatch: archwrapper → arch = invocation name
    if archwrapper {
        arch = Some(prog.to_string());
        if arch.as_deref() == Some("sparc32bash") {
            // C: goto set_arch — skips getopt entirely
            return Parsed {
                arch,
                options: 0,
                verbose: false,
                operands: Vec::new(),
                shell: Some(("/bin/bash".to_string(), String::new())),
            };
        }
    } else if args.len() > 1 && !args[1].starts_with('-') {
        arch = Some(args[1].clone());
        // argv[1] = argv[0]; argv++; argc--  → drop first real arg,
        // keep program name slot for getopt diagnostics
        args.remove(1);
    }
    // args[0] is program name; options start at args[1]

    let mut options: u32 = 0;
    let mut verbose = false;
    let mut i = 1usize;
    let mut operands_start = args.len();

    'outer: while i < args.len() {
        let a = &args[i];
        if !a.starts_with('-') || a == "-" {
            operands_start = i;
            break 'outer;
        }
        if a == "--" {
            operands_start = i + 1;
            break 'outer;
        }
        if let Some(long) = a.strip_prefix("--") {
            match match_long(long) {
                Err(e) => {
                    let mut it = e.split('\0');
                    match it.next() {
                        Some("unrecognized") => opt_error_unrecognized(it.next().unwrap_or("")),
                        Some("ambiguous") => {
                            let n = it.next().unwrap_or("");
                            let names: Vec<&str> = it
                                .next()
                                .unwrap_or("")
                                .split('\x01')
                                .filter(|s| !s.is_empty())
                                .collect();
                            opt_error_ambiguous(n, &names);
                        }
                        _ => unreachable!(),
                    }
                }
                Ok((idx, val)) => {
                    let (lname, lval, has_arg) = LONGOPTS[idx];
                    if val.is_some() && !has_arg {
                        let p = prog_name();
                        err_msg(&format!(
                            "{p}: option '--{lname}' doesn't allow an argument\n"
                        ));
                        tryhelp(1);
                    }
                    let code: u8 = if lval != 0 {
                        lval
                    } else {
                        match lname {
                            "4gb" => OPT_4GB,
                            "uname-2.6" => OPT_UNAME26,
                            "list" => OPT_LIST,
                            "show" => OPT_SHOW,
                            _ => 0,
                        }
                    };
                    // optional arg only via '='; a separate next arg is NOT consumed
                    let optarg: Option<String> = if has_arg { val } else { None };
                    match code {
                        b'h' => usage(prog, archwrapper),
                        b'V' => version(prog),
                        b'v' => verbose = true,
                        OPT_4GB => {}
                        OPT_UNAME26 => {
                            options |= sa::UNAME26;
                            if verbose {
                                out("Switching on UNAME26.\n");
                            }
                        }
                        OPT_LIST => {
                            if !archwrapper {
                                out(&sa::list_arch());
                                std::process::exit(0);
                            }
                            warnx("unrecognized option '--list'");
                            tryhelp(1);
                        }
                        OPT_SHOW => {
                            if !archwrapper {
                                match optarg.as_deref() {
                                    None | Some("current") => match sa::current_personality() {
                                        Ok(p) => out(&sa::show_personality(p)),
                                        Err(_) => errx(1, "Can not get current kernel personality"),
                                    },
                                    Some(s) => match sa::parse_show_personality(s) {
                                        Ok(v) => out(&sa::show_personality(v as u32)),
                                        Err(e) if e == libc::ERANGE => {
                                            let p = prog_name();
                                            err_msg(&format!(
                                                "{p}: could not parse personality: '{s}': Numerical result out of range\n"
                                            ));
                                            std::process::exit(1);
                                        }
                                        Err(_) => {
                                            errx(1, &format!("could not parse personality: '{s}'"))
                                        }
                                    },
                                }
                                std::process::exit(0);
                            }
                            warnx("unrecognized option '--show'");
                            tryhelp(1);
                        }
                        _ => {
                            if let Some(bit) = flag_bit(code) {
                                options |= bit;
                                if verbose {
                                    out(&format!("Switching on {}.\n", flag_print(code)));
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // short option cluster; '+' getopt: process chars left to right
            let chars: Vec<char> = a[1..].chars().collect();
            let mut j = 0;
            while j < chars.len() {
                let c = chars[j] as u8;
                match c {
                    b'h' => usage(prog, archwrapper),
                    b'V' => version(prog),
                    b'v' => verbose = true,
                    b'R' | b'F' | b'Z' | b'L' | b'X' | b'B' | b'I' | b'S' | b'T' | b'3' => {
                        options |= flag_bit(c).unwrap();
                        if verbose {
                            out(&format!("Switching on {}.\n", flag_print(c)));
                        }
                    }
                    _ => opt_error_invalid_short(c),
                }
                j += 1;
            }
        }
        i += 1;
    }
    if operands_start == args.len() && i >= args.len() {
        // loop ended by exhaustion → no operands
    }
    let operands: Vec<String> = if operands_start < args.len() {
        args[operands_start..].to_vec()
    } else {
        Vec::new()
    };

    Parsed {
        arch,
        options,
        verbose,
        operands,
        shell: None,
    }
}

fn errexec(prog: &str, file: &str, e: i32) -> ! {
    let rc = if e == libc::ENOENT { 127 } else { 126 };
    err_msg(&format!(
        "{prog}: failed to execute {file}: {}\n",
        sa::errno_str(e)
    ));
    std::process::exit(rc);
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if argv.is_empty() {
        warnx("Not enough arguments");
        tryhelp(1);
    }
    let raw = basename(&argv[0]).to_string();
    // sigmaos-setarch presents as setarch; any other name → archwrapper
    let (prog, archwrapper) = if raw == "sigmaos-setarch" || raw == "setarch" {
        ("setarch".to_string(), false)
    } else {
        (raw.clone(), true)
    };
    let _ = PROG.set(prog.clone());

    // argc<1 check is implicit; parse args (argv[0] = program name)
    let mut p = parse_args(&argv, &prog, archwrapper);

    if p.arch.is_none() && p.options == 0 {
        errx(1, "no architecture argument or personality flags specified");
    }

    // resolve arch domain
    let mut pers_value: u32 = 0;
    let mut doms: Vec<sa::ArchDomain> = Vec::new();
    let mut target: Option<sa::ArchDomain> = None;
    if let Some(ref arch) = p.arch {
        doms = sa::arch_domains();
        match sa::get_arch(arch) {
            Some(d) => {
                pers_value = d.0 as u32;
                target = Some(d);
            }
            None => errx(1, &format!("{arch}: Unrecognized architecture")),
        }
    }
    pers_value |= p.options;

    // personality(2), twice on failure (kernel may not report errors)
    if sa::set_personality(pers_value).is_err() && sa::set_personality(pers_value).is_err() {
        let who = p.arch.clone().unwrap_or_else(|| "(null)".to_string());
        err_msg(&format!(
            "{prog}: failed to set personality to {who}: {}\n",
            sa::errno_str(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
        ));
        std::process::exit(1);
    }

    // verify reported machine matches the requested domain
    if let (Some(ref arch), Some(ref t)) = (&p.arch, &target) {
        if let Err(wanted) = sa::verify_arch_domain(&doms, t, arch) {
            errx(1, &format!("Kernel cannot set architecture to {wanted}"));
        }
    }

    // shell fallback
    if p.operands.is_empty() && p.shell.is_none() {
        p.shell = Some(("/bin/sh".to_string(), "-sh".to_string()));
    }

    if p.verbose {
        let cmd = p
            .shell
            .as_ref()
            .map(|(path, _)| path.clone())
            .unwrap_or_else(|| p.operands[0].clone());
        out(&format!("Execute command `{cmd}'.\n"));
    }

    if let Some((path, arg0)) = p.shell {
        match sa::exec_shell(&path, &arg0) {
            Ok(_) => unreachable!(),
            Err(e) => errexec(&prog, &path, e),
        }
    }

    match sa::exec_command(&p.operands) {
        Ok(_) => unreachable!(),
        Err(e) => errexec(&prog, &p.operands[0], e),
    }
}
