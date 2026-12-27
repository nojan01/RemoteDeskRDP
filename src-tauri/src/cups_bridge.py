"""One loopback-only CUPS queue per SSH session. No Mac listener."""
import secrets, select, socket, subprocess, sys

admin = "/usr/sbin/lpadmin"
queue = "RemoteDeskMAC_" + secrets.token_hex(5)
model = "/usr/share/ppd/cupsfilters/Generic-PDF_Printer-PDF.ppd"
limit = 64 * 1024 * 1024

def command(*args):
    subprocess.run(args, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                   check=True, timeout=12)

with socket.socket() as server:
    server.bind(("127.0.0.1", 0))
    server.listen(2)
    uri = "socket://127.0.0.1:%d/?waiteof=true" % server.getsockname()[1]
    try:
        command(admin, "-p", queue, "-E", "-v", uri, "-P", model,
                "-o", "printer-is-shared=false", "-u", "allow:" + subprocess.check_output(["id","-un"], text=True).strip())
        print(queue, flush=True)
        while True:
            ready = select.select([server, 0], [], [])[0]
            if 0 in ready:
                break
            with server.accept()[0] as client:
                data = bytearray()
                while len(data) <= limit:
                    ready = select.select([client, 0], [], [], 30)[0]
                    if 0 in ready:
                        sys.exit()
                    if not ready:
                        data.clear()
                        break
                    chunk = client.recv(65536)
                    if not chunk:
                        break
                    data.extend(chunk)
                # cups-filters wraps PDFs in printer job language (PJL).
                if data.startswith(b"\x1b%-12345X@PJL"):
                    start = data.find(b"%PDF-", 0, 16384)
                    end = data.rfind(b"%%EOF")
                    if start >= 0 and end > start:
                        data = data[start:end+5] + b"\n"
                if data.startswith(b"%PDF-") and len(data) <= limit and b"%%EOF" in data[-2048:]:
                    sys.stdout.buffer.write(len(data).to_bytes(4, "big"))
                    sys.stdout.buffer.write(data)
                    sys.stdout.buffer.flush()
                else:
                    sys.stdout.buffer.write(bytes(4))
                    sys.stdout.buffer.flush()
    finally:
        command(admin, "-x", queue)
