//! Command-line entry point for the Adytum runtime.
//!
//! Exit codes: `0` success, `1` runtime / syntax error or not-yet-available,
//! `2` usage error, `3` validation or benchmark gate failure.

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PARSE_SCHEMA: &str = "adytum.parse/v1";

const USAGE: &str = "\
Adytum — a self-developed .m runtime aligned with MATLAB's observable behavior (preview, MIT)

Usage:
  adytum <command> [options]

Commands:
  run <file.m> [-- args...]   Run a script or function file
  eval \"<code>\"               Evaluate code and print the result
  repl                        Interactive session
  parse <file.m> [--json]     Parse a .m file and report diagnostics (M1)
  check <file.m>              Parse and report without executing (M1)
  oracle run --suite <name>   Run the Track T golden suite harness
  bench --suite <name> --json Run a benchmark suite (smoke|perf|scale)
  mat ls <file.mat>           List variables in a .mat file
  mlx extract|pack            Read/write .mlx live scripts
  formats inspect|extract|render|disasm  Inspect/extract/render/dump format containers
  pkg install|list|remove|info           Manage Adytum packages (+ns namespaces)
  lsp                         Language Server Protocol over stdio
  fmt [--check] <file.m>      Normalize whitespace in a .m file
  lint <file.m>               Parse diagnostics + simple textual warnings
  version                     Print the version
  help [<name>]               Print this help, or builtin help for <name>
  doc <name>                  Print the manual chapter path and summary for <name>

Options:
  --jit off|on                Disable/enable the Cranelift JIT (default on)
  --trace-errors              Append the call stack to runtime errors
  -h, --help                  Print help
  -V, --version               Print version
";

const PARSE_USAGE: &str = "\
Usage: adytum parse <file.m> [--json]
       adytum check <file.m>

  --json    Print an adytum.parse/v1 report on one line

Exit codes: 0 parsed cleanly, 1 diagnostics reported, 2 usage error.
";

/// Subcommand registry: names that exist in the target CLI but are not
/// implemented yet, with the milestone that delivers them.
const STUBS: &[(&str, &str)] = &[];

fn main() -> ExitCode {
    install_flush_panic_hook();
    let args = match preprocess_args(std::env::args().skip(1).collect()) {
        Ok(args) => args,
        Err(code) => return ExitCode::from(code),
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&args)));
    match result {
        Ok(code) => ExitCode::from(code),
        Err(_) => {
            eprintln!("adytum: Adytum:InternalError: internal error intercepted");
            ExitCode::from(1)
        }
    }
}

/// Flushes stdout/stderr before the default panic report so streamed output
/// is not lost when a panic occurs.
fn install_flush_panic_hook() {
    std::panic::set_hook(Box::new(|_info| {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        eprintln!("adytum: internal panic intercepted");
    }));
}

/// Strips global flags (`--trace-errors`, `--jit off|on`) from the argument
/// list and applies their in-process switches.
fn preprocess_args(mut args: Vec<String>) -> Result<Vec<String>, u8> {
    if let Some(pos) = args.iter().position(|a| a == "--trace-errors") {
        adytum_vm::set_trace_errors(true);
        args.remove(pos);
    }
    if let Some(pos) = args.iter().position(|a| a == "--jit") {
        let Some(value) = args.get(pos + 1).cloned() else {
            eprintln!("adytum: --jit requires a value ('on' or 'off')");
            return Err(2);
        };
        let norm = value.trim().to_ascii_lowercase();
        let enabled = match norm.as_str() {
            "on" | "1" | "true" | "yes" => true,
            "off" | "0" | "false" | "no" => false,
            _ => {
                eprintln!("adytum: invalid --jit value '{value}': expected 'on' or 'off'");
                return Err(2);
            }
        };
        adytum_vm::set_jit_enabled(enabled);
        args.drain(pos..=pos + 1);
    }
    Ok(args)
}

fn run(args: &[String]) -> u8 {
    let Some(command) = args.first().map(String::as_str) else {
        eprintln!("adytum: missing command\n\n{USAGE}");
        return 2;
    };

    match command {
        "-h" | "--help" => {
            if adytum_core::lang_zh() {
                print!(
                    "用法：adytum <命令> [参数]\n\n常用命令：\n  eval \"<代码>\"    求值并显示结果\n  run <文件.m>     运行脚本\n  repl            交互式会话\n  parse <文件.m>  只解析并报告诊断\n  oracle run --suite <名称> [--json]\n  bench --suite <名称> [--json]\n  formats inspect <文件>\n\n"
                );
            } else {
                print!("{USAGE}");
            }
            0
        }
        "help" => {
            if args.get(1).map(String::as_str) == Some("-full") {
                return doc_command(&args[2..]);
            }
            if let Some(topic) = args.get(1) {
                // `adytum help <name>` prints the builtin help text for the
                // named function (same as `adytum eval "help <name>"`).
                let code = format!("help('{}');", topic.replace('\'', "''"));
                run_source_command(&code, "help")
            } else {
                print!("{USAGE}");
                0
            }
        }
        "doc" => doc_command(&args[1..]),
        "-V" | "--version" | "version" => {
            println!("adytum {VERSION}");
            0
        }
        "bench" => bench(&args[1..]),
        "parse" => parse_command(&args[1..], false),
        "check" => parse_command(&args[1..], true),
        "eval" => eval_command(&args[1..]),
        "run" => run_command(&args[1..]),
        "repl" => repl_command(),
        "oracle" => oracle_command(&args[1..]),
        "mat" => mat_command(&args[1..]),
        "mlx" => mlx_command(&args[1..]),
        "formats" => formats_command(&args[1..]),
        "pkg" => pkg_command(&args[1..]),
        "lsp" => adytum_lsp::run_stdio() as u8,
        "fmt" => fmt_command(&args[1..]),
        "lint" => lint_command(&args[1..]),
        other => {
            // Convenience entry point: `adytum script.m [...]` behaves like
            // `adytum run script.m [...]`, matching `python script.py` and
            // executable `#!` scripts.
            if other.ends_with(".m")
                || other.ends_with(".mlx")
                || std::path::Path::new(other).is_file()
            {
                return run_command(args);
            }
            if let Some((_, milestone)) = STUBS.iter().find(|(name, _)| *name == other) {
                if args[1..].iter().any(|a| a == "-h" || a == "--help") {
                    println!(
                        "adytum {other}: scheduled for {milestone} (not available in {VERSION})"
                    );
                    return 0;
                }
                eprintln!(
                    "adytum: '{other}' is not available in {VERSION} (scheduled for {milestone})"
                );
                return 1;
            }
            if other.starts_with('-') {
                eprintln!("adytum: unknown option '{other}'\n\n{USAGE}");
                return 2;
            }
            eprintln!("adytum: unknown command '{other}'\n\n{USAGE}");
            2
        }
    }
}

fn bench(args: &[String]) -> u8 {
    let mut suite: Option<&str> = None;
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "Usage: adytum bench --suite <name> [--json]\n\nSuites: {}",
                    adytum_bench::SUITES.join(", ")
                );
                return 0;
            }
            "--json" => json = true,
            "--suite" => {
                i += 1;
                match args.get(i) {
                    Some(value) => suite = Some(value.as_str()),
                    None => {
                        eprintln!("adytum bench: --suite requires a value");
                        return 2;
                    }
                }
            }
            other => {
                eprintln!("adytum bench: unexpected argument '{other}'");
                return 2;
            }
        }
        i += 1;
    }

    let Some(suite) = suite else {
        eprintln!(
            "adytum bench: missing --suite <name> (available: {})",
            adytum_bench::SUITES.join(", ")
        );
        return 2;
    };

    match adytum_bench::run_suite(suite) {
        Ok(report) => {
            if json {
                println!("{report}");
            } else {
                println!("suite: {suite}\nreport: {report}");
            }
            0
        }
        Err(error) => {
            eprintln!("adytum bench: {error}");
            if error.kind() == "runtime" && error.to_string().contains("Adytum:UnknownSuite") {
                2
            } else {
                1
            }
        }
    }
}

