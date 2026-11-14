defmodule AttoPhoenix.MixProject do
  use Mix.Project

  def project do
    [
      app: :atto_phoenix,
      version: "0.1.0",
      elixir: "~> 1.17",
      start_permanent: Mix.env() == :prod,
      deps: deps()
    ]
  end

  def application do
    [
      mod: {AttoPhoenix.Application, []},
      extra_applications: [:logger]
    ]
  end

  defp deps do
    [
      {:phoenix, "== 1.8.16"},
      {:bandit, "~> 1.0"}
    ]
  end
end
