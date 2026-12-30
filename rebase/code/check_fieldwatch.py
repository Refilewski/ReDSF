"""Run python test_fieldwatch.py on Windows x86 or x64. Only attaches to its own child."""
import ctypes as c
import subprocess
import sys
import threading
import fieldwatch

prefix = b"" if c.sizeof(c.c_void_p) == 8 else bytes.fromhex("8b442404 8b542408")
store = bytes.fromhex("8911" if not prefix else "8910")
code = prefix + store + b"\xc3"


def child():
    alloc = c.windll.kernel32.VirtualAlloc
    alloc.restype = c.c_void_p
    start = alloc(None, len(code), 0x3000, 0x40)
    if not start:
        raise OSError("Cannot allocate the test routine")
    c.memmove(start, code, len(code))
    write = c.CFUNCTYPE(None, c.c_void_p, c.c_uint32)(start)
    field = c.c_uint32(7)
    address = c.addressof(field)
    print(start, address, flush=True)
    def batch():
        for value in (11, 12, 13, 14):
            write(address, value)
    for line in sys.stdin:
        if line.strip() == "thread":
            worker = threading.Thread(target=batch)
            worker.start()
            worker.join()
        else:
            batch()
        print("done", flush=True)


class Fixture:
    def __init__(self, base):
        self.base = base

    def one(self, sql, pc, end):
        if self.base < pc <= self.base + len(code):
            return self.base

    def where(self, a):
        return "fixture"

    def read(self, a, n):
        return code[a-self.base:a-self.base+n]


def check(result, expected, first="0x7 -> 0xb"):
    if (f"{expected:#x} fixture mov " not in result or f"(resume {expected+2:#x}) x4\n" not in result
            or first not in result or len(result.splitlines()) != 5):
        raise AssertionError(result)


def test():
    with subprocess.Popen([sys.executable, "-B", __file__, "child"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as proc:
        try:
            base, field = map(int, proc.stdout.readline().split())
            db = Fixture(base)
            def run(command="write"):
                print(command, file=proc.stdin, flush=True)
                if proc.stdout.readline().strip() != "done":
                    raise RuntimeError("Test child failed")
            result = fieldwatch.watch(proc.pid, lambda: field, .4, 4, False, db, db.read, run)
            print(result)
            places = iter([field, field + 4])
            try:
                fieldwatch.watch(proc.pid, lambda: next(places), .05, 4, False, db, db.read)
            except ValueError as error:
                if "moved" not in str(error):
                    raise
            else:
                raise AssertionError("Moved field accepted")
            run()  # A leaked watchpoint can crash the child here.
            print("Child wrote after error cleanup")
            for size in (1, 2):
                extra = fieldwatch.watch(proc.pid, lambda: field, .3, size, True, db, db.read, lambda: run("thread"))
                print(extra)
                check(extra, base + len(prefix), "0xe -> 0xb")
            expected = base + len(prefix)
            check(result, expected)
            try:
                check(result, expected + 1)
            except AssertionError:
                print("Wrong writer rejected")
            else:
                raise AssertionError("Wrong writer accepted")
        finally:
            proc.kill()


if __name__ == "__main__":
    child() if sys.argv[1:] == ["child"] else test()