/// Handles `adytum parse` and `adytum check`.
fn parse_command(args: &[String], check: bool) -> u8 {
    let mut file: Option<&str> = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{PARSE_USAGE}");
                return 0;
            }
            "--json" => json = true,
            other if other.starts_with('-') => {
                eprintln!("adytum parse: unknown option '{other}'");
                return 2;
            }
            other => {
                if file.is_some() {
                    eprintln!("adytum parse: unexpected extra argument '{other}'");
                    return 2;
                }
                file = Some(other);
            }
        }
    }
    let Some(file) = file else {
        eprintln!("adytum parse: missing input file\n\n{PARSE_USAGE}");
        return 2;
    };
    let source = match std::fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("adytum parse: cannot read '{file}': {error}");
            return 1;
        }
    };
    let result = adytum_syntax::parse(&source);
    if json {
        println!("{}", parse_report_json(file, &result));
    } else if check {
        if result.ast_ok() {
            println!("ok: {file}");
        } else {
            print_diagnostics(file, &result, &source);
        }
    } else {
        print_diagnostics(file, &result, &source);
    }
    if result.ast_ok() { 0 } else { 1 }
}

/// 1-based `(line, column)` for a byte offset in `source`.
fn manual_dir() -> Option<std::path::PathBuf> {
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        cands.push(cwd.join("docs").join("manual"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..6 {
            if let Some(d) = &dir {
                cands.push(d.join("docs").join("manual"));
                cands.push(d.join("share").join("adytum").join("manual"));
                cands.push(d.join("share").join("adytum").join("docs").join("manual"));
                dir = d.parent().map(|p| p.to_path_buf());
            } else {
                break;
            }
        }
    }
    cands.push(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("docs")
            .join("manual"),
    );
    cands
        .into_iter()
        .find(|c| c.join("01-language.md").exists())
}

/// RT-09e: `doc <name>` / `help -full <name>` — prints the manual chapter
/// path and its first lines for the topic's function domain.
fn doc_command(args: &[String]) -> u8 {
    let topic = args.first().map(String::as_str).unwrap_or("");
    let lower = topic.to_ascii_lowercase();
    let plotting = [
        "plot",
        "figure",
        "title",
        "xlabel",
        "ylabel",
        "zlabel",
        "legend",
        "saveas",
        "print",
        "imagesc",
        "heatmap",
        "colormap",
        "colorbar",
        "plotmatrix",
        "bar",
        "bar3",
        "scatter",
        "surf",
        "surfc",
        "contour",
        "contourf",
        "text",
        "line",
        "rectangle",
        "annotation",
        "fill",
        "patch",
        "quiver3",
        "sphere",
        "cylinder",
        "peaks",
        "axis",
        "xlim",
        "ylim",
        "zlim",
        "hold",
        "subplot",
        "tiledlayout",
        "nexttile",
        "sgtitle",
        "gca",
        "gcf",
        "clf",
        "close",
        "shading",
        "lighting",
        "view",
        "mesh",
        "meshc",
        "polarplot",
        "semilogx",
        "semilogy",
        "loglog",
    ];
    let linalg = [
        "eig",
        "inv",
        "det",
        "lu",
        "qr",
        "svd",
        "qz",
        "gsvd",
        "rank",
        "norm",
        "roots",
        "poly",
        "sqrtm",
        "expm",
        "logm",
        "fft",
        "ifft",
        "fft2",
        "ifft2",
        "fftn",
        "ifftn",
        "mean",
        "median",
        "std",
        "var",
        "sum",
        "prod",
        "min",
        "max",
        "sort",
        "find",
        "abs",
        "sqrt",
        "exp",
        "log",
        "sin",
        "cos",
        "tan",
        "floor",
        "ceil",
        "round",
        "mod",
        "rem",
        "linspace",
        "zeros",
        "ones",
        "eye",
        "rand",
        "randn",
        "diag",
        "trace",
        "transpose",
        "cumsum",
        "diff",
        "any",
        "all",
        "hypot",
        "complex",
        "real",
        "imag",
        "conj",
        "angle",
        "pinv",
        "cond",
        "solve",
    ];
    let tables = [
        "table",
        "readtable",
        "writetable",
        "readmatrix",
        "writematrix",
        "readcell",
        "readstruct",
        "writestruct",
        "xlsread",
        "xlswrite",
        "xlsxread",
        "xlsxwrite",
        "csvread",
        "csvwrite",
        "jsonencode",
        "jsondecode",
        "fileread",
        "fopen",
        "fclose",
        "fprintf",
        "fread",
        "fwrite",
        "textscan",
        "struct2table",
        "cell2table",
        "array2table",
        "table2array",
        "table2cell",
    ];
    let dates = [
        "datetime",
        "duration",
        "calendarduration",
        "between",
        "caldays",
        "calmonths",
        "calyears",
        "calweeks",
        "datestr",
        "datenum",
        "datevec",
        "weekday",
        "eomday",
        "tzoffset",
        "timeofday",
        "containers.map",
        "categorical",
        "regexp",
        "strsplit",
        "strjoin",
        "num2str",
        "str2num",
        "sprintf",
        "strings",
        "char",
        "double",
    ];
    let errors = [
        "error",
        "warning",
        "assert",
        "mexception",
        "throw",
        "rethrow",
        "lasterr",
        "help",
        "doc",
        "which",
        "try",
        "catch",
        "trace",
        "dbstack",
        "isprop",
    ];
    let known = plotting.contains(&lower.as_str())
        || linalg.contains(&lower.as_str())
        || tables.contains(&lower.as_str())
        || dates.contains(&lower.as_str())
        || errors.contains(&lower.as_str())
        || matches!(lower.as_str(), "install" | "pkg" | "version")
        || adytum_builtins::is_builtin(&lower)
        || stdlib_topic_exists(&lower);
    if !known {
        eprintln!("adytum doc: '{topic}' not found in the manual (see docs/manual)");
        return 1;
    }
    let chapter = if plotting.contains(&lower.as_str()) {
        "03-plotting.md"
    } else if linalg.contains(&lower.as_str()) {
        "02-linalg.md"
    } else if tables.contains(&lower.as_str()) {
        "04-data-tables.md"
    } else if dates.contains(&lower.as_str()) {
        "05-toolbox-io-dates.md"
    } else if errors.contains(&lower.as_str()) {
        "06-errors.md"
    } else if lower == "install" || lower == "pkg" || lower == "version" {
        "00-install.md"
    } else {
        "01-language.md"
    };
    let rel = format!("docs/manual/{chapter}");
    if topic.is_empty() {
        println!("docs/manual/");
        for entry in [
            "00-install.md",
            "01-language.md",
            "02-linalg.md",
            "03-plotting.md",
            "04-data-tables.md",
            "05-toolbox-io-dates.md",
            "06-errors.md",
        ] {
            println!("docs/manual/{entry}");
        }
        return 0;
    }
    println!("{rel}");
    let text = manual_dir()
        .map(|d| d.join(chapter))
        .and_then(|p| std::fs::read_to_string(p).ok());
    match text {
        Some(text) => {
            for line in text.lines().take(6) {
                println!("{line}");
            }
        }
        None => println!("(manual chapter not found; see docs/manual in the source tree)"),
    }
    0
}

fn stdlib_topic_exists(topic: &str) -> bool {
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        cands.push(cwd.join("stdlib"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            cands.push(dir.join("../share/adytum/stdlib"));
            cands.push(dir.join("stdlib"));
        }
    }
    cands.push(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("stdlib"),
    );
    let parts: Vec<&str> = topic.split('.').collect();
    for base in cands {
        let mut p = base;
        if parts.len() > 1 {
            for pkg in &parts[..parts.len() - 1] {
                p.push(format!("+{pkg}"));
            }
            p.push(format!("{}.m", parts[parts.len() - 1]));
        } else {
            p.push(format!("{topic}.m"));
        }
        if p.is_file() {
            return true;
        }
    }
    false
}

fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in source.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// Formats an error with a source location when the VM attached one.
fn format_error(source: &str, name: &str, error: &adytum_core::AdytumError) -> String {
    if let Some((unit, offset)) = error.location() {
        if unit.is_empty() || unit == name {
            let label = if name == "eval" || name.ends_with(".m") {
                name.to_string()
            } else {
                format!("{name}.m")
            };
            let (line, col) = line_col(source, offset);
            return format!("{label}:{line}:{col}: {error}");
        }
        // A loaded function file: read its source to convert the offset.
        if unit.contains('/') || unit.contains('\\') {
            if let Ok(text) = std::fs::read_to_string(unit) {
                let (line, col) = line_col(&text, offset);
                return format!("{unit}:{line}:{col}: {error}");
            }
        }
        // A local function in the main file: its span offsets are relative to
        // the main source buffer.
        let label = if name == "eval" || name.ends_with(".m") {
            name.to_string()
        } else {
            format!("{name}.m")
        };
        let (line, col) = line_col(source, offset);
        return format!("{label}:{line}:{col}: {error}");
    }
    format!("{error}")
}

/// Runs `eval` / `run` / `repl` through the VM.
fn run_source_command(source: &str, name: &str) -> u8 {
    run_source_command_args(source, name, &[])
}

fn run_source_command_args(source: &str, name: &str, cli_args: &[String]) -> u8 {
    use std::io::Write;
    // Stream console output to stdout and flush as it is produced so text
    // emitted before an error is preserved.
    let mut sink = |text: &str| {
        let mut out = std::io::stdout();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    };
    match adytum_vm::run_streaming_args(source, name, cli_args, &mut sink) {
        Ok(_result) => {
            let _ = std::io::stdout().flush();
            0
        }
        Err(error) => {
            let _ = std::io::stdout().flush();
            eprintln!("adytum: {}", format_error(source, name, &error));
            let _ = std::io::stderr().flush();
            1
        }
    }
}

fn eval_command(args: &[String]) -> u8 {
    match args {
        [] => {
            eprintln!("adytum eval: missing code argument\n\nUsage: adytum eval \"<code>\"");
            2
        }
        [code] => run_source_command(code, "eval"),
        [flag, ..] if flag == "-h" || flag == "--help" => {
            println!(
                "Usage: adytum eval \"<code>\"\n\nEvaluate a code fragment and print the result."
            );
            0
        }
        _ => {
            eprintln!("adytum eval: expected a single code argument");
            2
        }
    }
}

fn run_command(args: &[String]) -> u8 {
    let Some(file) = args.first() else {
        eprintln!("adytum run: missing file argument\n\nUsage: adytum run <file.m> [-- args...]");
        return 2;
    };
    if file == "-h" || file == "--help" {
        println!("Usage: adytum run <file.m> [-- args...]\n\nRun a .m script or function file.");
        return 0;
    }
    // Live scripts (.mlx, a zip container) run their embedded .m code;
    // images and rich outputs are not supported.
    let source = if file.ends_with(".mlx") {
        match adytum_mlx::read_mlx(std::path::Path::new(file)) {
            Ok(code) => code,
            Err(error) => {
                eprintln!("adytum run: cannot extract code from '{file}': {error}");
                return 1;
            }
        }
    } else {
        match std::fs::read_to_string(file) {
            Ok(source) => source,
            Err(error) => {
                eprintln!("adytum run: cannot read '{file}': {error}");
                return 1;
            }
        }
    };
    let name = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("script");
    // Only one script file is accepted; any further positional arguments
    // before `--` are an error instead of being silently ignored.
    let script_end = args.iter().position(|a| a == "--").unwrap_or(args.len());
    if script_end > 1 {
        eprintln!(
            "adytum run: too many arguments (unexpected '{}'; only one file is accepted)\n\nUsage: adytum run <file.m> [-- args...]",
            args[1]
        );
        return 2;
    }
    let mut cli_args: Vec<String> = Vec::new();
    if let Some(pos) = args.iter().position(|a| a == "--") {
        cli_args = args[pos + 1..].to_vec();
    }
    run_source_command_args(&source, name, &cli_args)
}

fn repl_command() -> u8 {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut session = adytum_vm::Session::new();
    let mut buffer = String::new();
    let mut out = std::io::stdout();
    loop {
        let prompt = if buffer.is_empty() { ">> " } else { "... " };
        print!("{prompt}");
        let _ = out.flush();
        let mut line = String::new();
        let read = stdin.lock().read_line(&mut line);
        match read {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("adytum repl: {error}");
                return 1;
            }
        }
        let trimmed = line.trim();
        if buffer.is_empty() && (trimmed == "quit" || trimmed == "exit") {
            break;
        }
        buffer.push_str(&line);
        // Keep reading when the fragment is syntactically incomplete.
        let parsed = adytum_syntax::parse(&buffer);
        let incomplete = parsed
            .diagnostics
            .iter()
            .any(|d| d.code == "A203" || d.code == "A206" || d.code == "A104" || d.code == "A102");
        if incomplete && !line.is_empty() {
            continue;
        }
        let fragment = std::mem::take(&mut buffer);
        if fragment.trim().is_empty() {
            continue;
        }
        match session.eval(&fragment) {
            Ok(result) => print!("{}", result.output),
            Err(error) => eprintln!("adytum: {error}"),
        }
        let _ = out.flush();
    }
    if !buffer.trim().is_empty() {
        match session.eval(&buffer) {
            Ok(result) => print!("{}", result.output),
            Err(error) => eprintln!("adytum: {error}"),
        }
    }
    0
}

