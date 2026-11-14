defmodule AttoPhoenix.Handler do
  import Plug.Conn

  @limit 16_384
  @mime "text/plain; charset=utf-8"

  def init(action), do: action

  def call(conn, :healthz), do: reply(conn, 200, "ok")
  def call(conn, :hello), do: reply(conn, 200, "hello from attolang")
  def call(conn, :wrong_method), do: reply(conn, 405, "method not allowed")
  def call(conn, :not_found), do: reply(conn, 404, "not found")

  def call(conn, :echo) do
    case get_req_header(conn, "content-type") do
      [mime] when mime in ["text/plain", "text/plain; charset=utf-8"] ->
        case read_body(conn, length: @limit, read_length: @limit) do
          {:ok, body, conn} ->
            if String.valid?(body), do: reply(conn, 200, body),
              else: reply(conn, 400, "invalid utf-8")
          {:more, _partial, conn} ->
            reply(conn, 413, "payload too large")
          {:error, _reason} ->
            reply(conn, 400, "bad request")
        end

      _ -> reply(conn, 415, "text/plain required")
    end
  end

  defp reply(conn, status, body) do
    conn
    |> put_resp_content_type(@mime, "utf-8")
    |> send_resp(status, body)
  end
end
