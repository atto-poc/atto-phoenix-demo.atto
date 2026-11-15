import Config

config :atto_phoenix, AttoPhoenix.Endpoint,
  http: [ip: {127, 0, 0, 1}, port: 8083],
  adapter: Bandit.PhoenixAdapter,
  server: true,
  secret_key_base: String.duplicate("phoenix-atto-benchmark-only-", 4)

if config_env() == :test do
  import_config "test.exs"
end