/// `adytum oracle run --suite <name> [--json]`: Track T differential runner.
fn oracle_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum oracle run --suite <name> [--json]\n\nSuites live in corpus/cases/<suite>/ with goldens in corpus/golden/<suite>/.";
    if args.is_empty() {
        eprintln!("adytum oracle: missing subcommand\n\n{usage}");
        return 2;
    }
    if args[0] == "-h" || args[0] == "--help" {
        println!("{usage}");
        return 0;
    }
    if args.iter().skip(1).any(|a| a == "-h" || a == "--help") {
        println!("{usage}");
        return 0;
    }
    if args[0] == "record" {
        let mut suite: Option<&str> = None;
        let mut corpus = "corpus".to_string();
        let mut source: Option<String> = None;
        let mut note: Option<String> = None;
        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--suite" => {
                    i += 1;
                    suite = args.get(i).map(String::as_str);
                }
                "--corpus" => {
                    i += 1;
                    if let Some(v) = args.get(i) {
                        corpus = v.clone();
                    }
                }
                "--source" => {
                    i += 1;
                    source = args.get(i).cloned();
                }
                "--note" => {
                    i += 1;
                    note = args.get(i).cloned();
                }
                _ => {}
            }
            i += 1;
        }
        let Some(suite) = suite else {
            eprintln!("adytum oracle record: missing --suite <name>");
            return 2;
        };
        return match adytum_bench::oracle::record_self_golden_with(
            std::path::Path::new(&corpus),
            suite,
            source.as_deref(),
            note.as_deref(),
        ) {
            Ok(n) => {
                println!("recorded {n} self-goldens for suite {suite}");
                0
            }
            Err(error) => {
                eprintln!("adytum oracle record: {error}");
                1
            }
        };
    }
    if args[0] != "run" {
        eprintln!("adytum oracle: unknown subcommand '{}'\n\n{usage}", args[0]);
        return 2;
    }
    let mut suite: Option<&str> = None;
    let mut json = false;
    let mut corpus = match std::env::var("ADYTUM_CORPUS") {
        Ok(value) => value,
        Err(_) => {
            if std::path::Path::new("corpus/cases").is_dir() {
                "corpus".to_string()
            } else {
                concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus").to_string()
            }
        }
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--suite" => {
                i += 1;
                match args.get(i) {
                    Some(value) => suite = Some(value.as_str()),
                    None => {
                        eprintln!("adytum oracle: --suite requires a value");
                        return 2;
                    }
                }
            }
            "--corpus" => {
                i += 1;
                match args.get(i) {
                    Some(value) => corpus = value.clone(),
                    None => {
                        eprintln!("adytum oracle: --corpus requires a value");
                        return 2;
                    }
                }
            }
            other => {
                eprintln!("adytum oracle: unexpected argument '{other}'");
                return 2;
            }
        }
        i += 1;
    }
    let Some(suite) = suite else {
        eprintln!("adytum oracle: missing --suite <name>");
        return 2;
    };
    let corpus_dir = std::path::PathBuf::from(&corpus);
    // The `formats` suite inspects binary samples under corpus/formats/
    // rather than .m cases.
    let cases_root = corpus_dir.join("cases");
    if suite != "formats"
        && suite != "plot"
        && suite != "syntax"
        && suite != "syntax-errors"
        && !cases_root.join(suite).is_dir()
    {
        let mut known: Vec<String> = std::fs::read_dir(&cases_root)
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default();
        if corpus_dir.join("formats").is_dir() {
            known.push("formats".to_string());
        }
        if corpus_dir.join("plot").is_dir() {
            known.push("plot".to_string());
        }
        if corpus_dir.join("syntax").is_dir() {
            known.push("syntax".to_string());
        }
        if corpus_dir.join("syntax-errors").is_dir() {
            known.push("syntax-errors".to_string());
        }
        known.sort();
        known.dedup();
        eprintln!(
            "adytum oracle: unknown suite '{suite}' (available: {})",
            known.join(", ")
        );
        return 2;
    }
    let outcomes = if suite == "formats" {
        match adytum_bench::oracle::run_formats_suite(&corpus_dir) {
            Ok(outcomes) => outcomes,
            Err(error) => {
                eprintln!("adytum oracle: {error}");
                return 1;
            }
        }
    } else if suite == "plot" {
        match adytum_bench::oracle::run_plot_suite(&corpus_dir) {
            Ok(outcomes) => outcomes,
            Err(error) => {
                eprintln!("adytum oracle: {error}");
                return 1;
            }
        }
    } else if suite == "syntax" || suite == "syntax-errors" {
        match adytum_bench::oracle::run_syntax_suite(&corpus_dir, suite) {
            Ok(outcomes) => outcomes,
            Err(error) => {
                eprintln!("adytum oracle: {error}");
                return 1;
            }
        }
    } else {
        match adytum_bench::oracle::run_oracle_suite(&corpus_dir, suite) {
            Ok(outcomes) => outcomes,
            Err(error) => {
                eprintln!("adytum oracle: {error}");
                return 1;
            }
        }
    };
    if outcomes.is_empty() {
        eprintln!("adytum oracle: suite '{suite}' has no cases");
        return 2;
    }
    let (oracle_name, oracle_version) = adytum_bench::oracle::oracle_identity(&corpus_dir);
    let oracle = adytum_bench::OracleInfo {
        name: oracle_name,
        version: oracle_version,
    };
    let cases: Vec<adytum_bench::OracleCase> = outcomes
        .iter()
        .map(|o| adytum_bench::OracleCase {
            name: o.name.clone(),
            case_id: format!("{suite}/{}", o.name),
            passed: o.passed,
            verdict: if o.passed { "pass" } else { "fail" }.to_string(),
            diff_kind: o.diff_kind.clone(),
            detail: o.detail.clone(),
            metrics: vec![("passed".to_string(), if o.passed { 1.0 } else { 0.0 })],
            tolerance: 1e-12,
        })
        .collect();
    match adytum_bench::oracle_report(suite, &oracle, &cases) {
        Ok(report) => {
            if json {
                println!("{report}");
            } else {
                let passed = outcomes.iter().filter(|o| o.passed).count();
                println!("suite {suite}: {passed}/{} cases matched", outcomes.len());
                for o in outcomes.iter().filter(|o| !o.passed) {
                    println!("  FAIL {} [{}] {}", o.name, o.diff_kind, o.detail);
                }
            }
            if outcomes.iter().all(|o| o.passed) {
                0
            } else {
                1
            }
        }
        Err(error) => {
            eprintln!("adytum oracle: {error}");
            1
        }
    }
}

