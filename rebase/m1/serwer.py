"""Serwer podglądu: pliki z viewer/ i zapis jazdy z drive.html do m5/logs. Tylko 127.0.0.1.
python serwer.py [port]"""
import http.server, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); LOGS = os.path.join(HERE, "..", "m5", "logs"); MAX = 8 << 20

class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a): super().__init__(*a, directory=os.path.join(HERE, "viewer"))
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache"); super().end_headers()   # zmiany w .js widać od razu
    def do_POST(self):
        name = re.fullmatch(r"/nagranie/(podglad-\d{8}-\d{6})", self.path); size = int(self.headers.get("Content-Length") or 0)
        port = self.server.server_port; own = self.headers.get("Origin") in (f"http://localhost:{port}", f"http://127.0.0.1:{port}")
        if not name or not own or not 0 < size <= MAX: return self.send_error(400)
        os.makedirs(LOGS, exist_ok=True)
        with open(os.path.join(LOGS, name[1] + ".jsonl"), "ab") as f: f.write(self.rfile.read(size))   # tylko dopisuje
        self.send_response(204); self.end_headers()
    def log_message(self, fmt, *a):
        if self.command == "POST": super().log_message(fmt, *a)

if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8137
    http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
