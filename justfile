set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# List available recipes
default:
    @just --list

# Run all Rust checks, then all Python checks
check: lint-rust deny machete test-rust doc lint-python test-python

# Format Rust and Python code
fmt: fmt-rust fmt-python

# Run all linters (Rust and Python)
lint: lint-rust lint-python

# Run all tests (Rust and Python)
test: test-rust test-python

# Generate unified Rust and Python coverage reports (HTML: coverage/rust/html/index.html, coverage/python/index.html)
[script("uv", "run", "--no-sync", "python")]
coverage: sync-python-tools
    import os
    from pathlib import Path
    import shlex
    import subprocess
    import sys

    cov_target_dir = str(Path.cwd() / "target" / "llvm-cov-target")
    base_env = {
        **os.environ,
        "CARGO_TARGET_DIR": cov_target_dir,
        "CARGO_BUILD_BUILD_DIR": cov_target_dir,
    }
    show_env = subprocess.run(
        ["cargo", "llvm-cov", "show-env", "--sh"],
        capture_output=True,
        encoding="utf-8",
        env=base_env,
        check=True,
    )
    env = dict(base_env)
    for line in show_env.stdout.splitlines():
        line = line.strip()
        if not line:
            continue
        tokens = shlex.split(line)
        if len(tokens) == 2 and tokens[0] == "export" and "=" in tokens[1]:
            key, value = tokens[1].split("=", 1)
            env[key] = value
        elif len(tokens) == 2 and tokens[0] == "unset":
            env.pop(tokens[1], None)
        else:
            raise ValueError(f"Unexpected cargo llvm-cov show-env line: {line!r}")

    bindings_instrumented = False
    try:
        subprocess.run(["cargo", "llvm-cov", "clean", "--workspace"], env=env, check=True)
        subprocess.run(
            ["cargo", "test", "--workspace", "--all-features", "--locked"],
            env=env,
            check=True,
        )
        bindings_instrumented = True
        subprocess.run(
            ["uv", "sync", "--locked", "--reinstall-package", "hrafnix"],
            env={**env, "MATURIN_PEP517_ARGS": "--profile=dev"},
            check=True,
        )
        subprocess.run(
            [
                "uv",
                "run",
                "--locked",
                "pytest",
                "--cov=hrafnix",
                "--cov-branch",
                "--cov-report=term-missing",
                "--cov-report=html:coverage/python",
            ],
            env=env,
            check=True,
        )
        subprocess.run(
            ["cargo", "llvm-cov", "report", "--html", "--output-dir", "coverage/rust"],
            env=env,
            check=True,
        )
    finally:
        subprocess.run(["cargo", "llvm-cov", "clean", "--workspace"], env=env, check=False)
        if bindings_instrumented:
            # Replace the instrumented bindings so later pytest runs don't emit stray .profraw files.
            restore = subprocess.run(["uv", "sync", "--locked", "--reinstall-package", "hrafnix"])
            if restore.returncode != 0:
                print("Failed to restore non-instrumented hrafnix bindings; run `just sync-python`.", file=sys.stderr)
                if sys.exc_info()[0] is None:
                    sys.exit(restore.returncode)

# Install extra Rust tools
[group('rust')]
install-rust-tools:
    rustup component add llvm-tools-preview
    cargo install --locked cargo-deny cargo-machete cargo-nextest cargo-llvm-cov

# Force update extra Rust tools
[group('rust')]
update-rust-tools:
    rustup component add llvm-tools-preview
    cargo install --locked --force cargo-deny cargo-machete cargo-nextest cargo-llvm-cov

# Format Rust code
[group('rust')]
fmt-rust:
    cargo fmt

# Check Rust formatting
[group('rust')]
fmt-rust-check:
    cargo fmt -- --check

# Run Rust formatting and Clippy checks
[group('rust')]
lint-rust: fmt-rust-check
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cargo clippy --workspace --all-targets --locked -- -D warnings

# Build the Rust workspace with warnings denied
[group('rust')]
build-rust:
    cargo build --workspace --all-targets --all-features --locked --config "build.warnings='deny'" --config "target.'cfg(all())'.rustflags=['-D', 'warnings']"

