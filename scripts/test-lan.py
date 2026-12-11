"""Two independent Taiga processes, ephemeral vaults. Pass a local private IPv4 for LAN."""
from pathlib import Path
import secrets
import subprocess
import sys
import tempfile

binary = Path(__file__).resolve().parents[1] / "engine/target/debug/taiga-lan"
ip = sys.argv[1] if len(sys.argv) > 1 else "127.0.0.1"
addresses = {"A": ip, "B": sys.argv[2] if len(sys.argv) > 2 else ip, "C": ip}
passwords = {p: secrets.token_urlsafe(32) + "\n" for p in "ABC"}


def run(p, *args, ok=True, password=None):
    result = subprocess.run([binary, f"{p}.tsc", *args], cwd=folder, text=True,
                            input=password or passwords[p], capture_output=True, timeout=60)
    if (result.returncode == 0) != ok:
        raise RuntimeError((args, result.stdout, result.stderr))
    return result.stdout.strip()


def session(a, b, pairing=False, expected=None):
    prefix = "pair-" if pairing else ""
    with subprocess.Popen([binary, a + ".tsc", prefix + "listen", ids[expected or b], addresses[a] + ":0"],
                          cwd=folder, text=True, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as listener:
        try:
            listener.stdin.write(passwords[a])
            listener.stdin.flush()
            line = listener.stdout.readline().strip()
            if not line.startswith("BOUND " + addresses[a] + ":"):
                raise RuntimeError((line, listener.stderr.read()))
            destination = line.split()[1]
            result = run(b, prefix + "connect", ids[a], addresses[b] + ":0", destination, ok=not expected)
            out, err = listener.communicate(timeout=55)
            if expected:
                if not listener.returncode or "Beklenmeyen cihaz" not in err:
                    raise RuntimeError((out, err))
            else:
                status = "PAIRED " if pairing else "OK "
                if listener.returncode or out.strip() != status + ids[b] or not result.endswith(status + ids[a]):
                    raise RuntimeError((out, err, result))
            print("PASS", prefix + "session", destination, "rejected" if expected else "accepted", flush=True)
        finally:
            if listener.poll() is None:
                listener.kill()


def check(value):
    if not value:
        raise AssertionError("unexpected vault state")


with tempfile.TemporaryDirectory() as folder:
    ids = {p: run(p, "init") for p in passwords}
    check(len(set(ids.values())) == 3)
    run("A", "init", ok=False)
    run("A", "id", password=passwords["B"], ok=False)
    check(run("A", "id") == ids["A"])
    run("A", "listen", ids["B"], ip + ":0", ok=False)
    print("PASS unique, persistent, no overwrite, wrong password and unpaired denial", flush=True)
    session("A", "C", pairing=True, expected="B")
    check(not run("A", "list") and not run("C", "list"))
    session("A", "B", pairing=True)
    check(run("A", "list") == ids["B"] and run("B", "list") == ids["A"])
    session("A", "B")
    session("B", "A")
    run("A", "revoke", ids["B"])
    run("A", "connect", ids["B"], ip + ":0", ip + ":12345", ok=False)
    check(not run("A", "list"))
    path = Path(folder) / "A.tsc"
    data = path.read_bytes()
    path.write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
    run("A", "id", ok=False)
    path.unlink()
    run("A", "id", ok=False)
    check(not path.exists())
    print("PASS revocation, tampering and missing vault")