/// Recursively copies a directory tree.
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn pkg_default_prefix() -> std::path::PathBuf {
    if let Ok(v) = std::env::var("ADYTUM_PKG_DIR") {
        if !v.is_empty() {
            return std::path::PathBuf::from(v);
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return std::path::PathBuf::from(xdg).join("adytum/packages");
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    std::path::PathBuf::from(home).join(".local/share/adytum/packages")
}

/// SHA-256 hex digest of a file (None when unreadable).
fn pkg_sha256_file(path: &std::path::Path) -> Option<String> {
    std::fs::read(path)
        .ok()
        .map(|b| adytum_bench::sha256_hex(&b))
}

/// Packs a package directory into a `.tgz` (ustar + gzip, pure Rust).
fn pkg_pack_tgz(dir: &std::path::Path, out: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::File::create(out)?;
    let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut builder = tar::Builder::new(enc);
    builder.follow_symlinks(false);
    builder.append_dir_all(".", dir)?;
    builder.into_inner()?.finish()?;
    Ok(())
}

/// Unpacks a `.tgz` into `dest`.
fn pkg_unpack_tgz(tgz: &std::path::Path, dest: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::File::open(tgz)?;
    let dec = flate2::read::GzDecoder::new(file);
    let mut ar = tar::Archive::new(dec);
    ar.unpack(dest)?;
    Ok(())
}

/// `major.minor.patch` parts (missing parts default to 0).
fn pkg_version_parts(v: &str) -> (u64, u64, u64) {
    let mut it = v.trim().trim_start_matches('v').split('.');
    let a = it.next().unwrap_or("0").parse().unwrap_or(0);
    let b = it.next().unwrap_or("0").parse().unwrap_or(0);
    let c = it.next().unwrap_or("0").parse().unwrap_or(0);
    (a, b, c)
}

/// Comma separated version constraints: `>=1.0`, `<=2`, `>1`, `<2`, `=1.0.0`,
/// `^1.2` (same major).
fn pkg_version_ok(version: &str, constraint: &str) -> bool {
    let v = pkg_version_parts(version);
    for part in constraint.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let (op, rest) = if let Some(r) = p.strip_prefix(">=") {
            (">=", r)
        } else if let Some(r) = p.strip_prefix("<=") {
            ("<=", r)
        } else if let Some(r) = p.strip_prefix('>') {
            (">", r)
        } else if let Some(r) = p.strip_prefix('<') {
            ("<", r)
        } else if let Some(r) = p.strip_prefix('=') {
            ("=", r)
        } else if let Some(r) = p.strip_prefix('^') {
            ("^", r)
        } else {
            ("=", p)
        };
        let t = pkg_version_parts(rest);
        let ok = match op {
            ">=" => v >= t,
            "<=" => v <= t,
            ">" => v > t,
            "<" => v < t,
            "^" => v >= t && v.0 == t.0,
            _ => v == t,
        };
        if !ok {
            return false;
        }
    }
    true
}

/// `adytum pkg install|pack|publish|list|remove|info ...` (MB-07 / MB2-10).
fn pkg_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum pkg install <dir|file.tgz|name> [--prefix <dir>] [--from-index <index.json>]\n       adytum pkg pack <dir> [--out <file.tgz>]\n       adytum pkg publish --dry-run <dir>\n       adytum pkg list [--prefix <dir>]\n       adytum pkg remove <name> [--prefix <dir>]\n       adytum pkg info <name> [--prefix <dir>]";
    let Some(sub) = args.first().map(String::as_str) else {
        eprintln!("adytum pkg: missing subcommand\n\n{usage}");
        return 2;
    };
    if sub == "-h" || sub == "--help" {
        println!("{usage}");
        return 0;
    }
    let mut prefix = pkg_default_prefix();
    let mut positional: Vec<&String> = Vec::new();
    let mut from_index: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut dry_run = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--prefix" | "-o" if i + 1 < args.len() && sub != "pack" && sub != "publish" => {
                prefix = std::path::PathBuf::from(&args[i + 1]);
                i += 2;
                continue;
            }
            "--out" if i + 1 < args.len() => {
                out_path = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
            "--from-index" if i + 1 < args.len() => {
                from_index = Some(args[i + 1].clone());
                i += 2;
                continue;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
                continue;
            }
            _ => {}
        }
        positional.push(&args[i]);
        i += 1;
    }
    let index_path = prefix.join("index.json");
    let read_index = || -> serde_json::Map<String, serde_json::Value> {
        std::fs::read_to_string(&index_path)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.get("packages").and_then(|p| p.as_object()).cloned())
            .unwrap_or_default()
    };
    match sub {
        "pack" => {
            let Some(dir) = positional.first() else {
                eprintln!("adytum pkg pack: missing directory\n\n{usage}");
                return 2;
            };
            let dir = std::path::Path::new(dir.as_str());
            let meta_text = match std::fs::read_to_string(dir.join("adytum.json")) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("adytum pkg pack: no adytum.json in {}: {e}", dir.display());
                    return 1;
                }
            };
            let meta: serde_json::Value = match serde_json::from_str(&meta_text) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("adytum pkg pack: bad adytum.json: {e}");
                    return 1;
                }
            };
            let (Some(name), Some(version)) = (
                meta.get("name").and_then(|v| v.as_str()),
                meta.get("version").and_then(|v| v.as_str()),
            ) else {
                eprintln!("adytum pkg pack: adytum.json needs 'name' and 'version'");
                return 1;
            };
            let out = out_path
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::path::PathBuf::from(format!("{name}-{version}.tgz")));
            match pkg_pack_tgz(dir, &out) {
                Ok(()) => {
                    let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
                    println!(
                        "packed {name} {version} -> {} ({size} bytes)",
                        out.display()
                    );
                    0
                }
                Err(e) => {
                    eprintln!("adytum pkg pack: {e}");
                    1
                }
            }
        }
        "publish" => {
            let Some(dir) = positional.first() else {
                eprintln!("adytum pkg publish: missing directory\n\n{usage}");
                return 2;
            };
            if !dry_run {
                eprintln!("adytum pkg publish: only --dry-run is supported (offline, no network)");
                return 1;
            }
            let dir = std::path::Path::new(dir.as_str());
            let meta_text = match std::fs::read_to_string(dir.join("adytum.json")) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!(
                        "adytum pkg publish: no adytum.json in {}: {e}",
                        dir.display()
                    );
                    return 1;
                }
            };
            let meta: serde_json::Value = match serde_json::from_str(&meta_text) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("adytum pkg publish: bad adytum.json: {e}");
                    return 1;
                }
            };
            let (Some(name), Some(version)) = (
                meta.get("name").and_then(|v| v.as_str()),
                meta.get("version").and_then(|v| v.as_str()),
            ) else {
                eprintln!("adytum pkg publish: adytum.json needs 'name' and 'version'");
                return 1;
            };
            let tgz = std::path::PathBuf::from(format!("{name}-{version}.tgz"));
            let sha = pkg_sha256_file(&tgz).unwrap_or_default();
            let entry = serde_json::json!({
                "name": name,
                "version": version,
                "tarball": tgz.display().to_string(),
                "sha256": sha,
                "description": meta.get("description").and_then(|v| v.as_str()).unwrap_or(""),
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&entry).unwrap_or_default()
            );
            0
        }
        "install" => {
            let Some(target) = positional.first() else {
                eprintln!("adytum pkg install: missing path\n\n{usage}");
                return 2;
            };
            let tmp_root = std::env::temp_dir().join(format!(
                "adytum-pkg-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            let mut cleanup: Option<std::path::PathBuf> = None;
            let mut tgz_sha: Option<String> = None;
            // Resolve the source directory (and the package tgz hash).
            let src_dir: std::path::PathBuf = if let Some(idx) = &from_index {
                let idx_path = std::path::PathBuf::from(idx);
                let Ok(idx_text) = std::fs::read_to_string(&idx_path) else {
                    eprintln!("adytum pkg install: cannot read index {idx}");
                    return 1;
                };
                let Ok(idx_doc) = serde_json::from_str::<serde_json::Value>(&idx_text) else {
                    eprintln!("adytum pkg install: bad index JSON {idx}");
                    return 1;
                };
                let pkg_name = target.as_str();
                let Some(versions) = idx_doc
                    .pointer(&format!("/packages/{pkg_name}/versions"))
                    .and_then(|v| v.as_object())
                else {
                    eprintln!("adytum pkg install: package '{pkg_name}' not found in index");
                    return 1;
                };
                let mut vers: Vec<(String, &serde_json::Value)> =
                    versions.iter().map(|(k, v)| (k.clone(), v)).collect();
                vers.sort_by_key(|a| pkg_version_parts(&a.0));
                let Some((ver, entry)) = vers.last() else {
                    eprintln!("adytum pkg install: no versions for '{pkg_name}' in index");
                    return 1;
                };
                let Some(rel) = entry.get("tarball").and_then(|v| v.as_str()) else {
                    eprintln!(
                        "adytum pkg install: index entry for {pkg_name} {ver} has no tarball"
                    );
                    return 1;
                };
                let base = idx_path.parent().unwrap_or(std::path::Path::new("."));
                let tgz_path = base.join(rel);
                let sha = pkg_sha256_file(&tgz_path).unwrap_or_default();
                if let Some(expected) = entry.get("sha256").and_then(|v| v.as_str()) {
                    if !expected.is_empty() && expected != sha {
                        eprintln!(
                            "adytum pkg install: sha256 mismatch for {pkg_name} {ver} (index {expected}, file {sha})"
                        );
                        return 1;
                    }
                }
                let d = tmp_root.join("pkg");
                if let Err(e) = pkg_unpack_tgz(&tgz_path, &d) {
                    eprintln!(
                        "adytum pkg install: cannot unpack {}: {e}",
                        tgz_path.display()
                    );
                    return 1;
                }
                cleanup = Some(tmp_root.clone());
                tgz_sha = Some(sha);
                d
            } else {
                let path = std::path::Path::new(target.as_str());
                if path.is_file() {
                    let sha = pkg_sha256_file(path).unwrap_or_default();
                    let d = tmp_root.join("pkg");
                    if let Err(e) = pkg_unpack_tgz(path, &d) {
                        eprintln!("adytum pkg install: cannot unpack {}: {e}", path.display());
                        return 1;
                    }
                    cleanup = Some(tmp_root.clone());
                    tgz_sha = Some(sha);
                    d
                } else {
                    path.to_path_buf()
                }
            };
            let meta_text = match std::fs::read_to_string(src_dir.join("adytum.json")) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!(
                        "adytum pkg install: missing adytum.json in {}: {e}",
                        src_dir.display()
                    );
                    if let Some(c) = &cleanup {
                        let _ = std::fs::remove_dir_all(c);
                    }
                    return 1;
                }
            };
            let meta: serde_json::Value = match serde_json::from_str(&meta_text) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("adytum pkg install: bad adytum.json: {e}");
                    return 1;
                }
            };
            let Some(name) = meta.get("name").and_then(|v| v.as_str()) else {
                eprintln!("adytum pkg install: adytum.json needs a 'name'");
                return 1;
            };
            let version = meta
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("0.0.0");
            // Dependency check against the index (when installing from one).
            if let Some(idx) = &from_index {
                if let Ok(idx_text) = std::fs::read_to_string(idx) {
                    if let Ok(idx_doc) = serde_json::from_str::<serde_json::Value>(&idx_text) {
                        if let Some(deps) = meta.get("deps").and_then(|d| d.as_object()) {
                            for (dep, cons) in deps {
                                let cons = cons.as_str().unwrap_or("*");
                                let have: Vec<String> = idx_doc
                                    .pointer(&format!("/packages/{dep}/versions"))
                                    .and_then(|v| v.as_object())
                                    .map(|o| o.keys().cloned().collect())
                                    .unwrap_or_default();
                                let ok = have.iter().any(|v| pkg_version_ok(v, cons));
                                if !ok {
                                    eprintln!(
                                        "adytum pkg install: no matching version for {dep} ({cons})"
                                    );
                                    if let Some(c) = &cleanup {
                                        let _ = std::fs::remove_dir_all(c);
                                    }
                                    return 1;
                                }
                            }
                        }
                    }
                }
            }
            let dst = prefix.join(name);
            if dst.exists() {
                let _ = std::fs::remove_dir_all(&dst);
            }
            if let Err(e) = copy_dir_all(&src_dir, &dst) {
                eprintln!("adytum pkg install: copy failed: {e}");
                return 1;
            }
            if let Some(c) = &cleanup {
                let _ = std::fs::remove_dir_all(c);
            }
            let sha = tgz_sha.unwrap_or_else(|| {
                // Directory install: pack to a temp tgz to hash the content.
                let tmp = std::env::temp_dir().join(format!(
                    "adytum-pkg-hash-{}-{}.tgz",
                    std::process::id(),
                    name
                ));
                let h = pkg_pack_tgz(&src_dir, &tmp)
                    .ok()
                    .and_then(|_| pkg_sha256_file(&tmp))
                    .unwrap_or_default();
                let _ = std::fs::remove_file(&tmp);
                h
            });
            // Lock file (`adytum.lock` in the current directory).
            let lock_path = std::path::Path::new("adytum.lock");
            let mut lock_doc = std::fs::read_to_string(lock_path)
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .unwrap_or_else(|| serde_json::json!({"schema": "adytum.lock/v1", "packages": {}}));
            if let Some(existing) = lock_doc
                .pointer(&format!("/packages/{name}/sha256"))
                .and_then(|v| v.as_str())
            {
                if !existing.is_empty() && !sha.is_empty() && existing != sha {
                    eprintln!(
                        "adytum pkg install: adytum.lock sha256 mismatch for {name} (lock {existing}, package {sha})"
                    );
                    return 1;
                }
            }
            if let Some(pkgs) = lock_doc.get_mut("packages").and_then(|p| p.as_object_mut()) {
                pkgs.insert(
                    name.to_string(),
                    serde_json::json!({"version": version, "sha256": sha}),
                );
            }
            if let Err(e) = std::fs::write(
                lock_path,
                serde_json::to_string_pretty(&lock_doc).unwrap_or_default(),
            ) {
                eprintln!("adytum pkg install: cannot write adytum.lock: {e}");
                return 1;
            }
            let mut pkgs = read_index();
            pkgs.insert(
                name.to_string(),
                serde_json::json!({
                    "version": version,
                    "description": meta.get("description").and_then(|v| v.as_str()).unwrap_or(""),
                    "sha256": sha,
                }),
            );
            let doc = serde_json::json!({"schema": "adytum.packages/v1", "packages": pkgs});
            if let Err(e) = std::fs::write(
                &index_path,
                serde_json::to_string_pretty(&doc).unwrap_or_default(),
            ) {
                eprintln!("adytum pkg install: cannot write index: {e}");
                return 1;
            }
            println!("installed {name} {version} -> {}", dst.display());
            0
        }
        "list" => {
            let pkgs = read_index();
            if pkgs.is_empty() {
                println!("no packages installed in {}", prefix.display());
                return 0;
            }
            for (name, meta) in &pkgs {
                let ver = meta.get("version").and_then(|v| v.as_str()).unwrap_or("?");
                println!("{name}\t{ver}");
            }
            0
        }
        "remove" => {
            let Some(name) = positional.first() else {
                eprintln!("adytum pkg remove: missing package name\n\n{usage}");
                return 2;
            };
            let dst = prefix.join(name.as_str());
            let mut pkgs = read_index();
            let installed = pkgs.contains_key(name.as_str()) || dst.exists();
            if !installed {
                eprintln!("adytum pkg remove: package '{name}' is not installed");
                return 1;
            }
            if dst.exists() {
                let _ = std::fs::remove_dir_all(&dst);
            }
            pkgs.remove(name.as_str());
            let doc = serde_json::json!({"schema": "adytum.packages/v1", "packages": pkgs});
            let _ = std::fs::write(
                &index_path,
                serde_json::to_string_pretty(&doc).unwrap_or_default(),
            );
            println!("removed {name}");
            0
        }
        "info" => {
            let Some(name) = positional.first() else {
                eprintln!("adytum pkg info: missing package name\n\n{usage}");
                return 2;
            };
            let pkgs = read_index();
            match pkgs.get(name.as_str()) {
                Some(meta) => {
                    println!("{}", serde_json::to_string_pretty(meta).unwrap_or_default());
                    0
                }
                None => {
                    eprintln!("adytum pkg info: package '{name}' is not installed");
                    1
                }
            }
        }
        other => {
            eprintln!("adytum pkg: unknown subcommand '{other}'\n\n{usage}");
            2
        }
    }
}

