# Actual Phoenix framework reference (source candidate)

This is deliberately an **Elixir Phoenix** router/endpoint, not a Plug-only substitute and not an Atto adapter. The implementation is intentionally simple: it matches the tiny Atto HTTP v1 semantics without introducing database, templates, sessions or LiveView overhead that Atto does not yet implement.

Requirements: Elixir/Mix with compatible Erlang/OTP; dependencies include Phoenix 1.8.16 and Bandit. CI [run #43642935329](https://github.com/atto-poc/atto-phoenix-demo.atto/actions/runs/43642935329) compiled this reference and passed eight router tests plus eight real-loopback HTTP cases. A fresh latest-head run after committing the lockfile is still required. Run in an isolated environment:

    cd baseline/phoenix
    mix deps.get
    mix deps.compile
    MIX_ENV=prod mix compile
    MIX_ENV=prod mix run --no-halt

Before recording a benchmark, commit a resolved `mix.lock`, capture toolchain SHA/version, verify all HTTP oracles, and confirm port 8083 is unused before start. Default bind is fixed at `127.0.0.1:8083`. Production deployment is not intended.
