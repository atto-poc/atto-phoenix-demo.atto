defmodule AttoPhoenix.Router do
  use Phoenix.Router

  pipeline :api do
    plug :put_resp_content_type, "text/plain; charset=utf-8"
  end

  scope "/" do
    pipe_through :api
    get "/healthz", AttoPhoenix.Handler, :healthz
    get "/hello", AttoPhoenix.Handler, :hello
    post "/echo", AttoPhoenix.Handler, :echo

    match "/healthz", AttoPhoenix.Handler, :wrong_method
    match "/hello", AttoPhoenix.Handler, :wrong_method
    match "/echo", AttoPhoenix.Handler, :wrong_method
    match "/*path", AttoPhoenix.Handler, :not_found
  end
end