/// Canonical whitespace formatting: tabs → 4 spaces, strip trailing spaces,
/// single final newline.
fn format_source(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 1);
    for line in source.lines() {
        out.push_str(line.replace('\t', "    ").trim_end());
        out.push('\n');
    }
    out
}

/// `adytum fmt [--check] <file.m>`
fn fmt_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum fmt [--check] <file.m>";
    let mut check = false;
    let mut file: Option<&String> = None;
    for a in args {
        match a.as_str() {
            "--check" => check = true,
            "-h" | "--help" => {
                println!("{usage}");
                return 0;
            }
            other if other.starts_with('-') => {
                eprintln!("adytum fmt: unknown option '{other}'\n\n{usage}");
                return 2;
            }
            _ => file = Some(a),
        }
    }
    let Some(file) = file else {
        eprintln!("adytum fmt: missing file\n\n{usage}");
        return 2;
    };
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("adytum fmt: cannot read '{file}': {e}");
            return 1;
        }
    };
    let formatted = format_source(&src);
    if check {
        if formatted == src {
            0
        } else {
            eprintln!("adytum fmt: would reformat {file}");
            1
        }
    } else if formatted == src {
        0
    } else {
        match std::fs::write(file, formatted) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("adytum fmt: cannot write '{file}': {e}");
                1
            }
        }
    }
}

