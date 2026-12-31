"""Tests for scripts/live/probe_anytype.py, against a local stub of the Anytype API.

    python -I scripts/tests/test_probe_anytype.py

No Anytype is needed. Each test starts a stub server on 127.0.0.1 with a fixed
answer, and runs the probe against it.
"""

import contextlib
import io
import json
import os
import re
import socket
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "live")
sys.path.insert(0, SCRIPTS)

import probe_anytype as probe  # noqa: E402

KEY = "test-key-not-real"
SOURCE = {"id": "src-1", "name": "anyherd-test-source"}
TARGET = {"id": "tgt-1", "name": "anyherd-test-target"}


class Stub(BaseHTTPRequestHandler):
    """Answers GET /v2/spaces with what the server's responder returns."""

    def do_GET(self):  # noqa: N802 - the name http.server requires
        self.server.seen_headers.append(dict(self.headers))
        status, body = self.server.responder(urlsplit(self.path))
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        with contextlib.suppress(BrokenPipeError, ConnectionResetError, ConnectionAbortedError):
            self.wfile.write(body)

    def log_message(self, *args):
        """Keeps the test output clean."""


def serve(responder):
    server = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
    server.responder = responder
    server.seen_headers = []
    # shutdown() waits up to one poll interval; the default 0.5 s costs every test that starts a server.
    thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True)
    thread.start()
    return server


def json_page(spaces, has_more=False):
    body = {"data": spaces, "has_more": has_more, "total": len(spaces)}
    return 200, json.dumps(body).encode("utf-8")


