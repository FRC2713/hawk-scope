# GPUI platform, build, and licensing digest

Research date / accessed for every source: 2026-11-05. Two retrieval rounds, no project material used as evidence. Primary maintainer documentation/source and maintainer-published crate contents only. Mutable main-branch pages are observations, not pinned release specifications. No compilation or runtime testing performed. All single-source findings have medium confidence.

## Standing epistemics rules

1. Never conclude from training data alone. What you already know proposes hypotheses, queries, and structure; conclusions require evidence retrieved or imported this run. A claim you cannot evidence is stated as an unverified belief or not at all.
2. The research firewall. Project context — tickets, briefs, PRDs, code, memory, persistent facts — shapes what to ask, never what is true. It is inadmissible as evidence: every claim in a research artifact traces to a digest or import file with a source. Research subagents receive only their brief — no project files, no ambient context — unless the plan explicitly grants a named document.

## Evidence register and claims

### P1 — Current framework contract

- source_url: https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/README.md
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility, maturity.
- Current main README explicitly describes pre-1.0 active development, frequent breaking changes, and latest stable Rust. It introduces `gpui_platform::application()` for host-specific windowing/text and `Application::run()`.
- On macOS, Metal rendering is available but `font-kit` is necessary for visible glyphs; omission leaves placeholder text layout without glyph rendering. Linux/FreeBSD desktop windows require `wayland`, `x11`, or both. Windows needs no platform features: Win32 windowing and DirectWrite text.
- GPUI itself documents Xcode, macOS components, command-line tools, and selecting the Xcode installation as macOS prerequisites.
- Consequence/inference: feature selection is a real compatibility gate, and pinning a tested dependency revision is preferable to copying wildcard examples.

### P2 — Published release differs from main guidance

- source_url: https://docs.rs/crate/gpui/latest
- publisher: Zed Industries package, hosted by docs.rs; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: maturity, compatibility.
- The latest endpoint resolves to GPUI 0.2.2; its dependency listing includes `blade-graphics` and versioned `gpui_*` helper packages. This is package evidence, not proof of main's current rendering implementation.
- source_url: https://docs.rs/crate/gpui/0.2.2/source/README.md
- publisher: Zed Industries package, hosted by docs.rs; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility, maturity.
- The packaged README says macOS or Linux and uses `Application::new()` with only `gpui` in its getting-started dependency. It does not establish Windows support for that published version.
- Inference across P1/P2: published 0.2.2 instructions and current main instructions must not be blended. The Windows readiness of the chosen dependency set needs a fresh build; README wording alone does not prove Windows is impossible in 0.2.2.

### P3 — Platform backend and application boundary

- source_url: https://gpui.rs/examples/
- publisher: GPUI / Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility, maturity.
- Current official examples state Metal on macOS, DirectX 11 on Windows, and wgpu on Linux with X11/Wayland windowing. GPUI draws its interface rather than embedding a browser or using native widgets.
- Event handlers invoke application Rust directly. The page instructs keeping slow disk/network work off the UI thread. Accessibility uses AccessKit, but custom-control accessibility is the application's responsibility. GPUI supplies the UI framework rather than the remainder of application architecture.
- Inference: SQL/catalog services can be ordinary Rust application code, but no query engine, chart implementation, throughput, or latency claim follows from these facts. SQL responsiveness and chart behavior remain prototype questions.

### P4 — Crate and license boundaries

- source_url: https://github.com/zed-industries/zed/blob/main/crates/gpui/Cargo.toml
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: license, maturity.
- Main's GPUI package declares version 0.2.2, `publish = true`, and Apache-2.0. A matching version string is not proof that main is identical to the released package.
- source_url: https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui_platform/Cargo.toml
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: license, compatibility.
- Main's `gpui_platform` declares 0.1.0 and Apache-2.0; target dependencies select `gpui_macos`, `gpui_windows`, and `gpui_linux`. Publication is inherited from the workspace; this file alone does not prove registry availability.
- source_url: https://raw.githubusercontent.com/zed-industries/zed/main/README.md
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: license, maturity.
- Zed's README says its code is primarily GPL-3.0-or-later, with Apache-2.0 components where marked. It advertises downloadable macOS, Linux, and Windows applications.
- Inference: the GPUI license declaration cannot be generalized to copied Zed editor/UI modules. Audit selected crates and copied code separately; the evidence here is license metadata, not a legal determination about a future application.

