defmodule AttoPhoenix.RouterTest do
  use ExUnit.Case, async: true

  import Plug.Test
  import Plug.Conn

  defp route(method, path, body \\ "") do
    conn(method, path, body)
    |> AttoPhoenix.Router.call(AttoPhoenix.Router.init([]))
  end

  test "health is exactly 200 ok" do
    response = route("GET", "/healthz")
    assert response.status == 200
    assert response.resp_body == "ok"
    assert get_resp_header(response, "content-type") == ["text/plain; charset=utf-8"]
  end

  test "hello is exactly 200" do
    response = route("GET", "/hello")
    assert response.status == 200
    assert response.resp_body == "hello from attolang"
  end

  test "echo body preserves UTF-8 text" do
    response =
      conn("POST", "/echo", "café")
      |> put_req_header("content-type", "text/plain")
      |> AttoPhoenix.Router.call(AttoPhoenix.Router.init([]))

    assert response.status == 200
    assert response.resp_body == "café"
  end

  test "canonical charset is accepted" do
    response =
      conn("POST", "/echo", "ping")
      |> put_req_header("content-type", "text/plain; charset=utf-8")
      |> AttoPhoenix.Router.call(AttoPhoenix.Router.init([]))

    assert response.status == 200
    assert response.resp_body == "ping"
  end

  test "wrong methods are 405" do
    response = route("POST", "/hello")
    assert response.status == 405
    assert response.resp_body == "method not allowed"

    response = route("GET", "/echo")
    assert response.status == 405
  end

  test "unknown route is 404" do
    response = route("GET", "/not-found")
    assert response.status == 404
    assert response.resp_body == "not found"
  end

  test "unsupported content type is 415" do
    response =
      conn("POST", "/echo", "{}")
      |> put_req_header("content-type", "application/json")
      |> AttoPhoenix.Router.call(AttoPhoenix.Router.init([]))

    assert response.status == 415
    assert response.resp_body == "text/plain required"
  end

  test "text/plain lookalikes are rejected" do
    for mime <- ["text/plainx", "text/plain;", "text/plain; charset=iso-8859-1"] do
      response =
        conn("POST", "/echo", "ping")
        |> put_req_header("content-type", mime)
        |> AttoPhoenix.Router.call(AttoPhoenix.Router.init([]))

      assert response.status == 415
    end
  end
end