def closed_port_url():
    """A URL on a port that nothing listens on."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    return f"http://127.0.0.1:{port}"


class ProbeTests(unittest.TestCase):
    def setUp(self):
        self.servers = []
        self.saved = (probe.TIMEOUT_SECONDS, probe.RETRY_DELAY_SECONDS)
        probe.RETRY_DELAY_SECONDS = 0

    def tearDown(self):
        for server in self.servers:
            server.shutdown()
            server.server_close()
        probe.TIMEOUT_SECONDS, probe.RETRY_DELAY_SECONDS = self.saved

    def start(self, responder):
        server = serve(responder)
        self.servers.append(server)
        return f"http://127.0.0.1:{server.server_address[1]}"

    def run_probe(self, **env):
        values = {"ANYHERD_API_KEY": KEY, "ANYHERD_URL": ""}
        values.update(env)
        out, err = io.StringIO(), io.StringIO()
        status = probe.main(env=values, out=out, err=err)
        return status, out.getvalue(), err.getvalue()

    def test_prints_the_url_and_both_ids_when_both_spaces_exist(self):
        url = self.start(lambda _: json_page([SOURCE, TARGET]))
        status, out, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 0, err)
        self.assertEqual(
            out.splitlines(),
            [f"ANYHERD_URL={url}", "ANYHERD_TEST_SPACE=src-1", "ANYHERD_TARGET_SPACE=tgt-1"],
        )

    def test_the_key_is_sent_and_never_printed(self):
        url = self.start(lambda _: json_page([SOURCE, TARGET]))
        status, out, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 0, err)
        self.assertNotIn(KEY, out + err)

    def test_the_request_carries_the_bearer_key_and_the_version(self):
        url = self.start(lambda _: json_page([SOURCE, TARGET]))
        self.run_probe(ANYHERD_URL=url)
        seen = self.servers[-1].seen_headers[0]
        self.assertEqual(seen["Authorization"], f"Bearer {KEY}")
        self.assertEqual(seen["Anytype-Version"], probe.API_VERSION)

    def test_follows_pages_to_find_a_space_past_the_first_hundred(self):
        def responder(split):
            offset = int(parse_qs(split.query)["offset"][0])
            if offset == 0:
                filler = [{"id": f"f{i}", "name": f"other {i}"} for i in range(100)]
                return json_page(filler, has_more=True)
            return json_page([TARGET, SOURCE])

        url = self.start(responder)
        status, out, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 0, err)
        self.assertIn("ANYHERD_TARGET_SPACE=tgt-1", out)

    def test_missing_key_is_reported_before_any_request(self):
        status, out, err = self.run_probe(
            ANYHERD_API_KEY="",
            ANYHERD_KEY_FILE=os.path.join(SCRIPTS, "no-such-key-file"),
            ANYHERD_URL=closed_port_url(),
        )
        self.assertEqual(status, 1)
        self.assertIn("No key at", err)
        self.assertIn("anyherd auth", err)

    def test_key_is_read_from_the_key_file_when_the_variable_is_unset(self):
        import tempfile

        with tempfile.TemporaryDirectory() as folder:
            key_path = os.path.join(folder, "key")
            with open(key_path, "w", encoding="utf-8") as handle:
                handle.write(f"{KEY}\n")
            url = self.start(lambda _: json_page([SOURCE, TARGET]))
            status, _, err = self.run_probe(ANYHERD_API_KEY="", ANYHERD_KEY_FILE=key_path, ANYHERD_URL=url)
            self.assertEqual(status, 0, err)
            self.assertEqual(self.servers[-1].seen_headers[0]["Authorization"], f"Bearer {KEY}")

    def test_a_closed_port_says_the_app_is_not_answering(self):
        url = closed_port_url()
        status, out, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("not answering", err)
        self.assertIn("Start the desktop app", err)
        self.assertEqual(out, "")

    def test_a_server_that_is_too_slow_is_reported_as_not_answering(self):
        probe.TIMEOUT_SECONDS = 0.2
        release = threading.Event()

        def slow(_):
            # Answers only after the probe has given up: no timing race. The wait has a
            # cap so a broken test cannot hang the run.
            release.wait(timeout=10)
            return json_page([SOURCE, TARGET])

        url = self.start(slow)
        try:
            status, _, err = self.run_probe(ANYHERD_URL=url)
        finally:
            release.set()
        self.assertEqual(status, 1)
        self.assertIn("not answering", err)

    def test_a_rejected_key_is_reported_as_rejected(self):
        url = self.start(lambda _: (401, b'{"code":401}'))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("rejected the key (HTTP 401)", err)

    def test_forbidden_is_also_a_key_problem(self):
        url = self.start(lambda _: (403, b'{"code":403}'))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("rejected the key (HTTP 403)", err)

    def test_another_http_status_is_reported_with_its_code(self):
        url = self.start(lambda _: (500, b"oops"))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("HTTP 500", err)

    def test_an_answer_that_is_not_json_is_not_the_api(self):
        url = self.start(lambda _: (200, b"<html>hello</html>"))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("not as the Anytype API does", err)

    def test_a_space_without_an_id_is_not_the_api(self):
        url = self.start(lambda _: json_page([{"name": "x"}]))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("not as the Anytype API does", err)

    def test_no_space_with_the_source_name_is_reported_with_the_variable(self):
        url = self.start(lambda _: json_page([TARGET]))
        status, _, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("No space named 'anyherd-test-source'", err)
        self.assertIn("ANYHERD_TEST_SPACE_NAME", err)

    def test_two_spaces_with_one_name_are_refused(self):
        twin = {"id": "src-2", "name": "anyherd-test-source"}
        url = self.start(lambda _: json_page([SOURCE, twin, TARGET]))
        status, out, err = self.run_probe(ANYHERD_URL=url)
        self.assertEqual(status, 1)
        self.assertIn("2 spaces are named 'anyherd-test-source'", err)
        self.assertEqual(out, "")

    def test_source_and_target_names_for_the_same_space_are_refused(self):
        url = self.start(lambda _: json_page([SOURCE]))
        status, out, err = self.run_probe(
            ANYHERD_URL=url,
            ANYHERD_TEST_SPACE_NAME="anyherd-test-source",
            ANYHERD_TARGET_SPACE_NAME="anyherd-test-source",
        )
        self.assertEqual(status, 1)
        self.assertIn("same space", err)
        self.assertEqual(out, "")

    def test_a_stray_carriage_return_in_the_url_is_ignored(self):
        url = self.start(lambda _: json_page([SOURCE, TARGET]))
        status, out, err = self.run_probe(ANYHERD_URL=url + "\r")
        self.assertEqual(status, 0, err)
        self.assertIn(f"ANYHERD_URL={url}\n", out)

    def test_a_url_that_cannot_be_used_is_reported_as_such(self):
        status, _, err = self.run_probe(ANYHERD_URL="http://bad host\x01/")
        self.assertEqual(status, 1)
        self.assertIn("ANYHERD_URL is not usable", err)

    def test_names_can_be_set_by_the_environment(self):
        url = self.start(
            lambda _: json_page([{"id": "a", "name": "scratch term"}, {"id": "b", "name": "Target scratch"}])
        )
        status, out, err = self.run_probe(
            ANYHERD_URL=url,
            ANYHERD_TEST_SPACE_NAME="scratch term",
            ANYHERD_TARGET_SPACE_NAME="Target scratch",
        )
        self.assertEqual(status, 0, err)
        self.assertIn("ANYHERD_TEST_SPACE=a", out)
        self.assertIn("ANYHERD_TARGET_SPACE=b", out)


class LiveScriptPathTest(unittest.TestCase):
    """The live scripts call other scripts by path, so a moved file must not leave a stale path."""

    def test_every_script_path_in_the_live_scripts_exists(self):
        root = os.path.join(SCRIPTS, "..", "..")
        folder = os.path.join(root, "scripts")
        names = [name for name in os.listdir(folder) if re.fullmatch(r"(clear-)?live-.*\.(ps1|sh)", name)]
        self.assertTrue(names)
        for name in names:
            with open(os.path.join(folder, name), encoding="utf-8") as handle:
                paths = re.findall(r"scripts[\\/][\w\\/.-]+\.(?:py|ps1|sh)", handle.read())
            for path in sorted(set(paths)):
                with self.subTest(script=name, path=path):
                    self.assertTrue(os.path.isfile(os.path.join(root, path.replace("\\", "/"))))


if __name__ == "__main__":
    unittest.main()