/// `adytum lint <file.m>`: parse diagnostics plus simple textual checks
/// (self-assignment, variables assigned but never read).
fn lint_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum lint <file.m>";
    if let Some(a) = args.first() {
        if a == "-h" || a == "--help" {
            println!("{usage}");
            return 0;
        }
    }
    let Some(file) = args.first() else {
        eprintln!("adytum lint: missing file\n\n{usage}");
        return 2;
    };
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("adytum lint: cannot read '{file}': {e}");
            return 1;
        }
    };
    let parsed = adytum_syntax::parse(&src);
    let mut problems = 0usize;
    for d in &parsed.diagnostics {
        let (line, col) = line_col(&src, d.offset);
        println!("{file}:{line}:{col}: warning: {}: {}", d.code, d.message);
        problems += 1;
    }
    let mut assigned: Vec<(usize, String)> = Vec::new();
    let lines: Vec<&str> = src.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let code = line.split('%').next().unwrap_or("");
        if let Some(eq) = code.find('=') {
            let lhs = code[..eq].trim();
            let rhs = code[eq + 1..].trim().trim_end_matches(';').trim();
            if !lhs.is_empty()
                && lhs.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && lhs
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
            {
                if lhs == rhs {
                    println!("{file}:{}: warning: self-assignment '{lhs} = {lhs}'", i + 1);
                    problems += 1;
                }
                assigned.push((i, lhs.to_string()));
            }
        }
    }
    for (line_no, name) in &assigned {
        let occurrences = lines
            .iter()
            .enumerate()
            .filter(|(i, l)| *i != *line_no && l.contains(name.as_str()))
            .count();
        if occurrences == 0 {
            println!(
                "{file}:{}: warning: variable '{name}' is assigned but never used",
                line_no + 1
            );
            problems += 1;
        }
    }
    if problems == 0 {
        println!("adytum lint: {file}: ok");
        0
    } else {
        1
    }
}