### P5 — Windows build reference

- source_url: https://zed.dev/docs/development/windows
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility.
- Full Zed's Windows instructions require Rust, Visual Studio or Build Tools with C++ tools and Spectre libraries, Windows SDK (at least 10.0.20348.0), and CMake. Build-Tools-only users must initialize the developer shell environment. Documentation distinguishes newer Visual Studio 2026 component names.
- Scope limit: these are full-Zed prerequisites, not a measured minimal standalone GPUI dependency list. Use them as the initial native CI/toolchain reference and trim only after reproducing a standalone build.

### P6 — Linux build and CLI reference

- source_url: https://zed.dev/docs/development/linux
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility.
- Zed supports both X11 and Wayland and chooses at runtime. Its packaging documentation describes two binaries: CLI and editor. It requires packagers to inspect the built binary for necessary libraries.
- Inference: Zed's CLI does not demonstrate a same-binary GUI/CLI architecture. Such an architecture for this product is unverified, not ruled out.
- source_url: https://raw.githubusercontent.com/zed-industries/zed/main/script/linux
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility.
- Full-Zed Debian-family dependencies include C/C++ tooling, CMake, Clang/LLVM, fontconfig, Vulkan loader, Wayland, X11/XKB libraries, and numerous application dependencies. The script has distro-specific branches.
- Scope limit: do not label every Zed package a GPUI requirement. Derive the actual runtime libraries from the chosen standalone build.

### P7 — macOS packaging reference

- source_url: https://zed.dev/docs/development/macos
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility.
- Full-Zed instructions require Rust, Xcode, command-line tools, and CMake. Its release bundling currently requires macOS 26 SDK / Xcode 26 or newer while the bundled application requires macOS 12 or later.
- Scope limit: these are Zed's bundle requirements, not established GPUI minimum runtime versions. Keep build SDK and deployment minimum separate in any product decision.

### P8 — CI is native across operating systems

- source_url: https://raw.githubusercontent.com/zed-industries/zed/main/.github/workflows/run_tests.yml
- publisher: Zed Industries; pub_date: unknown; accessed: 2026-11-05; confidence: medium; class: compatibility, maturity.
- The workflow defines Windows, Ubuntu, and macOS Clippy jobs on corresponding OS runners. Windows and Linux workspace nextest jobs are visible. A macOS runner also installs/checks the `x86_64-apple-darwin` target.
- Inference: native OS CI is the evidenced baseline; target architecture checks on macOS do not demonstrate Windows-to-macOS or Linux-to-Windows cross-compilation. No supported single-host cross-build recipe was established in this bounded pass.

## Decision gates and prototype checks

These are proposed acceptance tests, not externally established outcomes.

- **Hard configuration gates:** visible macOS text requires the P1 text feature; Linux windows require a P1 backend. Missing required native tooling blocks the relevant build. These are conditional blockers, not evidence GPUI is unsuitable overall.
- **Version gate:** choose one coherent release/revision and compile its minimal app on Windows, macOS, and Linux. Record resolved crate graph and exact commit; P1/P2 show why current documentation alone is insufficient.
- **Delivery gate:** add native three-OS build jobs and launch smoke tests. Validate Linux X11 and Wayland separately; specify tested graphics hardware, display scaling, OS versions, packaging/runtime library needs, and GPU-less/headless behavior. Cross-compilation remains unverified.
- **Same-binary CLI check:** branch before GUI initialization, run a real SQL/catalog command with no desktop session, then test stdin/stdout/stderr, pipes, exit status, Ctrl-C, Windows console launch, and double-click GUI launch. This is a design candidate, not a demonstrated GPUI capability from the sources.
- **Maturity checks:** SQL execution/cancellation off the UI thread; large result-grid scrolling; chart labels/hover/zoom at realistic point counts; keyboard input/IME, clipboard, focus, accessibility, and multi-monitor scaling on all three platforms. No performance result is assumed.
- **License gate:** inventory the resolved dependency graph and every reused Zed module rather than extending P4's GPUI declaration to the full repository.

No universal platform blocker was established. The largest evidenced adoption risk is the pre-1.0 / published-versus-main boundary; proving an exact three-platform dependency set is the first prototype milestone. Stopped after two bounded rounds; unavailable guessed LICENSE and ci.yml URLs were discarded, with actual README licensing and run_tests.yml used instead.
