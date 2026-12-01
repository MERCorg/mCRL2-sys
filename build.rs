use cargo_emit::rerun_if_changed;
use cc::Build;
use std::path::Path;
use std::path::PathBuf;

fn main() {
    // Path to the mCRL2 location
    let mcrl2_path = PathBuf::from("3rd-party/mCRL2");
    let mcrl2_workarounds_path = PathBuf::from("3rd-party/mCRL2-workarounds");

    #[cfg(feature = "cpptrace")]
    {
        // The debug flags must be set on all the standard libraries used.
        let mut debug_build = Build::new();
        add_debug_defines(&mut debug_build);
        add_compile_flags(&mut debug_build, &mcrl2_path);

        // Use the `cmake` crate to build cpptrace.
        let mut dst = cmake::Config::new("3rd-party/cpptrace")
            .define("BUILD_SHARED_LIBS", "OFF") // Build a static library.
            .define("CPPTRACE_USE_EXTERNAL_LIBDWARF", "OFF") // Compile libdwarf as part of cpptrace.
            .init_cxx_cfg(debug_build)
            .build();
        dst.push("lib");

        cargo_emit::rustc_link_search!(dst.display() => "native");
        // Link the required libraries for cpptrace (Can this be derived from the cmake somehow?)
        cargo_emit::rustc_link_lib!("cpptrace" => "static");

        // cpptrace resolves symbols through libdwarf on every Unix target, so on
        // macOS just as much as on Linux, and on MinGW as well; only MSVC uses
        // dbghelp instead. cpptrace builds libdwarf itself and installs it next
        // to libcpptrace.a, and libdwarf in turn uses zstd and zlib. Those are
        // either built by cpptrace as well (into `dst`) or taken from the system.
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
            cargo_emit::rustc_link_lib!("dwarf" => "static");
            link_compression_library(&dst, "zstd");
            link_compression_library(&dst, "z");
        }
    }

    // The mCRL2 source files that we need to build for our Rust wrapper.
    let atermpp_source_files = [
        "aterm_implementation.cpp",
        "aterm_io_binary.cpp",
        "aterm_io_text.cpp",
        "function_symbol.cpp",
        "function_symbol_pool.cpp",
        "gc_stress_thread.cpp",
    ];

    let core_source_files = ["dparser.cpp", "core.cpp"];

    let data_source_files = [
        "data.cpp",
        "data_io.cpp",
        "data_specification.cpp",
        "machine_word.cpp",
        "typecheck.cpp",
        "detail/prover/smt_lib_solver.cpp",
        "detail/rewrite/jitty.cpp",
        "detail/rewrite/rewrite.cpp",
        "detail/rewrite/strategy.cpp",
    ];

    let dparser_source_files = [
        "arg.c",
        "parse.c",
        "scan.c",
        "dsymtab.c",
        "util.c",
        "read_binary.c",
        "dparse_tree.c",
    ];

    let lps_source_files = [
        "lps.cpp",
        "lps_io.cpp",
        //"linearise.cpp",
        //"lpsparunfoldlib.cpp",
        //"next_state_generator.cpp",
        //"symbolic_lts_io.cpp",
    ];

    let utilities_source_files = [
        "bitstream.cpp",
        "cache_metric.cpp",
        "logger.cpp",
        //"command_line_interface.cpp",
        "text_utility.cpp",
        "toolset_version.cpp",
    ];

    let pbes_sources_files = [
        "algorithms.cpp",
        "io.cpp",
        "pbes.cpp",
        "pbes_explorer.cpp",
        "pgsolver_io.cpp",
    ];

    let process_source_files = ["process.cpp"];

    // Build dparser separately since it's a C library.
    let mut build_dparser = cc::Build::new();
    build_dparser
        .include(mcrl2_path.join("3rd-party/dparser"))
        .files(add_prefix(mcrl2_path.join("3rd-party/dparser"), &dparser_source_files));

    add_compile_flags(&mut build_dparser, &mcrl2_path);
    build_dparser.compile("dparser");

    // These are the files for which we need to call cxxbuild to produce the bridge code.
    let mut build = cxx_build::bridges([
        "src/atermpp.rs",
        "src/data.rs",
        "src/pbes.rs",
        "src/lps.rs",
        "src/log.rs",
    ]);

    // Additional files needed to compile the bridge, basically to build mCRL2 itself.
    build
        .cpp(true)
        .std("c++20")
        .define("MCRL2_NO_RECURSIVE_SOUNDNESS_CHECKS", "1") // These checks overflow the stack, and are extremely slow.
        .define("LPS_NO_RECURSIVE_SOUNDNESS_CHECKS", "1")
        .define("MERC_MCRL2_VERSION", "\"internal_merc_build\"") // Sets the mCRL2 version to something recognized as our internal build.
        .includes(add_prefix(
            &mcrl2_path,
            &[
                "3rd-party/dparser/",
                "libraries/atermpp/include",
                "libraries/core/include",
                "libraries/data/include",
                // "libraries/gui/include",
                "libraries/lps/include",
                // "libraries/lts/include",
                // "libraries/modal_formula/include",
                "libraries/pbes/include",
                // "libraries/pg/include",
                // "libraries/pres/include",
                "libraries/process/include",
                // "libraries/smt/include",
                "libraries/symbolic/include",
                "libraries/utilities/include",
            ],
        ))
        .include(mcrl2_workarounds_path.join("include"))
        .include("3rd-party/boost-include-only/")
        .include("dparser")
        .include(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("include")) // This is where cmake generates the headers for cpptrace.
        .files(add_prefix(
            mcrl2_path.join("libraries/atermpp/source"),
            &atermpp_source_files,
        ))
        .files(add_prefix(mcrl2_path.join("libraries/core/source"), &core_source_files))
        .files(add_prefix(mcrl2_path.join("libraries/data/source"), &data_source_files))
        .files(add_prefix(mcrl2_path.join("libraries/lps/source"), &lps_source_files))
        .files(add_prefix(
            mcrl2_path.join("libraries/pbes/source"),
            &pbes_sources_files,
        ))
        .files(add_prefix(
            mcrl2_path.join("libraries/process/source"),
            &process_source_files,
        ))
        .files(add_prefix(
            mcrl2_path.join("libraries/utilities/source"),
            &utilities_source_files,
        ))
        .file("cpp/pbes.cpp")
        .file("cpp/data.cpp")
        .file("cpp/lps.cpp")
        .file(mcrl2_workarounds_path.join("mcrl2_syntax.c")); // This is to avoid generating the dparser grammer.

    #[cfg(feature = "jittyc")]
    build.files(add_prefix(
        mcrl2_path.join("libraries/data/source"),
        &["detail/rewrite/jittyc.cpp"],
    ));

    #[cfg(feature = "jittyc")]
    build.define("MCRL2_ENABLE_JITTYC", "1");

    #[cfg(feature = "cpptrace")]
    build.define("MCRL2_ENABLE_CPPTRACE", "1");

    // Enable thread safety since Rust executes its tests at least by default, and allow threading in general.
    build.define("MCRL2_ENABLE_MULTITHREADING", "1");

    // Enable machine numbers.
    build.define("MCRL2_ENABLE_MACHINENUMBERS", "1");

    add_compile_flags(&mut build, &mcrl2_path);
    add_debug_defines(&mut build);

    #[cfg(feature = "jittyc")]
    write_compile_rewriter_script(&build, &mcrl2_path, &mcrl2_workarounds_path);

    build.compile("mcrl2-sys");

    // These files should trigger a rebuild.
    rerun_if_changed!("build.rs");
    rerun_if_changed!("cpp/assert.h");
    rerun_if_changed!("cpp/atermpp.h");
    rerun_if_changed!("cpp/data.cpp");
    rerun_if_changed!("cpp/data.h");
    rerun_if_changed!("cpp/exception.h");
    rerun_if_changed!("cpp/log.h");
    rerun_if_changed!("cpp/lps.h");
    rerun_if_changed!("cpp/lps.cpp");
    rerun_if_changed!("cpp/pbes.cpp");
    rerun_if_changed!("cpp/pbes.h");
    rerun_if_changed!(mcrl2_workarounds_path.join("mcrl2_syntax.c").display());
}

