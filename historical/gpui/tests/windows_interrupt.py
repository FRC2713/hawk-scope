"""Windows console Ctrl-C smoke: python tests/windows_interrupt.py.

Uses an isolated hidden console so it never signals the caller's console.
Not UI automation; verifies the executable's Windows control-event handler.
"""
import ctypes
import json
from pathlib import Path
import subprocess
import time

exe = Path(__file__).resolve().parents[1] / "target/debug/hawk-scope.exe"
sql = "WITH RECURSIVE n(x) AS (VALUES(0) UNION ALL SELECT x+1 FROM n WHERE x<1000000000) SELECT sum(x) FROM n"
startup = subprocess.STARTUPINFO()
startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
startup.wShowWindow = 0
child = subprocess.Popen([str(exe), "query", sql], stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, startupinfo=startup,
                         creationflags=subprocess.CREATE_NEW_CONSOLE)
kernel = ctypes.WinDLL("kernel32", use_last_error=True)
try:
    time.sleep(1)
    kernel.FreeConsole()
    if not kernel.AttachConsole(child.pid):
        raise ctypes.WinError(ctypes.get_last_error())
    kernel.SetConsoleCtrlHandler(None, True)
    start = time.perf_counter()
    if not kernel.GenerateConsoleCtrlEvent(0, 0):
        raise ctypes.WinError(ctypes.get_last_error())
    stdout, stderr = child.communicate(timeout=5)
    elapsed_ms = (time.perf_counter() - start) * 1000
    assert child.returncode == 130, (child.returncode, stderr)
    assert not stdout, stdout
    assert json.loads(stderr)["kind"] == "cancelled", stderr
    recovery = subprocess.run([str(exe), "catalog"], capture_output=True, check=True)
    assert len(json.loads(recovery.stdout)["rows"]) == 4
    print(json.dumps({"exit": child.returncode, "cancel_ms": elapsed_ms,
                      "error": json.loads(stderr), "recovery": "passed"}))
finally:
    kernel.FreeConsole()
    if child.poll() is None:
        child.kill()
        child.wait()
