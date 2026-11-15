defmodule AttoPhoenix.Application do
  use Application

  @impl true
  def start(_type, _args) do
    children = [AttoPhoenix.Endpoint]
    Supervisor.start_link(children, strategy: :one_for_one, name: AttoPhoenix.Supervisor)
  end
end