/// Links the compression library `name` that libdwarf (built as part of
/// cpptrace) needs, preferring a static archive over a shared library.
///
/// `cpptrace_lib_dir` is the `lib` directory cpptrace installed into; it is
/// already on the link search path.
#[cfg(feature = "cpptrace")]
fn link_compression_library(cpptrace_lib_dir: &Path, name: &str) {
    // When the system does not provide the library, cpptrace fetches and builds
    // its own copy and installs it next to libcpptrace.a. Look there first,
    // since that is the copy libdwarf was actually linked against.
    if cpptrace_lib_dir.join(format!("lib{name}.a")).exists() {
        cargo_emit::rustc_link_lib!(name => "static");
        return;
    }

    // Path::exists() inspects the host filesystem, which says nothing about the
    // target when cross-compiling: the archive found there has the host's ABI.
    // Name the library without a search path instead, so that the link fails
    // loudly unless the target's library directory was supplied through
    // RUSTFLAGS, rather than feeding host objects to the cross linker.
    let host = std::env::var("HOST").expect("cargo should always set this variable");
    let target = std::env::var("TARGET").expect("cargo should always set this variable");
    if host != target {
        cargo_emit::warning!(
            "Cross-compiling from {} to {}: cannot locate lib{} for the target, so it is linked \
             from the search path of the target toolchain.",
            host,
            target,
            name
        );
        cargo_emit::rustc_link_lib!(name => "static");
        return;
    }

    // The directories searched below are where a Linux distribution keeps its
    // archives. On other targets the library belongs to the platform SDK
    // instead, where it exists as a shared library only (macOS, for instance,
    // ships zlib but no static libz), and the linker driver already searches
    // those locations. Naming the library without a search path leaves that
    // lookup to the driver.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        cargo_emit::rustc_link_lib!(name => "dylib");
        return;
    }

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").expect("cargo should always set this variable");
    let directories = [
        PathBuf::from(format!("/usr/lib/{arch}-linux-gnu")),
        PathBuf::from("/usr/lib64"),
        PathBuf::from("/usr/lib"),
    ];

    for directory in directories {
        if directory.join(format!("lib{name}.a")).exists() {
            // rustc resolves static libraries itself and does not know the
            // distribution's library directories, so the directory that holds
            // the archive has to be named. Only the matching directory is added,
            // since a `rustc-link-search` applies to the whole crate graph.
            cargo_emit::rustc_link_search!(directory.display() => "native");
            cargo_emit::rustc_link_lib!(name => "static");
            return;
        }

        if directory.join(format!("lib{name}.so")).exists() {
            // Shared libraries are resolved by the linker driver, which already
            // searches these directories, so no search path is needed here.
            cargo_emit::warning!(
                "Only found a shared lib{0} in {1}, so the resulting binaries depend on lib{0}.so \
                 at runtime. Install the static lib{0} of this distribution to avoid that.",
                name,
                directory.display()
            );
            cargo_emit::rustc_link_lib!(name => "dylib");
            return;
        }
    }

    cargo_emit::warning!("Could not find lib{} to link, assuming that it is not required.", name);
}

