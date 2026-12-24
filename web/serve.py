#!/usr/bin/env python3
"""Dev server: serve.py DIR HOST PORT. Sends no-store so a refresh always gets the newest build."""
import functools, http.server, sys
class H(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()
d, host, port = sys.argv[1], sys.argv[2], int(sys.argv[3])
http.server.ThreadingHTTPServer((host, port), functools.partial(H, directory=d)).serve_forever()
