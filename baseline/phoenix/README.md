# Actual Phoenix framework reference (source candidate)

This is deliberately an **Elixir Phoenix** router/endpoint, not a Plug-only substitute and not an Atto adapter. The implementation is intentionally simple: it matches the tiny Atto HTTP v1 semantics without introducing database, templates, sessions or LiveView overhead that Atto does not yet implement.

Requirements: Elixir/Mix with compatible Erlang/OTP; dependencies include Phoenix 1.8.16 and Bandit. This source has NOT been compiled/tested. Run in an isolated environment:

    cd baseline/phoenix
    mix deps.get
    mix deps.compile
    MIX_ENV=prod mix compile
    MIX_ENV=prod mix run --no-halt

Before recording a benchmark, commit a resolved `mix.lock`, capture toolchain SHA/version, verify all HTTP oracles, and confirm port 8083 is unused before start. Default bind is fixed at `127.0.0.1:8083`. Production deployment is not intended.