// Enable various additional debug defines based on the current profile.
fn add_debug_defines(build: &mut Build) {
    // Disable assertions and other checks in release mode. Cargo only ever sets
    // PROFILE to "debug" or "release", so the panic below is a guard against
    // future cargo changes rather than a reachable case.
    let profile = std::env::var("PROFILE").expect("cargo should always set this variable");
    match profile.as_str() {
        "debug" => {
            // Debug mode for libc++ (the LLVM standard library)
            build.define("_LIBCPP_DEBUG", "1");
            build.define("_LIBCPP_ENABLE_THREAD_SAFETY_ANNOTATIONS", "1");
            build.define("_LIBCPP_HARDENING_MODE", "_LIBCPP_HARDENING_MODE_DEBUG");
            // build.define("_LIBCPP_ABI_BOUNDED_ITERATORS", "1");
            // build.define("_LIBCPP_ABI_BOUNDED_ITERATORS_IN_STRING", "1");
            // build.define("_LIBCPP_ABI_BOUNDED_ITERATORS_IN_VECTOR", "1");
            // build.define("_LIBCPP_ABI_BOUNDED_UNIQUE_PTR", "1");
            // build.define("_LIBCPP_ABI_BOUNDED_ITERATORS_IN_STD_ARRAY", "1");

            // // Debug mode for libstdc++ (the GNU standard library)
            // build.define("_GLIBCXX_DEBUG", "1");
            // build.define("_GLIBCXX_DEBUG_PEDANTIC", "1");
            build.define("_GLIBCXX_ASSERTIONS", "1");

            // Handle overflows
            build.flag_if_supported("-ftrapv");
            build.flag_if_supported("-fstack-protector-strong");
            build.flag_if_supported("-fstack-clash-protection");
            build.flag_if_supported("-fstrict-flex-arrays=3");
        }
        "release" => {
            build.define("NDEBUG", "1");
        }
        _ => {
            panic!("Unsupported profile {}", profile);
        }
    }
}