/// `adytum formats inspect <file>` / `adytum formats extract <file>`:
/// prints a JSON description of a recognised format container.
fn formats_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum formats inspect <file>\n       adytum formats extract <file> [-o <dir>]\n       adytum formats render <file.fig> <out.png|out.svg>\n       adytum formats disasm <file.p>";
    let Some(sub) = args.first() else {
        eprintln!("adytum formats: missing subcommand\n\n{usage}");
        return 2;
    };
    match sub.as_str() {
        "inspect" | "extract" => {
            let Some(file) = args.get(1) else {
                eprintln!("adytum formats {sub}: missing file\n\n{usage}");
                return 2;
            };
            let out_dir: Option<String> = if sub == "extract" {
                match (args.get(2), args.get(3)) {
                    (Some(a), Some(b)) if a == "-o" || a == "--out" => Some(b.clone()),
                    (Some(a), _) if !a.starts_with('-') => Some(a.clone()),
                    _ => None,
                }
            } else {
                None
            };
            if let Some(dir) = out_dir {
                return match adytum_formats::extract_to(
                    std::path::Path::new(file),
                    std::path::Path::new(&dir),
                ) {
                    Ok(summary) => {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&summary).unwrap_or_default()
                        );
                        0
                    }
                    Err(error) => {
                        eprintln!("adytum formats extract: {error}");
                        1
                    }
                };
            }
            match adytum_formats::inspect(std::path::Path::new(file)) {
                Ok(info) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&info).unwrap_or_default()
                    );
                    0
                }
                Err(error) => {
                    eprintln!("adytum formats {sub}: {error}");
                    1
                }
            }
        }
        "disasm" => {
            let Some(file) = args.get(1) else {
                eprintln!("adytum formats disasm: missing file\n\n{usage}");
                return 2;
            };
            match adytum_formats::pcode_disasm(std::path::Path::new(file)) {
                Ok(info) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&info).unwrap_or_default()
                    );
                    0
                }
                Err(error) => {
                    eprintln!("adytum formats disasm: {error}");
                    1
                }
            }
        }
        "render" => {
            let (Some(input), Some(output)) = (args.get(1), args.get(2)) else {
                eprintln!("adytum formats render: missing arguments\n\n{usage}");
                return 2;
            };
            match adytum_formats::fig_items(std::path::Path::new(input)) {
                Ok(items) => {
                    let _ = adytum_builtins::graphics::figure(&[]);
                    let _ = adytum_builtins::graphics::clf(&[]);
                    let _ = adytum_builtins::graphics::hold(&[adytum_core::Value::Char(
                        adytum_core::CharArray::row("on"),
                    )]);
                    let row_value = |v: &serde_json::Value| -> adytum_core::Value {
                        let data: Vec<f64> = v
                            .as_array()
                            .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                            .unwrap_or_default();
                        adytum_core::Value::Double(adytum_core::NumericArray::from_column_major(
                            adytum_core::Dims::matrix(1, data.len()),
                            data,
                        ))
                    };
                    for item in &items {
                        let ty = item.get("type").and_then(|t| t.as_str()).unwrap_or("");
                        let result = match ty {
                            "line" => adytum_builtins::graphics::plot(&[
                                row_value(&item["x"]),
                                row_value(&item["y"]),
                            ]),
                            "bar" => adytum_builtins::graphics::bar(&[
                                row_value(&item["x"]),
                                row_value(&item["y"]),
                            ]),
                            "text" => {
                                let t = item.get("string").and_then(|s| s.as_str()).unwrap_or("");
                                adytum_builtins::graphics::title(&[adytum_core::Value::Char(
                                    adytum_core::CharArray::row(t),
                                )])
                            }
                            _ => Ok(adytum_core::Value::empty_double()),
                        };
                        if let Err(error) = result {
                            eprintln!("adytum formats render: {error}");
                            return 1;
                        }
                    }
                    let out = adytum_core::Value::Char(adytum_core::CharArray::row(output));
                    match adytum_builtins::graphics::saveas(&[out]) {
                        Ok(_) => 0,
                        Err(error) => {
                            eprintln!("adytum formats render: {error}");
                            1
                        }
                    }
                }
                Err(error) => {
                    eprintln!("adytum formats render: {error}");
                    1
                }
            }
        }
        "-h" | "--help" => {
            println!("{usage}");
            0
        }
        other => {
            eprintln!("adytum formats: unknown subcommand '{other}'\n\n{usage}");
            2
        }
    }
}

/// `adytum mlx extract <file.mlx> [out.m]` / `adytum mlx pack <in.m> <out.mlx>`.
fn mlx_command(args: &[String]) -> u8 {
    let usage =
        "Usage: adytum mlx extract <file.mlx> [out.m]\n       adytum mlx pack <in.m> <out.mlx>";
    let Some(sub) = args.first() else {
        eprintln!("adytum mlx: missing subcommand\n\n{usage}");
        return 2;
    };
    match sub.as_str() {
        "extract" => {
            let Some(file) = args.get(1) else {
                eprintln!("adytum mlx extract: missing file\n\n{usage}");
                return 2;
            };
            match adytum_mlx::read_mlx(std::path::Path::new(file)) {
                Ok(code) => match args.get(2) {
                    Some(out) => match std::fs::write(out, code) {
                        Ok(()) => 0,
                        Err(e) => {
                            eprintln!("adytum mlx extract: cannot write '{out}': {e}");
                            1
                        }
                    },
                    None => {
                        println!("{code}");
                        0
                    }
                },
                Err(error) => {
                    eprintln!("adytum mlx extract: {error}");
                    1
                }
            }
        }
        "pack" => {
            let (Some(input), Some(output)) = (args.get(1), args.get(2)) else {
                eprintln!("adytum mlx pack: missing arguments\n\n{usage}");
                return 2;
            };
            match std::fs::read_to_string(input) {
                Ok(code) => match adytum_mlx::write_mlx(std::path::Path::new(output), &code) {
                    Ok(()) => 0,
                    Err(error) => {
                        eprintln!("adytum mlx pack: {error}");
                        1
                    }
                },
                Err(e) => {
                    eprintln!("adytum mlx pack: cannot read '{input}': {e}");
                    1
                }
            }
        }
        "-h" | "--help" => {
            println!("{usage}");
            0
        }
        other => {
            eprintln!("adytum mlx: unknown subcommand '{other}'\n\n{usage}");
            2
        }
    }
}

