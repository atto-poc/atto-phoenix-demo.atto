defmodule AttoPhoenix.Endpoint do
  use Phoenix.Endpoint, otp_app: :atto_phoenix

  plug AttoPhoenix.Router
end