/// Add platform specific compile flags and definitions.
fn add_compile_flags(build: &mut Build, mcrl2_path: &Path) {
    // Which flags the compiler accepts is a property of the target, not of the
    // host this build script happens to run on, so `#[cfg(windows)]` and
    // `#[cfg(unix)]` are the wrong question here: they describe the host and
    // would hand MSVC flags to gcc (and vice versa) when cross-compiling.
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os == "windows" {
        build
            .define("WIN32", "1")
            .define("WIN32_LEAN_AND_MEAN", "1")
            .define("NOMINMAX", "1")
            .define("_USE_MATH_DEFINES", "1")
            .define("_CRT_SECURE_CPP_OVERLOAD_STANDARD_NAMES", "1")
            .define("_CRT_SECURE_NO_WARNINGS", "1")
            .define("BOOST_ALL_NO_LIB", "1");
    }

    if target_env == "msvc" {
        build
            .include(mcrl2_path.join("cmake/workarounds/msvc")) // These are the MSVC workarounds (dirent.h, unistd.h and sys/) that mCRL2 relies on for compilation.
            .flag_if_supported("/EHsc")
            .flag_if_supported("/bigobj")
            .flag_if_supported("/MP")
            .flag_if_supported("/Zc:inline")
            .flag_if_supported("/permissive-")
            .flag_if_supported("/wd4267"); // Disable implicit conversion warnings.
    } else {
        // gcc/clang style drivers, which includes the MinGW targets.
        build
            .flag_if_supported("-Wno-unused-parameter") // I don't care about unused parameters in mCRL2 code.
            .flag_if_supported("-pipe")
            .flag_if_supported("-pedantic");
    }
}

/// \returns A vector of paths where prefix is prepended to every path in paths.
fn add_prefix<P: AsRef<Path>>(prefix: P, paths: &[&str]) -> Vec<PathBuf> {
    paths.iter().map(|path| prefix.as_ref().join(path)).collect()
}

/// The directory next to the `mcrl2compilerewriter` script that holds the mCRL2
/// headers the generated code includes. The script finds it relative to its own
/// location, so `xtask package` can ship both together.
#[cfg(feature = "jittyc")]
const COMPILE_REWRITER_INCLUDE_DIR: &str = "include";

/// The directory in `OUT_DIR` that holds the `mcrl2compilerewriter` script and
/// its [COMPILE_REWRITER_INCLUDE_DIR]. It keeps them apart from `OUT_DIR/include`,
/// where cmake installs the cpptrace headers.
#[cfg(feature = "jittyc")]
const COMPILE_REWRITER_DIR: &str = "jittyc";

/// The mCRL2 libraries whose headers the code generated by the compiling
/// rewriter includes: `data`, through `jittycpreamble.h`, and the libraries it
/// depends on.
#[cfg(feature = "jittyc")]
const COMPILE_REWRITER_LIBRARIES: [&str; 4] = ["utilities", "atermpp", "core", "data"];