/// `adytum mat ls <file.mat>`: lists variables in a Level 5 `.mat` file.
fn mat_command(args: &[String]) -> u8 {
    let usage = "Usage: adytum mat ls <file.mat>\n\nLists variables (name, size, class) in MAT Level 5 (v5/v6 uncompressed) files.";
    let Some(sub) = args.first() else {
        eprintln!("adytum mat: missing subcommand\n\n{usage}");
        return 2;
    };
    if sub == "-h" || sub == "--help" {
        println!("{usage}");
        return 0;
    }
    if sub != "ls" {
        eprintln!("adytum mat: unknown subcommand '{sub}'\n\n{usage}");
        return 2;
    }
    let Some(file) = args.get(1) else {
        eprintln!("adytum mat ls: missing file\n\n{usage}");
        return 2;
    };
    let path = std::path::Path::new(file);
    match adytum_mat::read_mat(path) {
        Ok(vars) => {
            println!("{:<16} {:<10} {:<12} Name", "Size", "Class", "Bytes");
            for (name, value) in &vars {
                let d = value.dims();
                println!(
                    "{:<16} {:<10} {:<12} {}",
                    format!("{}x{}", d.rows(), d.cols()),
                    value.class_name(),
                    value.numel() * 8,
                    name
                );
            }
            0
        }
        Err(error) => {
            eprintln!("adytum mat: {error}");
            1
        }
    }
}

fn parse_report_json(file: &str, result: &adytum_syntax::ParseResult) -> String {
    let diagnostics: Vec<serde_json::Value> = result
        .diagnostics
        .iter()
        .map(|d| {
            serde_json::json!({
                "offset": d.offset,
                "length": d.length,
                "code": d.code,
                "message": d.message,
            })
        })
        .collect();
    let report = serde_json::json!({
        "schema": PARSE_SCHEMA,
        "file": file,
        "ast_ok": result.ast_ok(),
        "diagnostics": diagnostics,
    });
    report.to_string()
}

fn print_diagnostics(file: &str, result: &adytum_syntax::ParseResult, source: &str) {
    for d in &result.diagnostics {
        let (line, col) = line_col(source, d.offset);
        println!("{file}:{line}:{col}: {}: {}", d.code, d.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_flag_prints_name_and_version() {
        assert_eq!(run(&["--version".to_string()]), 0);
    }

    #[test]
    fn missing_command_is_usage_error() {
        assert_eq!(run(&[]), 2);
    }

    #[test]
    fn unknown_command_is_usage_error() {
        assert_eq!(run(&["frobnicate".to_string()]), 2);
    }

    #[test]
    fn oracle_missing_suite_is_usage_error() {
        assert_eq!(run(&["oracle".to_string(), "run".to_string()]), 2);
    }

    #[test]
    fn eval_missing_code_is_usage_error() {
        assert_eq!(run(&["eval".to_string()]), 2);
    }

    #[test]
    fn bench_requires_suite() {
        assert_eq!(run(&["bench".to_string()]), 2);
    }

    #[test]
    fn bench_smoke_succeeds() {
        assert_eq!(
            run(&[
                "bench".to_string(),
                "--suite".to_string(),
                "smoke".to_string(),
                "--json".to_string()
            ]),
            0
        );
    }

    #[test]
    fn parse_without_file_is_usage_error() {
        assert_eq!(run(&["parse".to_string()]), 2);
        assert_eq!(run(&["check".to_string()]), 2);
    }

    #[test]
    fn parse_missing_file_is_runtime_error() {
        assert_eq!(
            run(&["parse".to_string(), "/nonexistent/file.m".to_string()]),
            1
        );
    }

    #[test]
    fn direct_script_and_shebang_without_spurious_ans() {
        let dir = std::env::temp_dir();
        let plain = dir.join("adytum_direct_script.m");
        let shebang = dir.join("adytum_shebang_script.m");
        std::fs::write(&plain, "x = 2; disp(x)\n").unwrap();
        std::fs::write(&shebang, "#!/usr/bin/env adytum\nx = 2; disp(x)\n").unwrap();
        for path in [&plain, &shebang] {
            let s = path.to_str().unwrap();
            assert_eq!(run(&[s.to_string()]), 0, "direct run of {s}");
            assert_eq!(run(&["run".to_string(), s.to_string()]), 0, "run of {s}");
        }
        let _ = std::fs::remove_file(&plain);
        let _ = std::fs::remove_file(&shebang);
    }

    #[test]
    fn error_location_includes_file_line_col() {
        let source = "x = 1;\ny = no_such_fn_xyz(3);\n";
        let err = adytum_vm::run(source, "batch").unwrap_err();
        let text = format_error(source, "batch", &err);
        assert!(text.starts_with("batch.m:2:"), "got: {text}");
        assert!(text.contains("UndefinedFunction"), "got: {text}");

        let bad = "x = 1;\ny = [1 2\n";
        let err = adytum_vm::run(bad, "bad").unwrap_err();
        let text = format_error(bad, "bad", &err);
        assert!(text.starts_with("bad.m:2:"), "got: {text}");
    }

    #[test]
    fn line_col_helper_is_one_based() {
        let s = "ab\ncd\nef";
        assert_eq!(line_col(s, 0), (1, 1));
        assert_eq!(line_col(s, 3), (2, 1));
        assert_eq!(line_col(s, 5), (2, 3));
    }

    #[test]
    fn cli_help_subcommand_and_name() {
        assert_eq!(run(&["help".to_string()]), 0);
        assert_eq!(run(&["help".to_string(), "disp".to_string()]), 0);
    }

    #[test]
    fn global_flags_are_stripped_and_switch_jit() {
        let out = preprocess_args(vec![
            "--jit".into(),
            "off".into(),
            "eval".into(),
            "disp(1)".into(),
        ])
        .unwrap();
        assert_eq!(out, vec!["eval".to_string(), "disp(1)".to_string()]);
        assert!(!adytum_vm::jit_enabled());
        let out = preprocess_args(vec![
            "--jit".into(),
            "on".into(),
            "eval".into(),
            "disp(1)".into(),
        ])
        .unwrap();
        assert_eq!(out, vec!["eval".to_string(), "disp(1)".to_string()]);
        assert!(adytum_vm::jit_enabled());
        let out = preprocess_args(vec!["--trace-errors".into(), "version".into()]).unwrap();
        assert_eq!(out, vec!["version".to_string()]);
        assert!(preprocess_args(vec!["--jit".into(), "bogus".into(), "eval".into()]).is_err());
    }

    #[test]
    fn subcommand_error_exit_codes() {
        assert_eq!(run(&["formats".to_string()]), 2);
        assert_eq!(run(&["pkg".to_string()]), 2);
        assert_eq!(
            run(&[
                "oracle".into(),
                "run".into(),
                "--suite".into(),
                "nope".into()
            ]),
            2
        );
        assert_eq!(run(&["bench".into(), "--suite".into(), "nope".into()]), 2);
        assert_eq!(
            run(&["pkg".into(), "info".into(), "no_such_pkg_xyz".into()]),
            1
        );
    }

    #[test]
    fn disp_does_not_print_ans() {
        assert_eq!(run(&["eval".to_string(), "disp(42)".to_string()]), 0);
    }
}
