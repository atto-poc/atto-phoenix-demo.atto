defmodule AttoPhoenix.Router do
  use Phoenix.Router

  scope "/" do
    get "/healthz", AttoPhoenix.Handler, :healthz
    get "/hello", AttoPhoenix.Handler, :hello
    post "/echo", AttoPhoenix.Handler, :echo

    match :*, "/healthz", AttoPhoenix.Handler, :wrong_method
    match :*, "/hello", AttoPhoenix.Handler, :wrong_method
    match :*, "/echo", AttoPhoenix.Handler, :wrong_method
    match :*, "/*path", AttoPhoenix.Handler, :not_found
  end
end