/// Writes the `mcrl2compilerewriter` script that the compiling rewriter
/// (jittyc) runs to turn its generated C++ code into a shared library, and
/// exports its path as `MCRL2_SYS_COMPILE_REWRITER`.
///
/// mCRL2 generates this script from CMake. Here it is derived from `build`, so
/// the generated code is compiled with exactly the compiler, defines and
/// include paths of the mCRL2 code that it is loaded into; any mismatch (for
/// example in `_GLIBCXX_ASSERTIONS`) would break the ABI between the two.
///
/// The mCRL2 headers are copied next to the script,
/// see [stage_compile_rewriter_headers], so the script does not refer to this
/// source tree and keeps working when both are moved elsewhere.
///
/// The resulting library resolves the mCRL2 symbols from the executable, so the
/// executable must export them (`-rdynamic` on Linux).
///
/// In release builds the script leaves out the debug flags and uses link time
/// optimisation; see the comments in the body for the reasons.
#[cfg(feature = "jittyc")]
fn write_compile_rewriter_script(build: &Build, mcrl2_path: &Path, mcrl2_workarounds_path: &Path) {
    use std::fmt::Write as _;

    if std::env::var("CARGO_CFG_UNIX").is_err() {
        cargo_emit::warning!("The compiling rewriter (jittyc) is only supported on unix platforms");
        return;
    }

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let script_dir = out_dir.join(COMPILE_REWRITER_DIR);
    std::fs::create_dir_all(&script_dir).unwrap();
    let compiler = build.get_compiler();

    // Quotes an argument for a POSIX shell.
    let quote = |arg: &str| format!("'{}'", arg.replace('\'', r"'\''"));

    // In release builds the generated code is compiled without debug
    // information, which takes a third of the compile time and half of the
    // memory without changing the speed of the rewriter, and with link time
    // optimisation. The latter can, especially for GCC, reduce the overall
    // compile time significantly.
    let release = std::env::var("PROFILE").expect("cargo should always set this variable") == "release";

    // The include paths are replaced by the staged headers, and in release builds
    // the debug flags are dropped; all other flags are passed on as is. cc passes
    // an include path as two arguments: `-I` followed by the path.
    let mut cxxflags = String::new();
    let mut lto_ldflags = String::new();
    let mut args = compiler.args().iter().map(|arg| arg.to_string_lossy());
    while let Some(arg) = args.next() {
        if arg == "-I" {
            args.next().expect("-I is followed by a path");
        } else if release && arg.starts_with("-g") {
            continue;
        } else {
            if release && arg.starts_with("-O") {
                write!(lto_ldflags, " -fPIC {} -flto=auto", quote(&arg)).unwrap();
            }
            write!(cxxflags, " {}", quote(&arg)).unwrap();
        }
    }

    if release {
        cxxflags.push_str(" -flto");
    }

    // The workarounds provide the generated `toolset_version_const.h` of utilities.
    let include_dirs: Vec<PathBuf> = COMPILE_REWRITER_LIBRARIES
        .iter()
        .map(|library| mcrl2_path.join("libraries").join(library).join("include"))
        .chain([mcrl2_workarounds_path.join("include")])
        .map(|dir| manifest_dir.join(dir))
        .collect();
    stage_compile_rewriter_headers(&include_dirs, &script_dir.join(COMPILE_REWRITER_INCLUDE_DIR));

    let ldflags = if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        "-bundle -undefined dynamic_lookup"
    } else {
        "-shared"
    };

    let script = format!(
        r#"#!/bin/sh
# Generated by the mcrl2-sys build script; see write_compile_rewriter_script.
CXX=${{CXX:-{cxx}}}
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
(echo "$1" &&
"$CXX" -c -fPIC{cxxflags} -I"$SCRIPT_DIR/{include_dir}" -o "$1.o" "$1" > "$1.log" 2>&1 &&
echo "$1.o" &&
"$CXX" {ldflags}{lto_ldflags} -o "$1.bin" "$1.o" >> "$1.log" 2>&1 &&
echo "$1.log" &&
echo "$1.bin") || (
echo "Compilation log:" &&
cat "$1.log")
"#,
        cxx = quote(&compiler.path().to_string_lossy()),
        include_dir = COMPILE_REWRITER_INCLUDE_DIR,
    );

    let path = script_dir.join("mcrl2compilerewriter");
    std::fs::write(&path, script).unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    cargo_emit::rustc_env!("MCRL2_SYS_COMPILE_REWRITER", "{}", path.display());
}

/// Copies the `include_dirs` into `header_dir`. These are the headers that the
/// mCRL2 code in the executable was compiled with, so the generated code agrees
/// with it.
///
/// The directories are merged in order and a header that exists already is not
/// overwritten, so the merged tree resolves includes in the same way as passing
/// `include_dirs` as `-I` flags does.
#[cfg(feature = "jittyc")]
fn stage_compile_rewriter_headers(include_dirs: &[PathBuf], header_dir: &Path) {
    if header_dir.exists() {
        std::fs::remove_dir_all(header_dir).unwrap();
    }

    for include_dir in include_dirs {
        copy_new_files(include_dir, header_dir);
    }
}

/// Copies the files in `source` recursively into `destination`, keeping the files
/// that exist in `destination` already.
#[cfg(feature = "jittyc")]
fn copy_new_files(source: &Path, destination: &Path) {
    std::fs::create_dir_all(destination).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.path().is_dir() {
            copy_new_files(&entry.path(), &target);
        } else if !target.exists() {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}