# Run Rust workspace tests with warnings denied
[group('rust')]
test-rust:
    cargo nextest run --workspace --all-features --locked --config "build.warnings='deny'" --config "target.'cfg(all())'.rustflags=['-D', 'warnings']"
    cargo test --doc --workspace --all-features --locked --config "build.warnings='deny'" --config "target.'cfg(all())'.rustflags=['-D', 'warnings']"

# Generate Rust-only workspace coverage (HTML: coverage/rust/html/index.html; excludes pytest-driven hrafnix_python coverage)
[group('rust')]
coverage-rust:
    cargo llvm-cov --workspace --all-features --locked --html --output-dir coverage/rust

# Build Rust documentation with warnings denied
[group('rust')]
doc:
    cargo doc --workspace --all-features --no-deps --locked --config "build.rustdocflags=['-D', 'warnings']" --config "target.'cfg(all())'.rustflags=['-D', 'warnings']"

# Run cargo-deny checks
[group('rust')]
deny:
    cargo deny --log-level warn --all-features check

# Check for unused Cargo dependencies
[group('rust')]
machete:
    cargo machete

# Sync Python workspace and rebuild hrafnix bindings
[group('python')]
sync-python:
    uv sync --locked --reinstall-package hrafnix

# Sync Python tooling without building Rust bindings
[group('python')]
sync-python-tools:
    uv sync --locked --inexact --no-install-workspace

# Format Python code
[group('python')]
fmt-python: sync-python-tools
    uv run --no-sync ruff format

# Run Python lint, format, and type checks
[group('python')]
lint-python: sync-python-tools
    uv run --no-sync ruff check
    uv run --no-sync ruff format --check
    uv run --no-sync ty check --error-on-warning
    uv run --no-sync pyrefly check

# Run Python integration tests
[group('python')]
test-python: sync-python
    uv run --locked pytest -v

# Generate Python wrapper branch coverage (HTML: coverage/python/index.html; excludes native Rust code)
[group('python')]
coverage-python: sync-python
    uv run --locked pytest --cov=hrafnix --cov-branch --cov-report=term-missing --cov-report=html:coverage/python

# Validate commit messages, trailers, and authors against a base ref
[group('repo')]
[script("uv", "run", "--no-sync", "python")]
check-commits $base="main": sync-python-tools
    import os
    import re
    import subprocess
    import sys

    rev_range = f"{os.environ['base']}..HEAD"
    subprocess.run(
        ["uv", "run", "--no-sync", "commit-check", "--message", "--rev", rev_range],
        check=True,
    )

    coauthored = subprocess.run(
        [
            "git",
            "-c",
            "i18n.logOutputEncoding=UTF-8",
            "log",
            rev_range,
            "--format=%H",
            "--regexp-ignore-case",
            "--extended-regexp",
            "--grep=co-authored[-[:space:]]+by",
        ],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        check=True,
    ).stdout.strip()
    if coauthored:
        print(
            "Error: Commit messages must not contain Co-authored-by or Co-authored by.",
            file=sys.stderr,
        )
        print(f"Rejected commits:\n{coauthored}", file=sys.stderr)
        sys.exit(1)

    agent_re = re.compile(
        r"\t[^\t]*(copilot|claude|anthropic|openai|chatgpt|codex|cursor|devin|gemini|google-labs-jules|jules|aider|sweep|codegen|amazon-q|codeium|windsurf|tabnine|openhands|swe-agent)",
        re.IGNORECASE,
    )
    log_out = subprocess.run(
        [
            "git",
            "-c",
            "i18n.logOutputEncoding=UTF-8",
            "log",
            rev_range,
            "--format=%H%x09%an <%ae>%x09%cn <%ce>",
        ],
        capture_output=True,
        encoding="utf-8",
        errors="replace",
        check=True,
    ).stdout
    agents = [line for line in log_out.splitlines() if agent_re.search(line)]
    if agents:
        print(
            "Error: Commits must not be authored or committed by AI agents.",
            file=sys.stderr,
        )
        print("Rejected commits:\n" + "\n".join(agents), file=sys.stderr)
        sys.exit(1)

# Update .github/workflows/actions.lock
[group('repo')]
lock-actions:
    gh actions-lock

# Verify .github/workflows/actions.lock
[group('repo')]
verify-actions-lock:
    gh actions-lock --verify
